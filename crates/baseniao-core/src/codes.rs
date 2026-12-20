//! Group F: Pure-Rust QR Code (SVG/PNG/Decode), 1D Barcodes (Code128 & EAN-13),
//! Taiwan MOF E-Invoice Left QR (統一發票左 QR), and Taiwan TWQR Payment QR.

use crate::imaging::{parse_hex_rgb, validate_opts_keys};
use crate::render::svg_to_png;
use crate::svg::xml_escape;
use crate::themes::{ParamError, Result};
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use qrcode::{Color, EcLevel, QrCode};
use serde_json::{json, Map, Value};
use std::io::Cursor;

struct QrOpts {
    size: u32,
    ec_level: EcLevel,
    fg_hex: String,
    bg_hex: String,
    fg_rgb: (u8, u8, u8),
    bg_rgb: (u8, u8, u8),
    margin: u32,
}

fn parse_qr_opts(map: &Map<String, Value>) -> Result<QrOpts> {
    let size = match map.get("size") {
        None | Some(Value::Null) => 256u32,
        Some(v) => {
            let s = v
                .as_i64()
                .ok_or_else(|| ParamError("opts.size must be an integer in 64..=4096".into()))?;
            if !(64..=4096).contains(&s) {
                return Err(ParamError(format!("opts.size ({s}) must be in 64..=4096")));
            }
            s as u32
        }
    };

    let ec_level = match map.get("ec_level") {
        None | Some(Value::Null) => EcLevel::M,
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| ParamError("opts.ec_level must be one of L, M, Q, H".into()))?;
            match s.trim().to_ascii_uppercase().as_str() {
                "L" => EcLevel::L,
                "M" => EcLevel::M,
                "Q" => EcLevel::Q,
                "H" => EcLevel::H,
                other => {
                    return Err(ParamError(format!(
                        "unsupported opts.ec_level '{other}'; expected one of: L, M, Q, H"
                    )))
                }
            }
        }
    };

    let fg_rgb = match map.get("fg") {
        None | Some(Value::Null) => (0, 0, 0),
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| ParamError("opts.fg must be a hex color string".into()))?;
            parse_hex_rgb(s, "opts.fg")?
        }
    };

    let bg_rgb = match map.get("bg") {
        None | Some(Value::Null) => (255, 255, 255),
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| ParamError("opts.bg must be a hex color string".into()))?;
            parse_hex_rgb(s, "opts.bg")?
        }
    };

    let margin = match map.get("margin") {
        None | Some(Value::Null) => 4u32,
        Some(v) => {
            let m = v
                .as_i64()
                .ok_or_else(|| ParamError("opts.margin must be an integer in 0..=16".into()))?;
            if !(0..=16).contains(&m) {
                return Err(ParamError(format!("opts.margin ({m}) must be in 0..=16")));
            }
            m as u32
        }
    };

    Ok(QrOpts {
        size,
        ec_level,
        fg_hex: format!("#{:02x}{:02x}{:02x}", fg_rgb.0, fg_rgb.1, fg_rgb.2),
        bg_hex: format!("#{:02x}{:02x}{:02x}", bg_rgb.0, bg_rgb.1, bg_rgb.2),
        fg_rgb,
        bg_rgb,
        margin,
    })
}

fn encode_qr(payload: &str, ec: EcLevel) -> Result<QrCode> {
    if payload.is_empty() {
        return Err(ParamError("QR payload must not be empty".into()));
    }
    QrCode::with_error_correction_level(payload.as_bytes(), ec)
        .map_err(|e| ParamError(format!("failed to encode QR code: {e}")))
}

