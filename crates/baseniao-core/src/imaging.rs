//! Group E: Pure-Rust Image Privacy (EXIF/GPS inspection & stripping),
//! Aspect-Ratio Resize, Embedded-Font Watermarking, and 64-bit DCT Perceptual Hash.

use crate::render::render_svg_overlay_rgba;
use crate::svg::xml_escape;
use crate::themes::{ParamError, Result};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::{self, FilterType};
use image::{DynamicImage, ImageFormat};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::io::Cursor;

pub(crate) fn validate_opts_keys<'a>(
    opts: &'a Value,
    allowed: &[&str],
) -> Result<&'a Map<String, Value>> {
    let map = opts
        .as_object()
        .ok_or_else(|| ParamError("opts must be a JSON object".into()))?;
    for key in map.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(ParamError(format!(
                "unknown option '{key}'; allowed keys: {}",
                allowed.join(", ")
            )));
        }
    }
    Ok(map)
}

pub(crate) fn parse_hex_rgb(s: &str, field: &str) -> Result<(u8, u8, u8)> {
    let hex = s.trim().strip_prefix('#').unwrap_or(s.trim());
    let expanded = match hex.len() {
        3 => {
            let mut out = String::with_capacity(6);
            for ch in hex.chars() {
                out.push(ch);
                out.push(ch);
            }
            out
        }
        6 => hex.to_string(),
        _ => {
            return Err(ParamError(format!(
                "{field} ('{s}') must be a 3- or 6-digit hex color like #ffffff"
            )))
        }
    };
    let r = u8::from_str_radix(&expanded[0..2], 16)
        .map_err(|_| ParamError(format!("{field} ('{s}') has invalid hex color")))?;
    let g = u8::from_str_radix(&expanded[2..4], 16)
        .map_err(|_| ParamError(format!("{field} ('{s}') has invalid hex color")))?;
    let b = u8::from_str_radix(&expanded[4..6], 16)
        .map_err(|_| ParamError(format!("{field} ('{s}') has invalid hex color")))?;
    Ok((r, g, b))
}

fn format_name(fmt: ImageFormat) -> &'static str {
    match fmt {
        ImageFormat::Png => "png",
        ImageFormat::Jpeg => "jpeg",
        ImageFormat::WebP => "webp",
        ImageFormat::Gif => "gif",
        ImageFormat::Bmp => "bmp",
        _ => "other",
    }
}

fn parse_output_format(opt: Option<&Value>, input_fmt: ImageFormat) -> Result<ImageFormat> {
    match opt {
        None | Some(Value::Null) => match input_fmt {
            ImageFormat::Png => Ok(ImageFormat::Png),
            ImageFormat::Jpeg => Ok(ImageFormat::Jpeg),
            ImageFormat::WebP => Ok(ImageFormat::WebP),
            _ => Ok(ImageFormat::Png),
        },
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| ParamError("opts.format must be a string".into()))?;
            match s.trim().to_ascii_lowercase().as_str() {
                "png" => Ok(ImageFormat::Png),
                "jpeg" | "jpg" => Ok(ImageFormat::Jpeg),
                "webp" => Ok(ImageFormat::WebP),
                other => Err(ParamError(format!(
                    "unsupported output format '{other}'; expected one of: png, jpeg, webp"
                ))),
            }
        }
    }
}

fn parse_quality(opt: Option<&Value>) -> Result<u8> {
    match opt {
        None | Some(Value::Null) => Ok(85),
        Some(v) => {
            let q = v
                .as_i64()
                .ok_or_else(|| ParamError("opts.quality must be an integer in 1..=100".into()))?;
            if !(1..=100).contains(&q) {
                return Err(ParamError(format!(
                    "opts.quality ({q}) must be in 1..=100"
                )));
            }
            Ok(q as u8)
        }
    }
}

fn decode_image(bytes: &[u8]) -> Result<(DynamicImage, ImageFormat)> {
    if bytes.is_empty() {
        return Err(ParamError("image input must not be empty".into()));
    }
    let fmt = image::guess_format(bytes)
        .map_err(|e| ParamError(format!("unrecognized or unsupported image format: {e}")))?;
    let img = image::load_from_memory_with_format(bytes, fmt)
        .map_err(|e| ParamError(format!("failed to decode image: {e}")))?;
    Ok((img, fmt))
}

