//! Pure-Rust SVG -> PNG rasterization (resvg + tiny-skia + embedded DejaVu Sans)
//! and SVG Data URI encoding. Zero external C library or system font dependencies.

use crate::themes::{ParamError, Result};
use base64::Engine;
use resvg::{tiny_skia, usvg};
use std::sync::{Arc, OnceLock};

static DEJAVU_REGULAR: &[u8] = include_bytes!("../assets/DejaVuSans.ttf");
static DEJAVU_BOLD: &[u8] = include_bytes!("../assets/DejaVuSans-Bold.ttf");

static FONT_DB: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new();

fn embedded_font_db() -> Arc<usvg::fontdb::Database> {
    FONT_DB
        .get_or_init(|| {
            let mut db = usvg::fontdb::Database::new();
            db.load_font_data(DEJAVU_REGULAR.to_vec());
            db.load_font_data(DEJAVU_BOLD.to_vec());
            db.set_sans_serif_family("DejaVu Sans");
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
    opt.font_family = "DejaVu Sans".to_string();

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
    opt.font_family = "DejaVu Sans".to_string();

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