/// Generate a crisp deterministic SVG QR code.
pub fn qr_svg(payload: &str, opts: &Value) -> Result<String> {
    let map = validate_opts_keys(opts, &["size", "ec_level", "fg", "bg", "margin"])?;
    let cfg = parse_qr_opts(map)?;
    let code = encode_qr(payload, cfg.ec_level)?;

    let w = code.width() as u32;
    let total = w + 2 * cfg.margin;
    let mut path = String::with_capacity((w * w) as usize * 6);
    for y in 0..w {
        for x in 0..w {
            if code[(x as usize, y as usize)] == Color::Dark {
                let mx = x + cfg.margin;
                let my = y + cfg.margin;
                path.push_str(&format!("M{mx},{my}h1v1h-1z"));
            }
        }
    }

    Ok(format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {total} {total}" shape-rendering="crispEdges"><rect width="{total}" height="{total}" fill="{bg}"/><path fill="{fg}" d="{path}"/></svg>"##,
        size = cfg.size,
        bg = cfg.bg_hex,
        fg = cfg.fg_hex,
    ))
}

/// Generate a crisp pixel-exact PNG QR code.
pub fn qr_png(payload: &str, opts: &Value) -> Result<Vec<u8>> {
    let map = validate_opts_keys(opts, &["size", "ec_level", "fg", "bg", "margin"])?;
    let cfg = parse_qr_opts(map)?;
    render_qr_png_with_cfg(payload, &cfg)
}

fn render_qr_png_with_cfg(payload: &str, cfg: &QrOpts) -> Result<Vec<u8>> {
    let code = encode_qr(payload, cfg.ec_level)?;
    let w = code.width() as u32;
    let total = w + 2 * cfg.margin;
    let scale = (cfg.size / total).max(1);
    let canvas = total * scale;

    let fg = Rgb([cfg.fg_rgb.0, cfg.fg_rgb.1, cfg.fg_rgb.2]);
    let bg = Rgb([cfg.bg_rgb.0, cfg.bg_rgb.1, cfg.bg_rgb.2]);
    let mut img = RgbImage::from_pixel(canvas, canvas, bg);

    for y in 0..w {
        for x in 0..w {
            if code[(x as usize, y as usize)] == Color::Dark {
                let px0 = (x + cfg.margin) * scale;
                let py0 = (y + cfg.margin) * scale;
                for dy in 0..scale {
                    for dx in 0..scale {
                        img.put_pixel(px0 + dx, py0 + dy, fg);
                    }
                }
            }
        }
    }

    let mut out = Vec::new();
    DynamicImage::ImageRgb8(img)
        .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
        .map_err(|e| ParamError(format!("QR PNG encoding failed: {e}")))?;
    Ok(out)
}

/// Decode one or more QR codes from an image (PNG/JPEG/WebP/GIF/BMP) using pure-Rust rqrr.
pub fn qr_decode(bytes: &[u8]) -> Result<Value> {
    if bytes.is_empty() {
        return Err(ParamError("image input must not be empty".into()));
    }
    let img = image::load_from_memory(bytes)
        .map_err(|e| ParamError(format!("failed to decode image for QR scanning: {e}")))?;
    let luma = img.to_luma8();
    let (w, h) = (luma.width() as usize, luma.height() as usize);

    let mut prepared = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| {
        luma.get_pixel(x as u32, y as u32)[0]
    });

    let mut items = Vec::new();
    for grid in prepared.detect_grids() {
        if let Ok((meta, content)) = grid.decode() {
            // ISO/IEC 18004 format-info ECC level bits: 0=M, 1=L, 2=H, 3=Q
            let ec_str = match meta.ecc_level {
                0 => "M",
                1 => "L",
                2 => "H",
                3 => "Q",
                _ => "?",
            };
            items.push(json!({
                "payload": content,
                "version": meta.version.0,
                "ec_level": ec_str,
            }));
        }
    }

    Ok(json!({
        "count": items.len(),
        "items": items,
    }))
}

// =========================================================================
// 1D Barcodes: Pure-Rust Code 128B & EAN-13
// =========================================================================