fn encode_clean(img: &DynamicImage, fmt: ImageFormat, quality: u8) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    match fmt {
        ImageFormat::Png => {
            img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
                .map_err(|e| ParamError(format!("PNG encoding failed: {e}")))?;
        }
        ImageFormat::Jpeg => {
            let rgb = img.to_rgb8();
            let mut enc = JpegEncoder::new_with_quality(&mut buf, quality);
            enc.encode_image(&rgb)
                .map_err(|e| ParamError(format!("JPEG encoding failed: {e}")))?;
        }
        ImageFormat::WebP => {
            img.write_to(&mut Cursor::new(&mut buf), ImageFormat::WebP)
                .map_err(|e| ParamError(format!("WebP encoding failed: {e}")))?;
        }
        other => {
            return Err(ParamError(format!(
                "unsupported output format '{other:?}'; expected png, jpeg, or webp"
            )));
        }
    }
    Ok(buf)
}

fn inspect_exif_flags(bytes: &[u8]) -> (bool, usize, bool) {
    let mut cursor = Cursor::new(bytes);
    match exif::Reader::new().read_from_container(&mut cursor) {
        Ok(exif_data) => {
            let mut count = 0usize;
            let mut has_gps = false;
            for field in exif_data.fields() {
                count += 1;
                if field.tag.context() == exif::Context::Gps
                    || field.tag == exif::Tag::GPSInfoIFDPointer
                {
                    has_gps = true;
                }
            }
            (count > 0, count, has_gps)
        }
        Err(_) => (false, 0, false),
    }
}

/// Inspect image metadata, dimensions, EXIF/GPS presence, and SHA-256 digest.
pub fn img_inspect(bytes: &[u8]) -> Result<Value> {
    let (img, fmt) = decode_image(bytes)?;
    let (has_exif, exif_tag_count, has_gps) = inspect_exif_flags(bytes);
    let digest = Sha256::digest(bytes);
    let sha256: String = digest.iter().map(|b| format!("{b:02x}")).collect();

    Ok(json!({
        "format": format_name(fmt),
        "width": img.width(),
        "height": img.height(),
        "color_type": format!("{:?}", img.color()),
        "byte_len": bytes.len(),
        "has_exif": has_exif,
        "exif_tag_count": exif_tag_count,
        "has_gps": has_gps,
        "sha256": sha256,
    }))
}

/// Cleanly re-encode an image stripping all EXIF/GPS/XMP/IPTC metadata.
pub fn img_strip_exif(bytes: &[u8], opts: &Value) -> Result<Vec<u8>> {
    let map = validate_opts_keys(opts, &["format", "quality"])?;
    let (img, input_fmt) = decode_image(bytes)?;
    let out_fmt = parse_output_format(map.get("format"), input_fmt)?;
    let quality = parse_quality(map.get("quality"))?;
    encode_clean(&img, out_fmt, quality)
}

/// Aspect-ratio-preserving thumbnail/resize (strips all EXIF/metadata on re-encode).
pub fn img_resize(
    bytes: &[u8],
    max_width: i32,
    max_height: i32,
    opts: &Value,
) -> Result<Vec<u8>> {
    if !(1..=16384).contains(&max_width) || !(1..=16384).contains(&max_height) {
        return Err(ParamError(format!(
            "max_width ({max_width}) and max_height ({max_height}) must be in 1..=16384"
        )));
    }
    let map = validate_opts_keys(opts, &["format", "quality"])?;
    let (img, input_fmt) = decode_image(bytes)?;
    let out_fmt = parse_output_format(map.get("format"), input_fmt)?;
    let quality = parse_quality(map.get("quality"))?;

    let resized = if img.width() <= max_width as u32 && img.height() <= max_height as u32 {
        img
    } else {
        img.resize(max_width as u32, max_height as u32, FilterType::Lanczos3)
    };
    encode_clean(&resized, out_fmt, quality)
}

