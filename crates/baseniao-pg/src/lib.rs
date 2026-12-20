//! 八色鳥 (baseniao) 0.2.0 — PostgreSQL 19 pgrx Extension Wrapper.
//!
//! 29 IMMUTABLE + PARALLEL SAFE pure functions delegating 100% of logic to `baseniao-core`:
//!   - Group A (12): SVG chart generators (line, multi_line, bar, grouped_bar, scatter, hist,
//!     boxplot, heatmap, funnel, pie, sparkline, timeline)
//!   - Group B (4): SVG rasterization / encoding & 16 curated themes (svg_to_png, svg_data_uri,
//!     palette, themes)
//!   - Group E (6): Image privacy (EXIF/GPS inspect & strip), resize, watermark, 64-bit pHash
//!   - Group F (7): QR (SVG/PNG/decode), Barcodes (Code128/EAN-13), Taiwan E-Invoice QR & TWQR.

use baseniao_core::{charts, codes, imaging, render, themes, ParamError, Result};
use pgrx::prelude::*;
use pgrx::JsonB;

::pgrx::pg_module_magic!(name, version);

fn fail(msg: String) -> ! {
    ereport!(
        ERROR,
        PgSqlErrorCode::ERRCODE_INVALID_PARAMETER_VALUE,
        format!("baseniao: {msg}")
    );
}

fn ok<T>(r: Result<T>) -> T {
    match r {
        Ok(v) => v,
        Err(ParamError(m)) => fail(m),
    }
}

// =========================================================================
// Group A: 12 Chart SVG Generators (v0.1.0 backward compatible)
// =========================================================================

#[pg_extern(immutable, parallel_safe)]
fn baseniao_line_svg(
    labels: Vec<Option<String>>,
    values: Vec<Option<f64>>,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(charts::line_svg(&labels, &values, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_multi_line_svg(
    labels: Vec<Option<String>>,
    series: JsonB,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(charts::multi_line_svg(&labels, &series.0, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_bar_svg(
    labels: Vec<Option<String>>,
    values: Vec<Option<f64>>,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(charts::bar_svg(&labels, &values, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_grouped_bar_svg(
    labels: Vec<Option<String>>,
    series: JsonB,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(charts::grouped_bar_svg(&labels, &series.0, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_scatter_svg(
    x: Vec<Option<f64>>,
    y: Vec<Option<f64>>,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(charts::scatter_svg(&x, &y, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_hist_svg(
    values: Vec<Option<f64>>,
    bins: default!(i32, 12),
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(charts::hist_svg(&values, bins, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_boxplot_svg(
    groups: Vec<Option<String>>,
    data: JsonB,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(charts::boxplot_svg(&groups, &data.0, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_heatmap_svg(
    row_labels: Vec<Option<String>>,
    col_labels: Vec<Option<String>>,
    matrix: JsonB,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(charts::heatmap_svg(&row_labels, &col_labels, &matrix.0, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_funnel_svg(
    stages: Vec<Option<String>>,
    values: Vec<Option<f64>>,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(charts::funnel_svg(&stages, &values, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_pie_svg(
    labels: Vec<Option<String>>,
    values: Vec<Option<f64>>,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(charts::pie_svg(&labels, &values, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_sparkline_svg(
    values: Vec<Option<f64>>,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(charts::sparkline_svg(&values, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_timeline_svg(items: JsonB, opts: default!(JsonB, "'{}'::jsonb")) -> String {
    ok(charts::timeline_svg(&items.0, &opts.0))
}

// =========================================================================
// Group B: Rasterization & Theme Utilities (4 functions, v0.1.0)
// =========================================================================

#[pg_extern(immutable, parallel_safe)]
fn baseniao_svg_to_png(svg: &str, scale: default!(f64, 2.0)) -> Vec<u8> {
    ok(render::svg_to_png(svg, scale))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_svg_data_uri(svg: &str) -> String {
    ok(render::svg_data_uri(svg))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_palette(theme: default!(&str, "'pitta_nympha'")) -> JsonB {
    let t = ok(themes::get_theme(theme));
    JsonB(themes::theme_to_json(t))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_themes() -> JsonB {
    JsonB(themes::all_themes_json())
}

// =========================================================================
// Group E: Image Privacy, Resize, Watermark & Perceptual Hash (6 functions)
// =========================================================================

#[pg_extern(immutable, parallel_safe)]
fn baseniao_img_inspect(img: Vec<u8>) -> JsonB {
    JsonB(ok(imaging::img_inspect(&img)))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_img_strip_exif(
    img: Vec<u8>,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> Vec<u8> {
    ok(imaging::img_strip_exif(&img, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_img_resize(
    img: Vec<u8>,
    max_width: i32,
    max_height: i32,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> Vec<u8> {
    ok(imaging::img_resize(&img, max_width, max_height, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_img_watermark(
    img: Vec<u8>,
    label: &str,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> Vec<u8> {
    ok(imaging::img_watermark(&img, label, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_img_phash(img: Vec<u8>) -> String {
    ok(imaging::img_phash(&img))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_img_phash_distance(hash_a: &str, hash_b: &str) -> i32 {
    ok(imaging::img_phash_distance(hash_a, hash_b))
}

// =========================================================================
// Group F: Barcodes, QR Codes, Taiwan E-Invoice & TWQR (7 functions)
// =========================================================================

#[pg_extern(immutable, parallel_safe)]
fn baseniao_qr_svg(
    payload: &str,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(codes::qr_svg(payload, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_qr_png(
    payload: &str,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> Vec<u8> {
    ok(codes::qr_png(payload, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_qr_decode(img: Vec<u8>) -> JsonB {
    JsonB(ok(codes::qr_decode(&img)))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_barcode_svg(
    code: &str,
    symbology: default!(&str, "'code128'"),
    opts: default!(JsonB, "'{}'::jsonb"),
) -> String {
    ok(codes::barcode_svg(code, symbology, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_barcode_png(
    code: &str,
    symbology: default!(&str, "'code128'"),
    opts: default!(JsonB, "'{}'::jsonb"),
) -> Vec<u8> {
    ok(codes::barcode_png(code, symbology, &opts.0))
}

#[pg_extern(immutable, parallel_safe)]
#[allow(clippy::too_many_arguments)]
fn baseniao_tw_einvoice_qr_png(
    invoice_no: &str,
    roc_date: &str,
    random_code: &str,
    sales_amt: i32,
    total_amt: i32,
    buyer_ubn: &str,
    seller_ubn: &str,
    opts: default!(JsonB, "'{}'::jsonb"),
) -> Vec<u8> {
    ok(codes::tw_einvoice_qr_png(
        invoice_no,
        roc_date,
        random_code,
        sales_amt,
        total_amt,
        buyer_ubn,
        seller_ubn,
        &opts.0,
    ))
}

#[pg_extern(immutable, parallel_safe)]
fn baseniao_twqr_png(
    bank_code: &str,
    account: &str,
    amount: default!(Option<i32>, "NULL"),
    memo: default!(Option<&str>, "NULL"),
    opts: default!(JsonB, "'{}'::jsonb"),
) -> Vec<u8> {
    ok(codes::twqr_png(bank_code, account, amount, memo, &opts.0))
}

#[cfg(test)]
mod unit_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_v010_themes_and_v020_codes_via_core() {
        assert_eq!(themes::THEMES.len(), 16);
        let qr = codes::qr_png("baseniao v0.2.0", &json!({})).unwrap();
        let dec = codes::qr_decode(&qr).unwrap();
        assert_eq!(dec["count"], 1);
        assert_eq!(dec["items"][0]["payload"], "baseniao v0.2.0");
    }
}