/// Standard Code 128 bar/space widths for codes 0..=106 (each 6 elements = 11 modules;
/// stop code 106 has 7 elements = 13 modules).
const CODE128_PATTERNS: [&str; 107] = [
    "212222", "222122", "222221", "121223", "121322", "131222", "122213", "122312", "132212", "221213",
    "221312", "231212", "112232", "122132", "122231", "113222", "123122", "123221", "223211", "221132",
    "221231", "213212", "223112", "312131", "311222", "321122", "321221", "312212", "322112", "322211",
    "212123", "212321", "232121", "111323", "131123", "131321", "112313", "132113", "132311", "211313",
    "231113", "231311", "112133", "112331", "132131", "113123", "113321", "133121", "313121", "211331",
    "231131", "213113", "213311", "213131", "311123", "311321", "331121", "312113", "312311", "332111",
    "314111", "221411", "431111", "111224", "111422", "121124", "121421", "141122", "141221", "112214",
    "112412", "122114", "122411", "142112", "142211", "241211", "221114", "413111", "241112", "134111",
    "111242", "121142", "121241", "114212", "124112", "124211", "411212", "421112", "421211", "212141",
    "214121", "412121", "111143", "111341", "131141", "114113", "114311", "411113", "411311", "113141",
    "114131", "311141", "411131", "211412", "211214", "211232", "2331112",
];

fn encode_code128b(code: &str) -> Result<(Vec<bool>, String)> {
    if code.is_empty() || code.len() > 80 {
        return Err(ParamError(
            "code128 input must be 1..=80 printable ASCII characters".into(),
        ));
    }
    let mut values: Vec<usize> = Vec::with_capacity(code.len() + 3);
    values.push(104); // Start Code B
    let mut checksum: usize = 104;
    for (idx, b) in code.bytes().enumerate() {
        if !(32..=126).contains(&b) {
            return Err(ParamError(format!(
                "code128 input contains non-printable ASCII byte 0x{b:02x}"
            )));
        }
        let val = (b - 32) as usize;
        values.push(val);
        checksum = (checksum + (idx + 1) * val) % 103;
    }
    values.push(checksum);
    values.push(106); // Stop

    let mut modules = Vec::with_capacity(values.len() * 11 + 2);
    for v in values {
        let pat = CODE128_PATTERNS[v];
        for (i, ch) in pat.bytes().enumerate() {
            let run = (ch - b'0') as usize;
            let is_bar = i % 2 == 0;
            for _ in 0..run {
                modules.push(is_bar);
            }
        }
    }
    Ok((modules, code.to_string()))
}

const EAN13_L: [&str; 10] = [
    "0001101", "0011001", "0010011", "0111101", "0100011",
    "0110001", "0101111", "0111011", "0110111", "0001011",
];
const EAN13_G: [&str; 10] = [
    "0100111", "0110011", "0011011", "0100001", "0011101",
    "0111001", "0000101", "0010001", "0001001", "0010111",
];
const EAN13_R: [&str; 10] = [
    "1110010", "1100110", "1101100", "1000010", "1011100",
    "1001110", "1010000", "1000100", "1001000", "1110100",
];
const EAN13_PARITY: [&str; 10] = [
    "LLLLLL", "LLGLGG", "LLGGLG", "LLGGGL", "LGLLGG",
    "LGGLLG", "LGGGLL", "LGLGLG", "LGLGGL", "LGGLGL",
];

