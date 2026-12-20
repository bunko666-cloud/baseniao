//! Pure-Rust SVG -> PNG rasterization (resvg + tiny-skia + embedded Sarasa Mono TC)
//! with full Traditional Chinese + Simplified Chinese + Latin glyph coverage (20,992 CJK Unified Ideographs),
//! and SVG Data URI encoding. Zero external C library or system font dependencies.

use crate::themes::{ParamError, Result};
use base64::Engine;
use flate2::read::GzDecoder;
use resvg::{tiny_skia, usvg};
use std::io::Read;
use std::sync::{Arc, OnceLock};

static SARASA_MONO_REGULAR_GZ: &[u8] = include_bytes!("../assets/SarasaMonoTC-Regular.ttf.gz");
static SARASA_MONO_BOLD_GZ: &[u8] = include_bytes!("../assets/SarasaMonoTC-Bold.ttf.gz");

pub const EMBEDDED_FONT_FAMILY: &str = "Sarasa Mono TC";

static FONT_DB: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new();

fn decompress_font(gz: &[u8]) -> Vec<u8> {
    let mut decoder = GzDecoder::new(gz);
    let mut out = Vec::with_capacity(7 * 1024 * 1024);
    decoder
        .read_to_end(&mut out)
        .expect("embedded gzip font asset must decompress cleanly");
    out
}

fn embedded_font_db() -> Arc<usvg::fontdb::Database> {
    FONT_DB
        .get_or_init(|| {
            let mut db = usvg::fontdb::Database::new();
            db.load_font_data(decompress_font(SARASA_MONO_REGULAR_GZ));
            db.load_font_data(decompress_font(SARASA_MONO_BOLD_GZ));
            db.set_sans_serif_family(EMBEDDED_FONT_FAMILY);
            db.set_monospace_family(EMBEDDED_FONT_FAMILY);
            Arc::new(db)
        })
        .clone()
}

pub fn svg_to_png(svg: &str, scale: f64) -> Result<Vec<u8>> {
    if !scale.is_finite() || scale <= 0.0 || scale > 8.0 {
        return Err(ParamError(format!(
            "scale ({scale}) must be finite and in (0, 8]"
        )));
    }
    if svg.trim().is_empty() {
        return Err(ParamError("svg input must not be empty".into()));
    }

    let mut opt = usvg::Options::default();
    opt.fontdb = embedded_font_db();
    opt.font_family = EMBEDDED_FONT_FAMILY.to_string();

    let tree = usvg::Tree::from_str(svg, &opt)
        .map_err(|e| ParamError(format!("invalid SVG document: {e}")))?;

    let size = tree.size();
    let w = ((size.width() as f64) * scale).ceil();
    let h = ((size.height() as f64) * scale).ceil();
    if !w.is_finite() || !h.is_finite() || w < 1.0 || h < 1.0 || w > 16384.0 || h > 16384.0 {
        return Err(ParamError(format!(
            "rendered PNG dimensions ({w:.0}x{h:.0}) out of supported range [1..16384]"
        )));
    }

    let mut pixmap = tiny_skia::Pixmap::new(w as u32, h as u32)
        .ok_or_else(|| ParamError(format!("failed to allocate pixmap ({w:.0}x{h:.0})")))?;

    let transform = tiny_skia::Transform::from_scale(scale as f32, scale as f32);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    pixmap
        .encode_png()
        .map_err(|e| ParamError(format!("PNG encoding failed: {e}")))
}

/// Render an SVG overlay directly into a premultiplied RGBA buffer of exact `width x height`.
pub(crate) fn render_svg_overlay_rgba(svg: &str, width: u32, height: u32) -> Result<Vec<u8>> {
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return Err(ParamError(format!(
            "overlay dimensions ({width}x{height}) out of supported range [1..16384]"
        )));
    }
    let mut opt = usvg::Options::default();
    opt.fontdb = embedded_font_db();
    opt.font_family = EMBEDDED_FONT_FAMILY.to_string();

    let tree = usvg::Tree::from_str(svg, &opt)
        .map_err(|e| ParamError(format!("invalid watermark SVG: {e}")))?;

    let mut pixmap = tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| ParamError(format!("failed to allocate overlay pixmap ({width}x{height})")))?;

    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    Ok(pixmap.take())
}

pub fn svg_data_uri(svg: &str) -> Result<String> {
    if svg.trim().is_empty() {
        return Err(ParamError("svg input must not be empty".into()));
    }
    let encoded = base64::engine::general_purpose::STANDARD.encode(svg.as_bytes());
    Ok(format!("data:image/svg+xml;base64,{encoded}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charts::bar_svg;
    use serde_json::json;

    #[test]
    fn renders_traditional_and_simplified_chinese_chart_png() {
        let cats = vec![
            Some("台北總部".to_string()),
            Some("台中廠區".to_string()),
            Some("上海分部".to_string()),
            Some("深圳研发".to_string()),
        ];
        let vals = vec![Some(128.5), Some(94.2), Some(112.0), Some(86.4)];
        let opts = json!({
            "title": "八色鳥 2026 Q4 營運對照（繁體 / 简体）",
            "subtitle": "更紗黑體 Mono 內嵌字型實測 — 台灣營業額與研发產出",
            "y_label": "指標數值",
            "theme": "pitta_nympha",
            "show_values": true
        });
        let svg = bar_svg(&cats, &vals, &opts).unwrap();
        assert!(svg.contains("Sarasa Mono TC"));
        let png = svg_to_png(&svg, 2.0).unwrap();
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]));
        assert!(png.len() > 15_000, "expected rich rendered PNG, got {} bytes", png.len());
    }
}