/// Apply a semi-transparent text watermark rendered with embedded Sarasa Mono TC,
/// composited cleanly onto the image (strips EXIF on re-encode).
pub fn img_watermark(bytes: &[u8], label: &str, opts: &Value) -> Result<Vec<u8>> {
    let trimmed = label.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 200 {
        return Err(ParamError(
            "watermark label must be non-empty and at most 200 characters".into(),
        ));
    }
    let map = validate_opts_keys(
        opts,
        &["position", "opacity", "color", "format", "quality"],
    )?;

    let position = match map.get("position") {
        None | Some(Value::Null) => "diagonal",
        Some(v) => {
            let p = v
                .as_str()
                .ok_or_else(|| ParamError("opts.position must be a string".into()))?;
            match p {
                "diagonal" | "bottom_right" | "center" => p,
                other => {
                    return Err(ParamError(format!(
                        "unsupported opts.position '{other}'; expected one of: diagonal, bottom_right, center"
                    )))
                }
            }
        }
    };

    let opacity = match map.get("opacity") {
        None | Some(Value::Null) => 0.35_f64,
        Some(v) => {
            let o = v
                .as_f64()
                .ok_or_else(|| ParamError("opts.opacity must be a number in (0, 1]".into()))?;
            if !o.is_finite() || o <= 0.0 || o > 1.0 {
                return Err(ParamError(format!(
                    "opts.opacity ({o}) must be finite and in (0, 1]"
                )));
            }
            o
        }
    };

    let color_hex = match map.get("color") {
        None | Some(Value::Null) => "#ffffff".to_string(),
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| ParamError("opts.color must be a hex color string".into()))?;
            let (r, g, b) = parse_hex_rgb(s, "opts.color")?;
            format!("#{r:02x}{g:02x}{b:02x}")
        }
    };

    let (img, input_fmt) = decode_image(bytes)?;
    let out_fmt = parse_output_format(map.get("format"), input_fmt)?;
    let quality = parse_quality(map.get("quality"))?;

    let w = img.width();
    let h = img.height();
    let min_dim = w.min(h) as f64;
    let esc_label = xml_escape(trimmed);
    let shadow_opacity = (opacity * 0.45).min(0.6);

    let svg = match position {
        "diagonal" => {
            let font_size = ((min_dim * 0.085).clamp(14.0, 96.0)).round();
            let cx = (w as f64) / 2.0;
            let cy = (h as f64) / 2.0;
            let step_y = (h as f64) * 0.32;
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">
  <g transform="rotate(-30 {cx:.1} {cy:.1})" font-family="Sarasa Mono TC" font-weight="bold" font-size="{font_size:.0}" text-anchor="middle" dominant-baseline="central">
    <text x="{cx:.1}" y="{y1:.1}" dx="2" dy="2" fill="#000000" fill-opacity="{shadow_opacity:.3}">{esc_label}</text>
    <text x="{cx:.1}" y="{y1:.1}" fill="{color_hex}" fill-opacity="{opacity:.3}">{esc_label}</text>
    <text x="{cx:.1}" y="{cy:.1}" dx="2" dy="2" fill="#000000" fill-opacity="{shadow_opacity:.3}">{esc_label}</text>
    <text x="{cx:.1}" y="{cy:.1}" fill="{color_hex}" fill-opacity="{opacity:.3}">{esc_label}</text>
    <text x="{cx:.1}" y="{y3:.1}" dx="2" dy="2" fill="#000000" fill-opacity="{shadow_opacity:.3}">{esc_label}</text>
    <text x="{cx:.1}" y="{y3:.1}" fill="{color_hex}" fill-opacity="{opacity:.3}">{esc_label}</text>
  </g>
</svg>"##,
                y1 = cy - step_y,
                y3 = cy + step_y,
            )
        }
        "center" => {
            let font_size = ((min_dim * 0.09).clamp(14.0, 108.0)).round();
            let cx = (w as f64) / 2.0;
            let cy = (h as f64) / 2.0;
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">
  <g font-family="Sarasa Mono TC" font-weight="bold" font-size="{font_size:.0}" text-anchor="middle" dominant-baseline="central">
    <text x="{cx:.1}" y="{cy:.1}" dx="2" dy="2" fill="#000000" fill-opacity="{shadow_opacity:.3}">{esc_label}</text>
    <text x="{cx:.1}" y="{cy:.1}" fill="{color_hex}" fill-opacity="{opacity:.3}">{esc_label}</text>
  </g>
</svg>"##
            )
        }
        "bottom_right" => {
            let font_size = ((min_dim * 0.045).clamp(12.0, 48.0)).round();
            let pad = (min_dim * 0.03).clamp(10.0, 36.0);
            let x = (w as f64) - pad;
            let y = (h as f64) - pad;
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">
  <g font-family="Sarasa Mono TC" font-weight="bold" font-size="{font_size:.0}" text-anchor="end">
    <text x="{x:.1}" y="{y:.1}" dx="1.5" dy="1.5" fill="#000000" fill-opacity="{shadow_opacity:.3}">{esc_label}</text>
    <text x="{x:.1}" y="{y:.1}" fill="{color_hex}" fill-opacity="{opacity:.3}">{esc_label}</text>
  </g>
</svg>"##
            )
        }
        _ => unreachable!(),
    };

    let overlay_premul = render_svg_overlay_rgba(&svg, w, h)?;
    let mut base = img.to_rgba8();
    let dst = base.as_mut();

    // Porter-Duff source-over blending (overlay is premultiplied RGBA from tiny-skia, base is straight RGBA).
    for (dst_px, src_px) in dst.chunks_exact_mut(4).zip(overlay_premul.chunks_exact(4)) {
        let sa = src_px[3] as f32 / 255.0;
        if sa <= 0.0 {
            continue;
        }
        let inv_sa = 1.0 - sa;
        let da = dst_px[3] as f32 / 255.0;
        let out_a = sa + da * inv_sa;
        if out_a <= 0.0 {
            continue;
        }
        for c in 0..3 {
            let sr_pre = src_px[c] as f32 / 255.0;
            let dr_pre = (dst_px[c] as f32 / 255.0) * da;
            let out_pre = sr_pre + dr_pre * inv_sa;
            dst_px[c] = ((out_pre / out_a).clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        dst_px[3] = (out_a.clamp(0.0, 1.0) * 255.0).round() as u8;
    }

    let composited = DynamicImage::ImageRgba8(base);
    encode_clean(&composited, out_fmt, quality)
}

/// Compute a 64-bit DCT perceptual hash (pHash) formatted as 16-char lowercase hex.
pub fn img_phash(bytes: &[u8]) -> Result<String> {
    let (img, _) = decode_image(bytes)?;
    let gray = img.to_luma8();
    let small = imageops::resize(&gray, 32, 32, FilterType::Lanczos3);

    const N: usize = 32;
    let mut cos_tbl = [[0.0_f64; N]; N];
    for u in 0..N {
        for x in 0..N {
            cos_tbl[u][x] =
                (((2 * x + 1) as f64) * (u as f64) * std::f64::consts::PI / (2.0 * N as f64))
                    .cos();
        }
    }

    // Row 1D DCT-II (only need first 8 frequencies per row)
    let mut row_dct = [[0.0_f64; 8]; N];
    for y in 0..N {
        for u in 0..8 {
            let mut sum = 0.0;
            for x in 0..N {
                sum += (small.get_pixel(x as u32, y as u32)[0] as f64) * cos_tbl[u][x];
            }
            let alpha = if u == 0 {
                (1.0 / N as f64).sqrt()
            } else {
                (2.0 / N as f64).sqrt()
            };
            row_dct[y][u] = alpha * sum;
        }
    }

    // Column 1D DCT-II on top-left 8x8
    let mut coeffs = [0.0_f64; 64];
    for v in 0..8 {
        let alpha = if v == 0 {
            (1.0 / N as f64).sqrt()
        } else {
            (2.0 / N as f64).sqrt()
        };
        for u in 0..8 {
            let mut sum = 0.0;
            for y in 0..N {
                sum += row_dct[y][u] * cos_tbl[v][y];
            }
            coeffs[v * 8 + u] = alpha * sum;
        }
    }

    // Median of the 63 AC coefficients (excluding DC at index 0)
    let mut ac: [f64; 63] = [0.0; 63];
    ac.copy_from_slice(&coeffs[1..64]);
    ac.sort_by(|a, b| a.total_cmp(b));
    let median = ac[31];

    let mut hash: u64 = 0;
    for (i, &c) in coeffs.iter().enumerate() {
        if c > median {
            hash |= 1u64 << (63 - i);
        }
    }
    Ok(format!("{hash:016x}"))
}

/// Compute Hamming distance (0..=64) between two 16-char hex perceptual hashes.
pub fn img_phash_distance(hash_a: &str, hash_b: &str) -> Result<i32> {
    let parse = |s: &str, name: &str| -> Result<u64> {
        let t = s.trim();
        if t.len() != 16 || !t.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ParamError(format!(
                "{name} ('{s}') must be a 16-character hexadecimal perceptual hash"
            )));
        }
        u64::from_str_radix(t, 16)
            .map_err(|_| ParamError(format!("{name} ('{s}') is not valid hex")))
    };
    let a = parse(hash_a, "hash_a")?;
    let b = parse(hash_b, "hash_b")?;
    Ok((a ^ b).count_ones() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};

    fn make_test_png(w: u32, h: u32, variant: u8) -> Vec<u8> {
        let mut img = RgbImage::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let fx = x as f64 / w as f64;
                let fy = y as f64 / h as f64;
                let px = match variant {
                    0 => {
                        // Synthetic landscape: sky, sun disc, mountain ridge, foreground blocks
                        let sun = ((fx - 0.75).powi(2) + (fy - 0.25).powi(2)).sqrt() < 0.12;
                        let ridge = fy > 0.52 + 0.12 * (fx * 7.0).sin() + 0.05 * (fx * 17.0).cos();
                        if sun {
                            Rgb([250, 220, 90])
                        } else if ridge {
                            let shade = (40.0 + 70.0 * (1.0 - fy)) as u8;
                            Rgb([shade, shade.saturating_add(45), shade.saturating_add(15)])
                        } else {
                            Rgb([
                                (70.0 + 90.0 * fy) as u8,
                                (130.0 + 70.0 * (1.0 - fy)) as u8,
                                220,
                            ])
                        }
                    }
                    _ => {
                        // Distinct geometric checkerboard / stripes
                        let cell = ((x / 40) + (y / 25)) % 2 == 0;
                        if cell {
                            Rgb([220, 60, 50])
                        } else {
                            Rgb([30, 40, 80])
                        }
                    }
                };
                img.put_pixel(x, y, px);
            }
        }
        let mut out = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .unwrap();
        out
    }

    #[test]
    fn test_inspect_resize_watermark_phash() {
        let png = make_test_png(320, 200, 0);
        let info = img_inspect(&png).unwrap();
        assert_eq!(info["format"], "png");
        assert_eq!(info["width"], 320);
        assert_eq!(info["height"], 200);
        assert_eq!(info["has_exif"], false);
        assert_eq!(info["has_gps"], false);
        assert_eq!(info["sha256"].as_str().unwrap().len(), 64);

        // Strip EXIF & convert to WebP and JPEG
        let webp = img_strip_exif(&png, &json!({"format": "webp"})).unwrap();
        assert_eq!(img_inspect(&webp).unwrap()["format"], "webp");

        let jpg = img_strip_exif(&png, &json!({"format": "jpeg", "quality": 80})).unwrap();
        assert_eq!(img_inspect(&jpg).unwrap()["format"], "jpeg");

        // Unknown opts rejected
        assert!(img_strip_exif(&png, &json!({"bad_key": 1})).is_err());

        // Resize preserves aspect ratio
        let thumb = img_resize(&png, 160, 160, &json!({})).unwrap();
        let t_info = img_inspect(&thumb).unwrap();
        assert_eq!(t_info["width"], 160);
        assert_eq!(t_info["height"], 100);

        // Watermark works
        let wm = img_watermark(&png, "CONFIDENTIAL", &json!({"position": "diagonal", "opacity": 0.3})).unwrap();
        assert_eq!(img_inspect(&wm).unwrap()["width"], 320);

        // pHash: identical = 0, resized/recompressed small, different image larger
        let h_orig = img_phash(&png).unwrap();
        let h_jpg = img_phash(&jpg).unwrap();
        let h_thumb = img_phash(&thumb).unwrap();
        let h_diff = img_phash(&make_test_png(320, 200, 1)).unwrap();
        assert_eq!(img_phash_distance(&h_orig, &h_orig).unwrap(), 0);
        assert!(img_phash_distance(&h_orig, &h_jpg).unwrap() <= 4);
        assert!(img_phash_distance(&h_orig, &h_thumb).unwrap() <= 4);
        assert!(img_phash_distance(&h_orig, &h_diff).unwrap() >= 10);
    }
}