fn encode_ean13(code: &str) -> Result<(Vec<bool>, String)> {
    let trimmed = code.trim();
    if (trimmed.len() != 12 && trimmed.len() != 13) || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParamError(
            "ean13 input must be 12 digits (auto-check) or 13 digits (validated)".into(),
        ));
    }
    let digits: Vec<usize> = trimmed.bytes().map(|b| (b - b'0') as usize).collect();
    let sum: usize = digits[0..12]
        .iter()
        .enumerate()
        .map(|(i, &d)| if i % 2 == 0 { d } else { d * 3 })
        .sum();
    let check = (10 - (sum % 10)) % 10;

    let full_digits: Vec<usize> = if digits.len() == 13 {
        if digits[12] != check {
            return Err(ParamError(format!(
                "invalid EAN-13 check digit: got {}, expected {check}",
                digits[12]
            )));
        }
        digits
    } else {
        let mut v = digits;
        v.push(check);
        v
    };

    let display: String = full_digits.iter().map(|d| (b'0' + *d as u8) as char).collect();
    let mut bits = String::with_capacity(95);
    bits.push_str("101"); // Start guard
    let parity = EAN13_PARITY[full_digits[0]].as_bytes();
    for i in 0..6 {
        let d = full_digits[i + 1];
        if parity[i] == b'L' {
            bits.push_str(EAN13_L[d]);
        } else {
            bits.push_str(EAN13_G[d]);
        }
    }
    bits.push_str("01010"); // Center guard
    for i in 0..6 {
        let d = full_digits[i + 7];
        bits.push_str(EAN13_R[d]);
    }
    bits.push_str("101"); // End guard

    let modules: Vec<bool> = bits.bytes().map(|b| b == b'1').collect();
    Ok((modules, display))
}

/// Generate a crisp deterministic 1D barcode SVG (Code 128 or EAN-13).
pub fn barcode_svg(code: &str, symbology: &str, opts: &Value) -> Result<String> {
    let map = validate_opts_keys(
        opts,
        &["height", "module_width", "margin", "show_text", "fg", "bg"],
    )?;

    let height = match map.get("height") {
        None | Some(Value::Null) => 80u32,
        Some(v) => {
            let h = v
                .as_i64()
                .ok_or_else(|| ParamError("opts.height must be an integer in 24..=1000".into()))?;
            if !(24..=1000).contains(&h) {
                return Err(ParamError(format!("opts.height ({h}) must be in 24..=1000")));
            }
            h as u32
        }
    };

    let module_width = match map.get("module_width") {
        None | Some(Value::Null) => 2u32,
        Some(v) => {
            let m = v
                .as_i64()
                .ok_or_else(|| ParamError("opts.module_width must be an integer in 1..=10".into()))?;
            if !(1..=10).contains(&m) {
                return Err(ParamError(format!(
                    "opts.module_width ({m}) must be in 1..=10"
                )));
            }
            m as u32
        }
    };

    let margin = match map.get("margin") {
        None | Some(Value::Null) => 16u32,
        Some(v) => {
            let m = v
                .as_i64()
                .ok_or_else(|| ParamError("opts.margin must be an integer in 0..=64".into()))?;
            if !(0..=64).contains(&m) {
                return Err(ParamError(format!("opts.margin ({m}) must be in 0..=64")));
            }
            m as u32
        }
    };

    let show_text = match map.get("show_text") {
        None | Some(Value::Null) => true,
        Some(v) => v
            .as_bool()
            .ok_or_else(|| ParamError("opts.show_text must be a boolean".into()))?,
    };

    let fg_hex = match map.get("fg") {
        None | Some(Value::Null) => "#000000".to_string(),
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| ParamError("opts.fg must be a hex color string".into()))?;
            let (r, g, b) = parse_hex_rgb(s, "opts.fg")?;
            format!("#{r:02x}{g:02x}{b:02x}")
        }
    };

    let bg_hex = match map.get("bg") {
        None | Some(Value::Null) => "#ffffff".to_string(),
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| ParamError("opts.bg must be a hex color string".into()))?;
            let (r, g, b) = parse_hex_rgb(s, "opts.bg")?;
            format!("#{r:02x}{g:02x}{b:02x}")
        }
    };

    let (modules, label) = match symbology.trim().to_ascii_lowercase().as_str() {
        "code128" | "code-128" | "code_128" => encode_code128b(code)?,
        "ean13" | "ean-13" | "ean_13" => encode_ean13(code)?,
        other => {
            return Err(ParamError(format!(
                "unsupported barcode symbology '{other}'; expected 'code128' or 'ean13'"
            )))
        }
    };

    let bar_area_w = (modules.len() as u32) * module_width;
    let total_w = bar_area_w + 2 * margin;
    let text_h = if show_text { 22u32 } else { 0u32 };
    let total_h = height + 2 * margin + text_h;

    let mut rects = String::with_capacity(modules.len() * 16);
    let mut i = 0usize;
    while i < modules.len() {
        if modules[i] {
            let start = i;
            while i < modules.len() && modules[i] {
                i += 1;
            }
            let x = margin + (start as u32) * module_width;
            let rw = ((i - start) as u32) * module_width;
            rects.push_str(&format!(
                r#"<rect x="{x}" y="{margin}" width="{rw}" height="{height}"/>"#
            ));
        } else {
            i += 1;
        }
    }

    let text_el = if show_text {
        let cx = (total_w as f64) / 2.0;
        let ty = margin + height + 16;
        format!(
            r#"<text x="{cx:.1}" y="{ty}" text-anchor="middle" font-family="Sarasa Mono TC" font-size="13" fill="{fg_hex}">{}</text>"#,
            xml_escape(&label)
        )
    } else {
        String::new()
    };

    Ok(format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{total_w}" height="{total_h}" viewBox="0 0 {total_w} {total_h}" shape-rendering="crispEdges"><rect width="{total_w}" height="{total_h}" fill="{bg_hex}"/><g fill="{fg_hex}">{rects}</g>{text_el}</svg>"##
    ))
}

/// Generate a crisp 1D barcode PNG (Code 128 or EAN-13) with embedded Sarasa Mono TC text.
pub fn barcode_png(code: &str, symbology: &str, opts: &Value) -> Result<Vec<u8>> {
    let svg = barcode_svg(code, symbology, opts)?;
    svg_to_png(&svg, 2.0)
}

// =========================================================================
// Taiwan MOF E-Invoice Left QR (統一發票左 QR) & TWQR Payment QR
// =========================================================================

/// Validate Taiwan MOF 統一發票左 QR 77-char fixed header and render a crisp scannable PNG.
#[allow(clippy::too_many_arguments)]
pub fn tw_einvoice_qr_png(
    invoice_no: &str,
    roc_date: &str,
    random_code: &str,
    sales_amt: i32,
    total_amt: i32,
    buyer_ubn: &str,
    seller_ubn: &str,
    opts: &Value,
) -> Result<Vec<u8>> {
    let inv = invoice_no.trim();
    if inv.len() != 10
        || !inv.as_bytes()[0..2].iter().all(|b| b.is_ascii_uppercase())
        || !inv.as_bytes()[2..10].iter().all(|b| b.is_ascii_digit())
    {
        return Err(ParamError(format!(
            "invoice_no ('{invoice_no}') must be 2 uppercase ASCII letters followed by 8 digits (e.g. AB12345678)"
        )));
    }

    let dt = roc_date.trim();
    if dt.len() != 7 || !dt.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParamError(format!(
            "roc_date ('{roc_date}') must be 7 digits YYYMMDD (e.g. 1151220)"
        )));
    }
    let mm: u32 = dt[3..5].parse().unwrap_or(0);
    let dd: u32 = dt[5..7].parse().unwrap_or(0);
    if !(1..=12).contains(&mm) || !(1..=31).contains(&dd) {
        return Err(ParamError(format!(
            "roc_date ('{roc_date}') has out-of-range month/day ({mm:02}/{dd:02})"
        )));
    }

    let rnd = random_code.trim();
    if rnd.len() != 4 || !rnd.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParamError(format!(
            "random_code ('{random_code}') must be exactly 4 digits"
        )));
    }

    if sales_amt < 0 || total_amt < 0 {
        return Err(ParamError(format!(
            "sales_amt ({sales_amt}) and total_amt ({total_amt}) must be non-negative"
        )));
    }

    let buyer = buyer_ubn.trim();
    if buyer.len() != 8 || !buyer.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParamError(format!(
            "buyer_ubn ('{buyer_ubn}') must be 8 digits (use '00000000' for B2C)"
        )));
    }

    let seller = seller_ubn.trim();
    if seller.len() != 8 || !seller.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParamError(format!(
            "seller_ubn ('{seller_ubn}') must be 8 digits"
        )));
    }

    let map = validate_opts_keys(
        opts,
        &["aes_cipher", "items", "size", "ec_level", "fg", "bg", "margin"],
    )?;

    let aes_cipher = match map.get("aes_cipher") {
        None | Some(Value::Null) => "000000000000000000000000".to_string(),
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| ParamError("opts.aes_cipher must be a 24-character string".into()))?;
            if s.len() != 24 {
                return Err(ParamError(format!(
                    "opts.aes_cipher length ({}) must be exactly 24 characters",
                    s.len()
                )));
            }
            s.to_string()
        }
    };

    // Exact 77-char MOF fixed header:
    // 10 (invoice_no) + 7 (roc_date) + 4 (random) + 8 (sales_hex) + 8 (total_hex) + 8 (buyer) + 8 (seller) + 24 (aes) = 77
    let mut payload = format!(
        "{inv}{dt}{rnd}{:08x}{:08x}{buyer}{seller}{aes_cipher}",
        sales_amt as u32, total_amt as u32
    );
    debug_assert_eq!(payload.len(), 77);

    if let Some(items_val) = map.get("items") {
        if !items_val.is_null() {
            match items_val {
                Value::Array(arr) => {
                    let count = arr.len();
                    payload.push_str(&format!(":**********:{count}:{count}:1"));
                    for item in arr {
                        let obj = item.as_object().ok_or_else(|| {
                            ParamError("each element of opts.items must be an object {name, qty, price}".into())
                        })?;
                        let name = obj
                            .get("name")
                            .and_then(|v| v.as_str())
                            .ok_or_else(|| ParamError("item.name must be a string".into()))?;
                        let qty = obj
                            .get("qty")
                            .and_then(|v| v.as_i64())
                            .ok_or_else(|| ParamError("item.qty must be an integer".into()))?;
                        let price = obj
                            .get("price")
                            .and_then(|v| v.as_i64())
                            .ok_or_else(|| ParamError("item.price must be an integer".into()))?;
                        let safe_name = name.replace(':', " ");
                        payload.push_str(&format!(":{safe_name}:{qty}:{price}"));
                    }
                }
                Value::String(raw) => {
                    if !raw.is_empty() {
                        if raw.starts_with(':') {
                            payload.push_str(raw);
                        } else {
                            payload.push(':');
                            payload.push_str(raw);
                        }
                    }
                }
                _ => {
                    return Err(ParamError(
                        "opts.items must be an array of {name, qty, price} objects or a string"
                            .into(),
                    ))
                }
            }
        }
    }

    let cfg = parse_qr_opts(map)?;
    render_qr_png_with_cfg(&payload, &cfg)
}

fn percent_encode_utf8(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Generate a Taiwan TWQR (TWQRP://) transfer payment QR PNG, round-trip decodable by qr_decode.
pub fn twqr_png(
    bank_code: &str,
    account: &str,
    amount: Option<i32>,
    memo: Option<&str>,
    opts: &Value,
) -> Result<Vec<u8>> {
    let bank = bank_code.trim();
    if bank.len() != 3 || !bank.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParamError(format!(
            "bank_code ('{bank_code}') must be a 3-digit Taiwan FISC bank code (e.g. 004, 822)"
        )));
    }

    let acct = account.trim();
    if !(10..=16).contains(&acct.len()) || !acct.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParamError(format!(
            "account ('{account}') must be 10..=16 ASCII digits"
        )));
    }
    let acct16 = format!("{acct:0>16}");

    let map = validate_opts_keys(opts, &["size", "ec_level", "fg", "bg", "margin"])?;
    let cfg = parse_qr_opts(map)?;

    let mut payload = format!(
        "TWQRP://%E5%80%8B%E4%BA%BA%E8%BD%89%E5%B8%B3/158/02/V1?D5={bank}&D6={acct16}&D10=901"
    );

    if let Some(amt) = amount {
        if !(1..=2_000_000).contains(&amt) {
            return Err(ParamError(format!(
                "amount ({amt}) must be in 1..=2000000 TWD"
            )));
        }
        payload.push_str(&format!("&D1={}", (amt as i64) * 100));
    }

    if let Some(m) = memo {
        let trimmed = m.trim();
        if trimmed.chars().count() > 40 {
            return Err(ParamError(
                "memo must be at most 40 characters".into(),
            ));
        }
        if !trimmed.is_empty() {
            payload.push_str(&format!("&D9={}", percent_encode_utf8(trimmed)));
        }
    }

    render_qr_png_with_cfg(&payload, &cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qr_roundtrip_and_twqr_and_einvoice() {
        // Basic QR round-trip
        let png = qr_png("https://bunko666-cloud.github.io/baseniao", &json!({"size": 256, "ec_level": "M"})).unwrap();
        let dec = qr_decode(&png).unwrap();
        assert_eq!(dec["count"], 1);
        assert_eq!(dec["items"][0]["payload"], "https://bunko666-cloud.github.io/baseniao");
        assert_eq!(dec["items"][0]["ec_level"], "M");

        // SVG generation
        let svg = qr_svg("hello baseniao", &json!({})).unwrap();
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));

        // Unknown option rejected
        assert!(qr_png("hello", &json!({"unknown_opt": 1})).is_err());

        // TWQR round-trip
        let twqr = twqr_png("004", "001234567890", Some(500), Some("Coffee"), &json!({"size": 300})).unwrap();
        let dec_twqr = qr_decode(&twqr).unwrap();
        assert_eq!(dec_twqr["count"], 1);
        let p = dec_twqr["items"][0]["payload"].as_str().unwrap();
        assert!(p.starts_with("TWQRP://"));
        assert!(p.contains("D5=004"));
        assert!(p.contains("D6=0000001234567890"));
        assert!(p.contains("D1=50000"));
        assert!(p.contains("D9=Coffee"));

        // Taiwan E-Invoice round-trip
        let einv = tw_einvoice_qr_png(
            "AB12345678",
            "1151220",
            "4321",
            1000,
            1050,
            "00000000",
            "12345678",
            &json!({"size": 320, "items": [{"name": "Coffee", "qty": 2, "price": 525}]}),
        )
        .unwrap();
        let dec_einv = qr_decode(&einv).unwrap();
        assert_eq!(dec_einv["count"], 1);
        let ep = dec_einv["items"][0]["payload"].as_str().unwrap();
        assert!(ep.starts_with("AB1234567811512204321000003e80000041a0000000012345678000000000000000000000000"));
        assert!(ep.contains(":Coffee:2:525"));
    }

    #[test]
    fn test_barcodes_code128_and_ean13() {
        let c128_svg = barcode_svg("BASENIAO-020", "code128", &json!({})).unwrap();
        assert!(c128_svg.starts_with("<svg ") && c128_svg.contains("BASENIAO-020"));
        let c128_png = barcode_png("BASENIAO-020", "code128", &json!({})).unwrap();
        assert!(c128_png.starts_with(&[0x89, b'P', b'N', b'G']));

        // EAN-13 auto-check (12 digits -> 13 digits: 471008841201 -> check digit)
        let ean_svg = barcode_svg("471008841201", "ean13", &json!({})).unwrap();
        assert!(ean_svg.starts_with("<svg "));
        let ean_png = barcode_png("471008841201", "ean13", &json!({})).unwrap();
        assert!(ean_png.starts_with(&[0x89, b'P', b'N', b'G']));

        // Invalid EAN-13 check digit rejected
        assert!(barcode_svg("4006381333930", "ean13", &json!({})).is_err());
        // Valid EAN-13 check digit accepted
        assert!(barcode_svg("4006381333931", "ean13", &json!({})).is_ok());
    }
}
