//! 12 Pure-Rust SVG Chart Generators for baseniao (八色鳥).

use crate::svg::{
    fmt_num, nice_ticks, truncate_label, xml_escape, ChartOpts, PlotRect, SvgBuilder, FONT_FAMILY,
};
use crate::themes::{contrast_text_color, interpolate_gradient, ParamError, Result};
use serde_json::Value;
use std::collections::HashMap;
use std::fmt::Write;

fn clean_labels(labels: &[Option<String>]) -> Vec<String> {
    labels
        .iter()
        .enumerate()
        .map(|(i, o)| o.clone().unwrap_or_else(|| format!("{}", i + 1)))
        .collect()
}

fn validate_finite_opt(v: Option<f64>, ctx: &str) -> Result<Option<f64>> {
    match v {
        None => Ok(None),
        Some(x) if x.is_finite() => Ok(Some(x)),
        Some(_) => Err(ParamError(format!("{ctx}: non-finite number (NaN/Inf)"))),
    }
}

fn parse_series(series: &Value, expected_len: usize) -> Result<Vec<(String, Vec<Option<f64>>)>> {
    let arr = series
        .as_array()
        .ok_or_else(|| ParamError("series must be a JSON array of {name, values} objects".into()))?;
    if arr.is_empty() {
        return Err(ParamError("series array must not be empty".into()));
    }
    let mut out = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let obj = item
            .as_object()
            .ok_or_else(|| ParamError(format!("series[{idx}] must be a JSON object")))?;
        let name = obj
            .get("name")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("Series {}", idx + 1));
        let vals_arr = obj
            .get("values")
            .and_then(|v| v.as_array())
            .ok_or_else(|| ParamError(format!("series[{idx}].values must be a JSON array")))?;
        if vals_arr.len() != expected_len {
            return Err(ParamError(format!(
                "series[{idx}] ('{name}') length ({}) does not match labels length ({expected_len})",
                vals_arr.len()
            )));
        }
        let mut vals = Vec::with_capacity(vals_arr.len());
        for (j, v) in vals_arr.iter().enumerate() {
            match v {
                Value::Null => vals.push(None),
                _ => {
                    let n = v.as_f64().filter(|x| x.is_finite()).ok_or_else(|| {
                        ParamError(format!(
                            "series[{idx}].values[{j}] must be a finite number or null"
                        ))
                    })?;
                    vals.push(Some(n));
                }
            }
        }
        out.push((name, vals));
    }
    Ok(out)
}

fn build_line_path(pts: &[(f64, f64)], smooth: bool) -> String {
    if pts.is_empty() {
        return String::new();
    }
    let mut d = String::with_capacity(pts.len() * 24);
    let _ = write!(d, "M {:.2} {:.2}", pts[0].0, pts[0].1);
    if !smooth || pts.len() < 3 {
        for &(x, y) in &pts[1..] {
            let _ = write!(d, " L {:.2} {:.2}", x, y);
        }
        return d;
    }
    // Catmull-Rom to cubic Bezier
    for i in 0..pts.len() - 1 {
        let p0 = if i == 0 { pts[0] } else { pts[i - 1] };
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let p3 = if i + 2 < pts.len() { pts[i + 2] } else { p2 };
        let c1x = p1.0 + (p2.0 - p0.0) / 6.0;
        let c1y = p1.1 + (p2.1 - p0.1) / 6.0;
        let c2x = p2.0 - (p3.0 - p1.0) / 6.0;
        let c2y = p2.1 - (p3.1 - p1.1) / 6.0;
        let _ = write!(
            d,
            " C {:.2} {:.2}, {:.2} {:.2}, {:.2} {:.2}",
            c1x, c1y, c2x, c2y, p2.0, p2.1
        );
    }
    d
}

// =============================================================================
// 1. Line / Area Chart
// =============================================================================

pub fn line_svg(labels: &[Option<String>], values: &[Option<f64>], opts_val: &Value) -> Result<String> {
    let opts = ChartOpts::parse(opts_val, 760.0, 440.0)?;
    if labels.is_empty() || values.is_empty() {
        return Err(ParamError("labels and values must not be empty".into()));
    }
    if labels.len() != values.len() {
        return Err(ParamError(format!(
            "labels length ({}) does not match values length ({})",
            labels.len(),
            values.len()
        )));
    }
    let clean_lbls = clean_labels(labels);
    let mut vals = Vec::with_capacity(values.len());
    let mut finite = Vec::new();
    for &v in values {
        let ov = validate_finite_opt(v, "line values")?;
        if let Some(x) = ov {
            finite.push(x);
        }
        vals.push(ov);
    }
    if finite.is_empty() {
        return Err(ParamError("values must contain at least one non-null number".into()));
    }

    let mut min_v = finite.iter().copied().fold(f64::INFINITY, f64::min);
    let mut max_v = finite.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if opts.area && min_v > 0.0 {
        min_v = 0.0;
    }
    if opts.area && max_v < 0.0 {
        max_v = 0.0;
    }
    let (y_min, y_max, y_ticks) = nice_ticks(min_v, max_v, 6);

    let mut svg = SvgBuilder::new(opts.width, opts.height, opts.theme);
    svg.draw_background();
    let top_y = svg.draw_header(opts.title.as_deref(), opts.subtitle.as_deref(), 24.0) + 12.0;

    let left_pad = if opts.y_label.is_some() { 76.0 } else { 62.0 };
    let right_pad = 28.0;
    let bottom_pad = if opts.x_label.is_some() { 58.0 } else { 42.0 };
    let rect = PlotRect {
        x: left_pad,
        y: top_y,
        w: (opts.width - left_pad - right_pad).max(60.0),
        h: (opts.height - top_y - bottom_pad).max(60.0),
    };

    svg.draw_plot_bg(rect);
    svg.draw_y_axis_and_grid(rect, y_min, y_max, &y_ticks, opts.grid, opts.y_label.as_deref());
    svg.draw_x_axis_line(rect, opts.x_label.as_deref());

    let n = vals.len();
    let x_pad = if n == 1 { rect.w * 0.5 } else { 18.0_f64.min(rect.w * 0.08) };
    let usable_w = (rect.w - 2.0 * x_pad).max(1.0);
    let centers: Vec<f64> = (0..n)
        .map(|i| {
            if n == 1 {
                rect.x + rect.w * 0.5
            } else {
                rect.x + x_pad + (i as f64 / (n - 1) as f64) * usable_w
            }
        })
        .collect();
    svg.draw_x_category_labels(rect, &clean_lbls, &centers);

    let span = (y_max - y_min).max(1e-12);
    let map_y = |v: f64| rect.bottom() - ((v - y_min) / span) * rect.h;
    let base_y = map_y(0.0_f64.clamp(y_min, y_max));

    // Split into contiguous segments across NULL gaps
    let color = opts.theme.palette[0];
    let mut seg: Vec<(f64, f64, f64)> = Vec::new();
    let mut segments: Vec<Vec<(f64, f64, f64)>> = Vec::new();
    for (i, ov) in vals.iter().enumerate() {
        if let Some(v) = ov {
            seg.push((centers[i], map_y(*v), *v));
        } else if !seg.is_empty() {
            segments.push(std::mem::take(&mut seg));
        }
    }
    if !seg.is_empty() {
        segments.push(seg);
    }

    let mut body = String::new();
    for s in &segments {
        let pts: Vec<(f64, f64)> = s.iter().map(|&(x, y, _)| (x, y)).collect();
        if pts.len() >= 2 {
            let line_d = build_line_path(&pts, opts.smooth);
            if opts.area {
                let first_x = pts[0].0;
                let last_x = pts[pts.len() - 1].0;
                let _ = write!(
                    body,
                    r#"<path d="{line_d} L {last_x:.2} {base_y:.2} L {first_x:.2} {base_y:.2} Z" fill="{color}" fill-opacity="0.18"/>"#
                );
            }
            let _ = write!(
                body,
                r#"<path d="{line_d}" fill="none" stroke="{color}" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>"#
            );
        }
        let show_dots = n <= 40;
        for &(px, py, v) in s {
            if show_dots {
                let _ = write!(
                    body,
                    r#"<circle cx="{px:.2}" cy="{py:.2}" r="4.0" fill="{color}" stroke="{bg}" stroke-width="1.6"/>"#,
                    bg = opts.theme.plot_bg
                );
            }
            if opts.show_values {
                let _ = write!(
                    body,
                    r#"<text x="{px:.2}" y="{:.2}" text-anchor="middle" font-family="{FONT_FAMILY}" font-size="9.5" fill="{fg}">{}</text>"#,
                    py - 8.0,
                    xml_escape(&fmt_num(v)),
                    fg = opts.theme.fg
                );
            }
        }
    }
    svg.raw(&body);
    Ok(svg.finish())
}

// =============================================================================
// 2. Multi-Line Chart
// =============================================================================

pub fn multi_line_svg(labels: &[Option<String>], series_val: &Value, opts_val: &Value) -> Result<String> {
    let opts = ChartOpts::parse(opts_val, 800.0, 460.0)?;
    if labels.is_empty() {
        return Err(ParamError("labels must not be empty".into()));
    }
    let clean_lbls = clean_labels(labels);
    let series = parse_series(series_val, clean_lbls.len())?;

    let mut min_v = f64::INFINITY;
    let mut max_v = f64::NEG_INFINITY;
    for (_, vals) in &series {
        for v in vals.iter().flatten() {
            min_v = min_v.min(*v);
            max_v = max_v.max(*v);
        }
    }
    if !min_v.is_finite() {
        return Err(ParamError("series must contain at least one non-null number".into()));
    }
    if opts.area && min_v > 0.0 {
        min_v = 0.0;
    }
    let (y_min, y_max, y_ticks) = nice_ticks(min_v, max_v, 6);

    let mut svg = SvgBuilder::new(opts.width, opts.height, opts.theme);
    svg.draw_background();
    let mut top_y = svg.draw_header(opts.title.as_deref(), opts.subtitle.as_deref(), 24.0) + 6.0;

    if opts.legend {
        let items: Vec<(&str, &str)> = series
            .iter()
            .enumerate()
            .map(|(i, (name, _))| (name.as_str(), opts.theme.palette[i % 8]))
            .collect();
        top_y = svg.draw_horizontal_legend(&items, 24.0, top_y, opts.width - 48.0) + 6.0;
    } else {
        top_y += 6.0;
    }

    let left_pad = if opts.y_label.is_some() { 76.0 } else { 62.0 };
    let right_pad = 28.0;
    let bottom_pad = if opts.x_label.is_some() { 58.0 } else { 42.0 };
    let rect = PlotRect {
        x: left_pad,
        y: top_y,
        w: (opts.width - left_pad - right_pad).max(60.0),
        h: (opts.height - top_y - bottom_pad).max(60.0),
    };

    svg.draw_plot_bg(rect);
    svg.draw_y_axis_and_grid(rect, y_min, y_max, &y_ticks, opts.grid, opts.y_label.as_deref());
    svg.draw_x_axis_line(rect, opts.x_label.as_deref());

    let n = clean_lbls.len();
    let x_pad = if n == 1 { rect.w * 0.5 } else { 18.0_f64.min(rect.w * 0.08) };
    let usable_w = (rect.w - 2.0 * x_pad).max(1.0);
    let centers: Vec<f64> = (0..n)
        .map(|i| {
            if n == 1 {
                rect.x + rect.w * 0.5
            } else {
                rect.x + x_pad + (i as f64 / (n - 1) as f64) * usable_w
            }
        })
        .collect();
    svg.draw_x_category_labels(rect, &clean_lbls, &centers);

    let span = (y_max - y_min).max(1e-12);
    let map_y = |v: f64| rect.bottom() - ((v - y_min) / span) * rect.h;
    let base_y = map_y(0.0_f64.clamp(y_min, y_max));

    let mut body = String::new();
    for (s_idx, (_, vals)) in series.iter().enumerate() {
        let color = opts.theme.palette[s_idx % 8];
        let mut seg: Vec<(f64, f64, f64)> = Vec::new();
        let mut segments: Vec<Vec<(f64, f64, f64)>> = Vec::new();
        for (i, ov) in vals.iter().enumerate() {
            if let Some(v) = ov {
                seg.push((centers[i], map_y(*v), *v));
            } else if !seg.is_empty() {
                segments.push(std::mem::take(&mut seg));
            }
        }
        if !seg.is_empty() {
            segments.push(seg);
        }
        for s in &segments {
            let pts: Vec<(f64, f64)> = s.iter().map(|&(x, y, _)| (x, y)).collect();
            if pts.len() >= 2 {
                let line_d = build_line_path(&pts, opts.smooth);
                if opts.area {
                    let _ = write!(
                        body,
                        r#"<path d="{line_d} L {:.2} {base_y:.2} L {:.2} {base_y:.2} Z" fill="{color}" fill-opacity="0.12"/>"#,
                        pts[pts.len() - 1].0,
                        pts[0].0
                    );
                }
                let _ = write!(
                    body,
                    r#"<path d="{line_d}" fill="none" stroke="{color}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>"#
                );
            }
            if n <= 32 {
                for &(px, py, _) in s {
                    let _ = write!(
                        body,
                        r#"<circle cx="{px:.2}" cy="{py:.2}" r="3.6" fill="{color}" stroke="{bg}" stroke-width="1.5"/>"#,
                        bg = opts.theme.plot_bg
                    );
                }
            }
        }
    }
    svg.raw(&body);
    Ok(svg.finish())
}

// =============================================================================
// 3. Bar Chart (Vertical & Horizontal)
// =============================================================================

pub fn bar_svg(labels: &[Option<String>], values: &[Option<f64>], opts_val: &Value) -> Result<String> {
    let opts = ChartOpts::parse(opts_val, 760.0, 440.0)?;
    if labels.is_empty() || values.is_empty() {
        return Err(ParamError("labels and values must not be empty".into()));
    }
    if labels.len() != values.len() {
        return Err(ParamError(format!(
            "labels length ({}) does not match values length ({})",
            labels.len(),
            values.len()
        )));
    }
    let clean_lbls = clean_labels(labels);
    let mut vals = Vec::with_capacity(values.len());
    for &v in values {
        vals.push(validate_finite_opt(v, "bar values")?.unwrap_or(0.0));
    }

    let min_v = vals.iter().copied().fold(0.0_f64, f64::min);
    let max_v = vals.iter().copied().fold(0.0_f64, f64::max);
    let (v_min, v_max, ticks) = nice_ticks(min_v, max_v, 6);

    let mut svg = SvgBuilder::new(opts.width, opts.height, opts.theme);
    svg.draw_background();
    let top_y = svg.draw_header(opts.title.as_deref(), opts.subtitle.as_deref(), 24.0) + 12.0;

    if opts.horizontal {
        let max_lbl_len = clean_lbls.iter().map(|s| s.chars().count()).max().unwrap_or(4).min(18);
        let left_pad = (max_lbl_len as f64 * 6.8 + 26.0).clamp(72.0, 175.0);
        let right_pad = if opts.show_values { 56.0 } else { 28.0 };
        let bottom_pad = if opts.x_label.is_some() { 54.0 } else { 38.0 };
        let rect = PlotRect {
            x: left_pad,
            y: top_y,
            w: (opts.width - left_pad - right_pad).max(60.0),
            h: (opts.height - top_y - bottom_pad).max(60.0),
        };
        svg.draw_plot_bg(rect);
        let span = (v_max - v_min).max(1e-12);
        let map_x = |v: f64| rect.x + ((v - v_min) / span) * rect.w;
        let zero_x = map_x(0.0_f64.clamp(v_min, v_max));

        let mut body = String::new();
        for &t in &ticks {
            let px = map_x(t);
            if px < rect.x - 1.0 || px > rect.right() + 1.0 {
                continue;
            }
            if opts.grid {
                let _ = write!(
                    body,
                    r#"<line x1="{px:.1}" y1="{:.1}" x2="{px:.1}" y2="{:.1}" stroke="{}" stroke-width="1"/>"#,
                    rect.y, rect.bottom(), opts.theme.grid
                );
            }
            let _ = write!(
                body,
                r#"<text x="{px:.1}" y="{:.1}" text-anchor="middle" font-family="{FONT_FAMILY}" font-size="10.5" fill="{}">{}</text>"#,
                rect.bottom() + 16.0,
                opts.theme.muted,
                xml_escape(&fmt_num(t))
            );
        }
        let _ = write!(
            body,
            r#"<line x1="{zero_x:.1}" y1="{:.1}" x2="{zero_x:.1}" y2="{:.1}" stroke="{}" stroke-width="1.3"/>"#,
            rect.y, rect.bottom(), opts.theme.axis
        );

        let slot = rect.h / vals.len() as f64;
        let bar_h = (slot * 0.66).clamp(4.0, 40.0);
        for (i, (&v, lbl)) in vals.iter().zip(&clean_lbls).enumerate() {
            let cy = rect.y + (i as f64 + 0.5) * slot;
            let x_val = map_x(v);
            let bx = x_val.min(zero_x);
            let bw = (x_val - zero_x).abs().max(1.0);
            let color = opts.theme.palette[i % 8];
            let _ = write!(
                body,
                r#"<rect x="{bx:.2}" y="{:.2}" width="{bw:.2}" height="{bar_h:.2}" rx="3" fill="{color}"/>"#,
                cy - bar_h * 0.5
            );
            let _ = write!(
                body,
                r#"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="{FONT_FAMILY}" font-size="10.5" fill="{}">{}</text>"#,
                rect.x - 8.0,
                cy + 3.8,
                opts.theme.fg,
                xml_escape(&truncate_label(lbl, 18))
            );
            if opts.show_values {
                let (tx, anchor) = if v >= 0.0 {
                    (bx + bw + 6.0, "start")
                } else {
                    (bx - 6.0, "end")
                };
                let _ = write!(
                    body,
                    r#"<text x="{tx:.1}" y="{:.1}" text-anchor="{anchor}" font-family="{FONT_FAMILY}" font-size="10" fill="{}">{}</text>"#,
                    cy + 3.5,
                    opts.theme.muted,
                    xml_escape(&fmt_num(v))
                );
            }
        }
        svg.raw(&body);
        svg.draw_x_axis_line(rect, opts.x_label.as_deref());
    } else {
        let left_pad = if opts.y_label.is_some() { 76.0 } else { 62.0 };
        let right_pad = 28.0;
        let bottom_pad = if opts.x_label.is_some() { 58.0 } else { 42.0 };
        let rect = PlotRect {
            x: left_pad,
            y: top_y,
            w: (opts.width - left_pad - right_pad).max(60.0),
            h: (opts.height - top_y - bottom_pad).max(60.0),
        };
        svg.draw_plot_bg(rect);
        svg.draw_y_axis_and_grid(rect, v_min, v_max, &ticks, opts.grid, opts.y_label.as_deref());
        svg.draw_x_axis_line(rect, opts.x_label.as_deref());

        let span = (v_max - v_min).max(1e-12);
        let map_y = |v: f64| rect.bottom() - ((v - v_min) / span) * rect.h;
        let zero_y = map_y(0.0_f64.clamp(v_min, v_max));

        let slot = rect.w / vals.len() as f64;
        let bar_w = (slot * 0.64).clamp(4.0, 64.0);
        let centers: Vec<f64> = (0..vals.len())
            .map(|i| rect.x + (i as f64 + 0.5) * slot)
            .collect();
        svg.draw_x_category_labels(rect, &clean_lbls, &centers);

        let mut body = String::new();
        if v_min < 0.0 && v_max > 0.0 {
            let _ = write!(
                body,
                r#"<line x1="{:.1}" y1="{zero_y:.1}" x2="{:.1}" y2="{zero_y:.1}" stroke="{}" stroke-width="1.3"/>"#,
                rect.x, rect.right(), opts.theme.axis
            );
        }
        for (i, &v) in vals.iter().enumerate() {
            let cx = centers[i];
            let y_val = map_y(v);
            let by = y_val.min(zero_y);
            let bh = (y_val - zero_y).abs().max(1.0);
            let color = opts.theme.palette[i % 8];
            let _ = write!(
                body,
                r#"<rect x="{:.2}" y="{by:.2}" width="{bar_w:.2}" height="{bh:.2}" rx="3" fill="{color}"/>"#,
                cx - bar_w * 0.5
            );
            if opts.show_values {
                let ty = if v >= 0.0 { by - 5.0 } else { by + bh + 12.0 };
                let _ = write!(
                    body,
                    r#"<text x="{cx:.2}" y="{ty:.2}" text-anchor="middle" font-family="{FONT_FAMILY}" font-size="10" fill="{}">{}</text>"#,
                    opts.theme.fg,
                    xml_escape(&fmt_num(v))
                );
            }
        }
        svg.raw(&body);
    }

    Ok(svg.finish())
}

// =============================================================================
// 4. Grouped / Stacked Bar Chart
// =============================================================================

pub fn grouped_bar_svg(labels: &[Option<String>], series_val: &Value, opts_val: &Value) -> Result<String> {
    let opts = ChartOpts::parse(opts_val, 800.0, 460.0)?;
    if labels.is_empty() {
        return Err(ParamError("labels must not be empty".into()));
    }
    let clean_lbls = clean_labels(labels);
    let series = parse_series(series_val, clean_lbls.len())?;
    let stacked = opts.mode == "stacked";

    let mut min_v = 0.0_f64;
    let mut max_v = 0.0_f64;
    if stacked {
        for i in 0..clean_lbls.len() {
            let mut pos = 0.0;
            let mut neg = 0.0;
            for (_, vals) in &series {
                let v = vals[i].unwrap_or(0.0);
                if v >= 0.0 {
                    pos += v;
                } else {
                    neg += v;
                }
            }
            max_v = max_v.max(pos);
            min_v = min_v.min(neg);
        }
    } else {
        for (_, vals) in &series {
            for &ov in vals {
                let v = ov.unwrap_or(0.0);
                max_v = max_v.max(v);
                min_v = min_v.min(v);
            }
        }
    }
    let (y_min, y_max, y_ticks) = nice_ticks(min_v, max_v, 6);

    let mut svg = SvgBuilder::new(opts.width, opts.height, opts.theme);
    svg.draw_background();
    let mut top_y = svg.draw_header(opts.title.as_deref(), opts.subtitle.as_deref(), 24.0) + 6.0;
    if opts.legend {
        let items: Vec<(&str, &str)> = series
            .iter()
            .enumerate()
            .map(|(i, (name, _))| (name.as_str(), opts.theme.palette[i % 8]))
            .collect();
        top_y = svg.draw_horizontal_legend(&items, 24.0, top_y, opts.width - 48.0) + 6.0;
    } else {
        top_y += 6.0;
    }

    let left_pad = if opts.y_label.is_some() { 76.0 } else { 62.0 };
    let right_pad = 28.0;
    let bottom_pad = if opts.x_label.is_some() { 58.0 } else { 42.0 };
    let rect = PlotRect {
        x: left_pad,
        y: top_y,
        w: (opts.width - left_pad - right_pad).max(60.0),
        h: (opts.height - top_y - bottom_pad).max(60.0),
    };

    svg.draw_plot_bg(rect);
    svg.draw_y_axis_and_grid(rect, y_min, y_max, &y_ticks, opts.grid, opts.y_label.as_deref());
    svg.draw_x_axis_line(rect, opts.x_label.as_deref());

    let span = (y_max - y_min).max(1e-12);
    let map_y = |v: f64| rect.bottom() - ((v - y_min) / span) * rect.h;
    let zero_y = map_y(0.0_f64.clamp(y_min, y_max));

    let n = clean_lbls.len();
    let slot = rect.w / n as f64;
    let centers: Vec<f64> = (0..n).map(|i| rect.x + (i as f64 + 0.5) * slot).collect();
    svg.draw_x_category_labels(rect, &clean_lbls, &centers);

    let mut body = String::new();
    if y_min < 0.0 && y_max > 0.0 {
        let _ = write!(
            body,
            r#"<line x1="{:.1}" y1="{zero_y:.1}" x2="{:.1}" y2="{zero_y:.1}" stroke="{}" stroke-width="1.3"/>"#,
            rect.x, rect.right(), opts.theme.axis
        );
    }

    if stacked {
        let bar_w = (slot * 0.58).clamp(6.0, 56.0);
        for i in 0..n {
            let mut pos_acc = 0.0;
            let mut neg_acc = 0.0;
            for (s_idx, (_, vals)) in series.iter().enumerate() {
                let v = vals[i].unwrap_or(0.0);
                if v.abs() < 1e-12 {
                    continue;
                }
                let color = opts.theme.palette[s_idx % 8];
                let (y0, y1) = if v >= 0.0 {
                    let prev = pos_acc;
                    pos_acc += v;
                    (map_y(pos_acc), map_y(prev))
                } else {
                    let prev = neg_acc;
                    neg_acc += v;
                    (map_y(prev), map_y(neg_acc))
                };
                let bh = (y1 - y0).abs().max(1.0);
                let _ = write!(
                    body,
                    r#"<rect x="{:.2}" y="{:.2}" width="{bar_w:.2}" height="{bh:.2}" rx="2" fill="{color}"/>"#,
                    centers[i] - bar_w * 0.5,
                    y0.min(y1)
                );
            }
        }
    } else {
        let k = series.len();
        let group_w = slot * 0.74;
        let gap = 2.0_f64.min(group_w * 0.08);
        let bar_w = ((group_w - gap * (k.saturating_sub(1)) as f64) / k as f64).clamp(3.0, 36.0);
        let actual_group_w = bar_w * k as f64 + gap * (k.saturating_sub(1)) as f64;

        for i in 0..n {
            let start_x = centers[i] - actual_group_w * 0.5;
            for (s_idx, (_, vals)) in series.iter().enumerate() {
                let v = vals[i].unwrap_or(0.0);
                let bx = start_x + s_idx as f64 * (bar_w + gap);
                let y_val = map_y(v);
                let by = y_val.min(zero_y);
                let bh = (y_val - zero_y).abs().max(1.0);
                let color = opts.theme.palette[s_idx % 8];
                let _ = write!(
                    body,
                    r#"<rect x="{bx:.2}" y="{by:.2}" width="{bar_w:.2}" height="{bh:.2}" rx="2.5" fill="{color}"/>"#,
                );
                if opts.show_values {
                    let ty = if v >= 0.0 { by - 4.0 } else { by + bh + 11.0 };
                    let _ = write!(
                        body,
                        r#"<text x="{:.2}" y="{ty:.2}" text-anchor="middle" font-family="{FONT_FAMILY}" font-size="9" fill="{}">{}</text>"#,
                        bx + bar_w * 0.5,
                        opts.theme.muted,
                        xml_escape(&fmt_num(v))
                    );
                }
            }
        }
    }

    svg.raw(&body);
    Ok(svg.finish())
}

// =============================================================================
// 5. Scatter Plot (with optional OLS Regression & R²)
// =============================================================================

pub fn scatter_svg(x_in: &[Option<f64>], y_in: &[Option<f64>], opts_val: &Value) -> Result<String> {
    let opts = ChartOpts::parse(opts_val, 760.0, 460.0)?;
    if x_in.is_empty() || y_in.is_empty() {
        return Err(ParamError("x and y must not be empty".into()));
    }
    if x_in.len() != y_in.len() {
        return Err(ParamError(format!(
            "x length ({}) does not match y length ({})",
            x_in.len(),
            y_in.len()
        )));
    }
    let mut pts = Vec::with_capacity(x_in.len());
    for (&ox, &oy) in x_in.iter().zip(y_in.iter()) {
        let fx = validate_finite_opt(ox, "scatter x")?;
        let fy = validate_finite_opt(oy, "scatter y")?;
        if let (Some(xv), Some(yv)) = (fx, fy) {
            pts.push((xv, yv));
        }
    }
    if pts.is_empty() {
        return Err(ParamError("scatter plot requires at least one non-null (x, y) pair".into()));
    }

    let min_x = pts.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let max_x = pts.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let min_y = pts.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let max_y = pts.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);

    let (x_min, x_max, x_ticks) = nice_ticks(min_x, max_x, 6);
    let (y_min, y_max, y_ticks) = nice_ticks(min_y, max_y, 6);

    // Optional OLS regression
    let ols = if opts.regression && pts.len() >= 2 {
        let n = pts.len() as f64;
        let mx = pts.iter().map(|p| p.0).sum::<f64>() / n;
        let my = pts.iter().map(|p| p.1).sum::<f64>() / n;
        let mut sxx = 0.0;
        let mut sxy = 0.0;
        let mut syy = 0.0;
        for &(xv, yv) in &pts {
            let dx = xv - mx;
            let dy = yv - my;
            sxx += dx * dx;
            sxy += dx * dy;
            syy += dy * dy;
        }
        if sxx > 1e-12 {
            let slope = sxy / sxx;
            let intercept = my - slope * mx;
            let r2 = if syy > 1e-12 {
                ((sxy * sxy) / (sxx * syy)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            Some((slope, intercept, r2))
        } else {
            None
        }
    } else {
        None
    };

    let subtitle_owned = match (&opts.subtitle, ols) {
        (Some(s), Some((m, b, r2))) => Some(format!(
            "{s}  |  OLS: y = {:.3}x {} {:.3}, R² = {:.4}",
            m,
            if b >= 0.0 { "+" } else { "-" },
            b.abs(),
            r2
        )),
        (None, Some((m, b, r2))) => Some(format!(
            "OLS Trend: y = {:.3}x {} {:.3}  (R² = {:.4})",
            m,
            if b >= 0.0 { "+" } else { "-" },
            b.abs(),
            r2
        )),
        (Some(s), None) => Some(s.clone()),
        (None, None) => None,
    };

    let mut svg = SvgBuilder::new(opts.width, opts.height, opts.theme);
    svg.draw_background();
    let top_y = svg.draw_header(opts.title.as_deref(), subtitle_owned.as_deref(), 24.0) + 12.0;

    let left_pad = if opts.y_label.is_some() { 76.0 } else { 62.0 };
    let right_pad = 28.0;
    let bottom_pad = if opts.x_label.is_some() { 58.0 } else { 42.0 };
    let rect = PlotRect {
        x: left_pad,
        y: top_y,
        w: (opts.width - left_pad - right_pad).max(60.0),
        h: (opts.height - top_y - bottom_pad).max(60.0),
    };

    svg.draw_plot_bg(rect);
    svg.draw_y_axis_and_grid(rect, y_min, y_max, &y_ticks, opts.grid, opts.y_label.as_deref());
    svg.draw_x_axis_line(rect, opts.x_label.as_deref());

    let x_span = (x_max - x_min).max(1e-12);
    let y_span = (y_max - y_min).max(1e-12);
    let map_x = |v: f64| rect.x + ((v - x_min) / x_span) * rect.w;
    let map_y = |v: f64| rect.bottom() - ((v - y_min) / y_span) * rect.h;

    let mut body = String::new();
    for &t in &x_ticks {
        let px = map_x(t);
        if px < rect.x - 1.0 || px > rect.right() + 1.0 {
            continue;
        }
        if opts.grid {
            let _ = write!(
                body,
                r#"<line x1="{px:.1}" y1="{:.1}" x2="{px:.1}" y2="{:.1}" stroke="{}" stroke-width="1"/>"#,
                rect.y, rect.bottom(), opts.theme.grid
            );
        }
        let _ = write!(
            body,
            r#"<line x1="{px:.1}" y1="{:.1}" x2="{px:.1}" y2="{:.1}" stroke="{}" stroke-width="1"/>"#,
            rect.bottom(),
            rect.bottom() + 4.0,
            opts.theme.axis
        );
        let _ = write!(
            body,
            r#"<text x="{px:.1}" y="{:.1}" text-anchor="middle" font-family="{FONT_FAMILY}" font-size="10.5" fill="{}">{}</text>"#,
            rect.bottom() + 17.0,
            opts.theme.muted,
            xml_escape(&fmt_num(t))
        );
    }

    let dot_color = opts.theme.palette[0];
    let radius = if pts.len() > 200 { 3.2 } else { 4.8 };
    for &(xv, yv) in &pts {
        let px = map_x(xv);
        let py = map_y(yv);
        let _ = write!(
            body,
            r#"<circle cx="{px:.2}" cy="{py:.2}" r="{radius:.1}" fill="{dot_color}" fill-opacity="0.72" stroke="{dot_color}" stroke-width="1.2"/>"#
        );
    }

    if let Some((slope, intercept, _)) = ols {
        let x1 = min_x;
        let x2 = max_x;
        let y1 = (slope * x1 + intercept).clamp(y_min, y_max);
        let y2 = (slope * x2 + intercept).clamp(y_min, y_max);
        let line_color = opts.theme.palette[2];
        let _ = write!(
            body,
            r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{line_color}" stroke-width="2.4" stroke-dasharray="6,4"/>"#,
            map_x(x1),
            map_y(y1),
            map_x(x2),
            map_y(y2)
        );
    }

    svg.raw(&body);
    Ok(svg.finish())
}

// =============================================================================
// 6. Histogram (with Mean & Median reference lines)
// =============================================================================

pub fn hist_svg(values: &[Option<f64>], bins: i32, opts_val: &Value) -> Result<String> {
    let opts = ChartOpts::parse(opts_val, 760.0, 440.0)?;
    if !(1..=200).contains(&bins) {
        return Err(ParamError(format!(
            "bins ({bins}) must be between 1 and 200"
        )));
    }
    let mut vals = Vec::with_capacity(values.len());
    for &v in values {
        if let Some(x) = validate_finite_opt(v, "histogram values")? {
            vals.push(x);
        }
    }
    if vals.is_empty() {
        return Err(ParamError("histogram values must contain at least one non-null number".into()));
    }
    vals.sort_by(|a, b| a.total_cmp(b));

    let min_v = vals[0];
    let max_v = vals[vals.len() - 1];
    let (lo, hi) = if (max_v - min_v).abs() < 1e-12 {
        (min_v - 0.5, max_v + 0.5)
    } else {
        (min_v, max_v)
    };
    let n_bins = bins as usize;
    let bin_w = (hi - lo) / n_bins as f64;
    let mut counts = vec![0usize; n_bins];
    for &v in &vals {
        let mut idx = ((v - lo) / bin_w).floor() as usize;
        if idx >= n_bins {
            idx = n_bins - 1;
        }
        counts[idx] += 1;
    }

    let mean = vals.iter().sum::<f64>() / vals.len() as f64;
    let median = if vals.len() % 2 == 1 {
        vals[vals.len() / 2]
    } else {
        0.5 * (vals[vals.len() / 2 - 1] + vals[vals.len() / 2])
    };

    let max_count = counts.iter().copied().max().unwrap_or(1) as f64;
    let (y_min, y_max, y_ticks) = nice_ticks(0.0, max_count, 6);
    let (_, _, x_ticks) = nice_ticks(lo, hi, 6);

    let mut svg = SvgBuilder::new(opts.width, opts.height, opts.theme);
    svg.draw_background();
    let top_y = svg.draw_header(opts.title.as_deref(), opts.subtitle.as_deref(), 24.0) + 12.0;

    let left_pad = if opts.y_label.is_some() { 76.0 } else { 62.0 };
    let right_pad = 28.0;
    let bottom_pad = if opts.x_label.is_some() { 58.0 } else { 42.0 };
    let rect = PlotRect {
        x: left_pad,
        y: top_y,
        w: (opts.width - left_pad - right_pad).max(60.0),
        h: (opts.height - top_y - bottom_pad).max(60.0),
    };

    svg.draw_plot_bg(rect);
    svg.draw_y_axis_and_grid(rect, y_min, y_max, &y_ticks, opts.grid, opts.y_label.as_deref());
    svg.draw_x_axis_line(rect, opts.x_label.as_deref());

    let x_span = (hi - lo).max(1e-12);
    let y_span = (y_max - y_min).max(1e-12);
    let map_x = |v: f64| rect.x + ((v - lo) / x_span) * rect.w;
    let map_y = |v: f64| rect.bottom() - ((v - y_min) / y_span) * rect.h;

    let mut body = String::new();
    for &t in &x_ticks {
        if t < lo - x_span * 0.02 || t > hi + x_span * 0.02 {
            continue;
        }
        let px = map_x(t).clamp(rect.x, rect.right());
        let _ = write!(
            body,
            r#"<line x1="{px:.1}" y1="{:.1}" x2="{px:.1}" y2="{:.1}" stroke="{}" stroke-width="1"/>"#,
            rect.bottom(),
            rect.bottom() + 4.0,
            opts.theme.axis
        );
        let _ = write!(
            body,
            r#"<text x="{px:.1}" y="{:.1}" text-anchor="middle" font-family="{FONT_FAMILY}" font-size="10.5" fill="{}">{}</text>"#,
            rect.bottom() + 17.0,
            opts.theme.muted,
            xml_escape(&fmt_num(t))
        );
    }

    let bar_color = opts.theme.palette[0];
    let px_bin_w = rect.w / n_bins as f64;
    for (i, &c) in counts.iter().enumerate() {
        if c == 0 {
            continue;
        }
        let bx = rect.x + i as f64 * px_bin_w;
        let by = map_y(c as f64);
        let bh = (rect.bottom() - by).max(1.0);
        let _ = write!(
            body,
            r#"<rect x="{:.2}" y="{by:.2}" width="{:.2}" height="{bh:.2}" rx="1.5" fill="{bar_color}" fill-opacity="0.82" stroke="{}" stroke-width="1"/>"#,
            bx + 0.5,
            (px_bin_w - 1.0).max(1.0),
            opts.theme.plot_bg
        );
    }

    if opts.show_mean {
        let mx = map_x(mean);
        let mc = opts.theme.palette[2];
        let _ = write!(
            body,
            r#"<line x1="{mx:.2}" y1="{:.1}" x2="{mx:.2}" y2="{:.1}" stroke="{mc}" stroke-width="2" stroke-dasharray="5,3"/>"#,
            rect.y, rect.bottom()
        );
        let _ = write!(
            body,
            r#"<text x="{:.1}" y="{:.1}" font-family="{FONT_FAMILY}" font-size="10" font-weight="bold" fill="{mc}">Mean: {}</text>"#,
            (mx + 5.0).min(rect.right() - 80.0),
            rect.y + 14.0,
            xml_escape(&fmt_num(mean))
        );
    }
    if opts.show_median {
        let mdx = map_x(median);
        let mdc = opts.theme.palette[1];
        let _ = write!(
            body,
            r#"<line x1="{mdx:.2}" y1="{:.1}" x2="{mdx:.2}" y2="{:.1}" stroke="{mdc}" stroke-width="2" stroke-dasharray="2,3"/>"#,
            rect.y, rect.bottom()
        );
        let _ = write!(
            body,
            r#"<text x="{:.1}" y="{:.1}" font-family="{FONT_FAMILY}" font-size="10" font-weight="bold" fill="{mdc}">Median: {}</text>"#,
            (mdx + 5.0).min(rect.right() - 90.0),
            rect.y + 28.0,
            xml_escape(&fmt_num(median))
        );
    }

    svg.raw(&body);
    Ok(svg.finish())
}

// =============================================================================
// 7. Boxplot (Q1 / Median / Q3, 1.5*IQR whiskers, Outliers)
// =============================================================================

fn quantile(sorted: &[f64], p: f64) -> f64 {
    if sorted.len() == 1 {
        return sorted[0];
    }
    let pos = p * (sorted.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - lo as f64;
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

pub fn boxplot_svg(groups: &[Option<String>], data_val: &Value, opts_val: &Value) -> Result<String> {
    let opts = ChartOpts::parse(opts_val, 760.0, 450.0)?;
    if groups.is_empty() {
        return Err(ParamError("groups must not be empty".into()));
    }
    let clean_grps = clean_labels(groups);
    let arr = data_val
        .as_array()
        .ok_or_else(|| ParamError("data must be a JSON array of numeric arrays".into()))?;
    if arr.len() != clean_grps.len() {
        return Err(ParamError(format!(
            "data length ({}) does not match groups length ({})",
            arr.len(),
            clean_grps.len()
        )));
    }

    struct BoxStats {
        q1: f64,
        med: f64,
        q3: f64,
        whisker_lo: f64,
        whisker_hi: f64,
        outliers: Vec<f64>,
    }

    let mut stats = Vec::with_capacity(arr.len());
    let mut global_min = f64::INFINITY;
    let mut global_max = f64::NEG_INFINITY;

    for (idx, g) in arr.iter().enumerate() {
        let g_arr = g
            .as_array()
            .ok_or_else(|| ParamError(format!("data[{idx}] must be a JSON array of numbers")))?;
        let mut vals = Vec::with_capacity(g_arr.len());
        for (j, v) in g_arr.iter().enumerate() {
            if v.is_null() {
                continue;
            }
            let x = v.as_f64().filter(|n| n.is_finite()).ok_or_else(|| {
                ParamError(format!("data[{idx}][{j}] must be a finite number"))
            })?;
            vals.push(x);
        }
        if vals.is_empty() {
            return Err(ParamError(format!("data[{idx}] must contain at least one number")));
        }
        vals.sort_by(|a, b| a.total_cmp(b));
        global_min = global_min.min(vals[0]);
        global_max = global_max.max(vals[vals.len() - 1]);

        let q1 = quantile(&vals, 0.25);
        let med = quantile(&vals, 0.50);
        let q3 = quantile(&vals, 0.75);
        let iqr = q3 - q1;
        let lo_fence = q1 - 1.5 * iqr;
        let hi_fence = q3 + 1.5 * iqr;
        let whisker_lo = vals.iter().copied().find(|&v| v >= lo_fence).unwrap_or(q1);
        let whisker_hi = vals.iter().rev().copied().find(|&v| v <= hi_fence).unwrap_or(q3);
        let outliers: Vec<f64> = vals
            .into_iter()
            .filter(|&v| v < whisker_lo || v > whisker_hi)
            .collect();
        stats.push(BoxStats {
            q1,
            med,
            q3,
            whisker_lo,
            whisker_hi,
            outliers,
        });
    }

    let (y_min, y_max, y_ticks) = nice_ticks(global_min, global_max, 6);

    let mut svg = SvgBuilder::new(opts.width, opts.height, opts.theme);
    svg.draw_background();
    let top_y = svg.draw_header(opts.title.as_deref(), opts.subtitle.as_deref(), 24.0) + 12.0;

    let left_pad = if opts.y_label.is_some() { 76.0 } else { 62.0 };
    let right_pad = 28.0;
    let bottom_pad = if opts.x_label.is_some() { 58.0 } else { 42.0 };
    let rect = PlotRect {
        x: left_pad,
        y: top_y,
        w: (opts.width - left_pad - right_pad).max(60.0),
        h: (opts.height - top_y - bottom_pad).max(60.0),
    };

    svg.draw_plot_bg(rect);
    svg.draw_y_axis_and_grid(rect, y_min, y_max, &y_ticks, opts.grid, opts.y_label.as_deref());
    svg.draw_x_axis_line(rect, opts.x_label.as_deref());

    let span = (y_max - y_min).max(1e-12);
    let map_y = |v: f64| rect.bottom() - ((v - y_min) / span) * rect.h;

    let slot = rect.w / stats.len() as f64;
    let box_w = (slot * 0.46).clamp(16.0, 62.0);
    let cap_w = box_w * 0.5;
    let centers: Vec<f64> = (0..stats.len())
        .map(|i| rect.x + (i as f64 + 0.5) * slot)
        .collect();
    svg.draw_x_category_labels(rect, &clean_grps, &centers);

    let mut body = String::new();
    for (i, st) in stats.iter().enumerate() {
        let cx = centers[i];
        let color = opts.theme.palette[i % 8];
        let y_q1 = map_y(st.q1);
        let y_q3 = map_y(st.q3);
        let y_med = map_y(st.med);
        let y_wlo = map_y(st.whisker_lo);
        let y_whi = map_y(st.whisker_hi);

        // Whisker vertical stems
        let _ = write!(
            body,
            r#"<line x1="{cx:.2}" y1="{y_whi:.2}" x2="{cx:.2}" y2="{y_q3:.2}" stroke="{color}" stroke-width="1.8"/>"#
        );
        let _ = write!(
            body,
            r#"<line x1="{cx:.2}" y1="{y_q1:.2}" x2="{cx:.2}" y2="{y_wlo:.2}" stroke="{color}" stroke-width="1.8"/>"#
        );
        // Whisker caps
        let _ = write!(
            body,
            r#"<line x1="{:.2}" y1="{y_whi:.2}" x2="{:.2}" y2="{y_whi:.2}" stroke="{color}" stroke-width="1.8"/>"#,
            cx - cap_w * 0.5,
            cx + cap_w * 0.5
        );
        let _ = write!(
            body,
            r#"<line x1="{:.2}" y1="{y_wlo:.2}" x2="{:.2}" y2="{y_wlo:.2}" stroke="{color}" stroke-width="1.8"/>"#,
            cx - cap_w * 0.5,
            cx + cap_w * 0.5
        );
        // IQR box
        let bh = (y_q1 - y_q3).abs().max(2.0);
        let _ = write!(
            body,
            r#"<rect x="{:.2}" y="{:.2}" width="{box_w:.2}" height="{bh:.2}" rx="3" fill="{color}" fill-opacity="0.30" stroke="{color}" stroke-width="2"/>"#,
            cx - box_w * 0.5,
            y_q3.min(y_q1)
        );
        // Median bar
        let _ = write!(
            body,
            r#"<line x1="{:.2}" y1="{y_med:.2}" x2="{:.2}" y2="{y_med:.2}" stroke="{}" stroke-width="2.6"/>"#,
            cx - box_w * 0.5,
            cx + box_w * 0.5,
            opts.theme.fg
        );
        // Outliers
        for &ov in &st.outliers {
            let oy = map_y(ov);
            let _ = write!(
                body,
                r#"<circle cx="{cx:.2}" cy="{oy:.2}" r="3.5" fill="{}" stroke="{color}" stroke-width="1.8"/>"#,
                opts.theme.plot_bg
            );
        }
    }

    svg.raw(&body);
    Ok(svg.finish())
}

// =============================================================================
// 8. Heatmap (Continuous Theme Gradient + Color Bar + Contrast-Aware Labels)
// =============================================================================

pub fn heatmap_svg(
    row_labels: &[Option<String>],
    col_labels: &[Option<String>],
    matrix_val: &Value,
    opts_val: &Value,
) -> Result<String> {
    let opts = ChartOpts::parse(opts_val, 780.0, 480.0)?;
    if row_labels.is_empty() || col_labels.is_empty() {
        return Err(ParamError("row_labels and col_labels must not be empty".into()));
    }
    let rows_lbl = clean_labels(row_labels);
    let cols_lbl = clean_labels(col_labels);
    let mat_arr = matrix_val
        .as_array()
        .ok_or_else(|| ParamError("matrix must be a 2D JSON array of numbers".into()))?;
    if mat_arr.len() != rows_lbl.len() {
        return Err(ParamError(format!(
            "matrix row count ({}) does not match row_labels length ({})",
            mat_arr.len(),
            rows_lbl.len()
        )));
    }

    let mut grid = Vec::with_capacity(mat_arr.len());
    let mut min_v = f64::INFINITY;
    let mut max_v = f64::NEG_INFINITY;
    for (r, row_v) in mat_arr.iter().enumerate() {
        let r_arr = row_v
            .as_array()
            .ok_or_else(|| ParamError(format!("matrix[{r}] must be a JSON array")))?;
        if r_arr.len() != cols_lbl.len() {
            return Err(ParamError(format!(
                "matrix[{r}] column count ({}) does not match col_labels length ({})",
                r_arr.len(),
                cols_lbl.len()
            )));
        }
        let mut row = Vec::with_capacity(r_arr.len());
        for (c, v) in r_arr.iter().enumerate() {
            if v.is_null() {
                row.push(None);
            } else {
                let x = v.as_f64().filter(|n| n.is_finite()).ok_or_else(|| {
                    ParamError(format!("matrix[{r}][{c}] must be a finite number or null"))
                })?;
                min_v = min_v.min(x);
                max_v = max_v.max(x);
                row.push(Some(x));
            }
        }
        grid.push(row);
    }
    if !min_v.is_finite() {
        return Err(ParamError("matrix must contain at least one non-null number".into()));
    }
    let span = (max_v - min_v).max(1e-12);

    let mut svg = SvgBuilder::new(opts.width, opts.height, opts.theme);
    svg.draw_background();
    let top_y = svg.draw_header(opts.title.as_deref(), opts.subtitle.as_deref(), 24.0) + 12.0;

    let max_row_len = rows_lbl.iter().map(|s| s.chars().count()).max().unwrap_or(4).min(16);
    let left_pad = (max_row_len as f64 * 6.8 + 26.0).clamp(72.0, 150.0);
    let right_pad = if opts.color_bar { 86.0 } else { 28.0 };
    let bottom_pad = if opts.x_label.is_some() { 58.0 } else { 44.0 };
    let rect = PlotRect {
        x: left_pad,
        y: top_y,
        w: (opts.width - left_pad - right_pad).max(60.0),
        h: (opts.height - top_y - bottom_pad).max(60.0),
    };

    let nrows = rows_lbl.len();
    let ncols = cols_lbl.len();
    let cell_w = rect.w / ncols as f64;
    let cell_h = rect.h / nrows as f64;
    let show_cell_text = cell_w >= 34.0 && cell_h >= 20.0;

    let mut body = String::new();
    for (r, row) in grid.iter().enumerate() {
        let cy = rect.y + (r as f64 + 0.5) * cell_h;
        let _ = write!(
            body,
            r#"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="{FONT_FAMILY}" font-size="10.5" fill="{}">{}</text>"#,
            rect.x - 8.0,
            cy + 3.6,
            opts.theme.fg,
            xml_escape(&truncate_label(&rows_lbl[r], 16))
        );
        for (c, &ov) in row.iter().enumerate() {
            let x = rect.x + c as f64 * cell_w;
            let y = rect.y + r as f64 * cell_h;
            match ov {
                Some(v) => {
                    let t = if (max_v - min_v).abs() < 1e-12 {
                        0.5
                    } else {
                        (v - min_v) / span
                    };
                    let fill = interpolate_gradient(&opts.theme.gradient, t);
                    let _ = write!(
                        body,
                        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="3" fill="{fill}" stroke="{}" stroke-width="1.5"/>"#,
                        x + 0.8,
                        y + 0.8,
                        (cell_w - 1.6).max(1.0),
                        (cell_h - 1.6).max(1.0),
                        opts.theme.background
                    );
                    if show_cell_text {
                        let txt_color = contrast_text_color(&fill);
                        let _ = write!(
                            body,
                            r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="{FONT_FAMILY}" font-size="10" font-weight="bold" fill="{txt_color}">{}</text>"#,
                            x + cell_w * 0.5,
                            y + cell_h * 0.5 + 3.6,
                            xml_escape(&fmt_num(v))
                        );
                    }
                }
                None => {
                    let _ = write!(
                        body,
                        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="3" fill="{}" stroke="{}" stroke-width="1.5"/>"#,
                        x + 0.8,
                        y + 0.8,
                        (cell_w - 1.6).max(1.0),
                        (cell_h - 1.6).max(1.0),
                        opts.theme.plot_bg,
                        opts.theme.background
                    );
                }
            }
        }
    }

    // Column labels
    for (c, lbl) in cols_lbl.iter().enumerate() {
        let cx = rect.x + (c as f64 + 0.5) * cell_w;
        let _ = write!(
            body,
            r#"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="{FONT_FAMILY}" font-size="10.5" fill="{}">{}</text>"#,
            rect.bottom() + 18.0,
            opts.theme.fg,
            xml_escape(&truncate_label(lbl, 12))
        );
    }

    // Continuous color bar
    if opts.color_bar {
        let bar_x = rect.right() + 18.0;
        let bar_w = 16.0;
        let steps = 28;
        let seg_h = rect.h / steps as f64;
        for i in 0..steps {
            let t = 1.0 - (i as f64 / (steps - 1) as f64);
            let fill = interpolate_gradient(&opts.theme.gradient, t);
            let sy = rect.y + i as f64 * seg_h;
            let _ = write!(
                body,
                r#"<rect x="{bar_x:.1}" y="{sy:.2}" width="{bar_w:.1}" height="{:.2}" fill="{fill}"/>"#,
                seg_h + 0.6
            );
        }
        let _ = write!(
            body,
            r#"<rect x="{bar_x:.1}" y="{:.1}" width="{bar_w:.1}" height="{:.1}" fill="none" stroke="{}" stroke-width="1"/>"#,
            rect.y, rect.h, opts.theme.axis
        );
        let mid_v = 0.5 * (min_v + max_v);
        for (val, py) in [
            (max_v, rect.y + 8.0),
            (mid_v, rect.y + rect.h * 0.5 + 3.5),
            (min_v, rect.bottom() - 2.0),
        ] {
            let _ = write!(
                body,
                r#"<text x="{:.1}" y="{py:.1}" font-family="{FONT_FAMILY}" font-size="10" fill="{}">{}</text>"#,
                bar_x + bar_w + 6.0,
                opts.theme.muted,
                xml_escape(&fmt_num(val))
            );
        }
    }

    svg.raw(&body);
    Ok(svg.finish())
}

// =============================================================================
// 9. Funnel Chart (Centered Trapezoids + Conversion Percentages)
// =============================================================================

pub fn funnel_svg(stages: &[Option<String>], values: &[Option<f64>], opts_val: &Value) -> Result<String> {
    let opts = ChartOpts::parse(opts_val, 760.0, 440.0)?;
    if stages.is_empty() || values.is_empty() {
        return Err(ParamError("stages and values must not be empty".into()));
    }
    if stages.len() != values.len() {
        return Err(ParamError(format!(
            "stages length ({}) does not match values length ({})",
            stages.len(),
            values.len()
        )));
    }
    let clean_st = clean_labels(stages);
    let mut vals = Vec::with_capacity(values.len());
    for &v in values {
        let x = validate_finite_opt(v, "funnel values")?.unwrap_or(0.0);
        if x < 0.0 {
            return Err(ParamError("funnel values must be non-negative".into()));
        }
        vals.push(x);
    }
    let max_v = vals.iter().copied().fold(0.0_f64, f64::max);
    if max_v <= 0.0 {
        return Err(ParamError("funnel values must contain at least one positive number".into()));
    }

    let mut svg = SvgBuilder::new(opts.width, opts.height, opts.theme);
    svg.draw_background();
    let top_y = svg.draw_header(opts.title.as_deref(), opts.subtitle.as_deref(), 24.0) + 16.0;

    let left_label_w = 155.0;
    let right_stat_w = 165.0;
    let funnel_x = 24.0 + left_label_w;
    let funnel_w = (opts.width - funnel_x - right_stat_w - 24.0).max(160.0);
    let funnel_cx = funnel_x + funnel_w * 0.5;
    let funnel_h = (opts.height - top_y - 26.0).max(100.0);

    let n = vals.len();
    let gap = 5.0;
    let row_h = (funnel_h - gap * (n.saturating_sub(1)) as f64) / n as f64;
    let base_v = vals[0].max(1e-12);

    let mut body = String::new();
    for i in 0..n {
        let y0 = top_y + i as f64 * (row_h + gap);
        let y1 = y0 + row_h;
        let top_frac = (vals[i] / max_v).clamp(0.08, 1.0);
        let bot_frac = if i + 1 < n {
            (vals[i + 1] / max_v).clamp(0.08, 1.0)
        } else {
            (top_frac * 0.88).max(0.08)
        };
        let tw = funnel_w * top_frac;
        let bw = funnel_w * bot_frac;
        let color = opts.theme.palette[i % 8];

        let _ = write!(
            body,
            r#"<polygon points="{:.2},{:.2} {:.2},{:.2} {:.2},{:.2} {:.2},{:.2}" fill="{color}" fill-opacity="0.92"/>"#,
            funnel_cx - tw * 0.5,
            y0,
            funnel_cx + tw * 0.5,
            y0,
            funnel_cx + bw * 0.5,
            y1,
            funnel_cx - bw * 0.5,
            y1
        );

        let cy = y0 + row_h * 0.5;
        // Left stage label
        let _ = write!(
            body,
            r#"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="{FONT_FAMILY}" font-size="11.5" font-weight="bold" fill="{}">{}</text>"#,
            funnel_x - 14.0,
            cy + 4.0,
            opts.theme.fg,
            xml_escape(&truncate_label(&clean_st[i], 20))
        );

        // Center count inside trapezoid
        let txt_col = contrast_text_color(color);
        let _ = write!(
            body,
            r#"<text x="{funnel_cx:.1}" y="{:.1}" text-anchor="middle" font-family="{FONT_FAMILY}" font-size="12" font-weight="bold" fill="{txt_col}">{}</text>"#,
            cy + 4.2,
            xml_escape(&fmt_num(vals[i]))
        );

        // Right conversion stats
        let overall_pct = (vals[i] / base_v) * 100.0;
        let stat_text = if i == 0 {
            format!("100.0% overall")
        } else {
            let prev = vals[i - 1];
            let step_pct = if prev > 0.0 {
                (vals[i] / prev) * 100.0
            } else {
                0.0
            };
            format!("{step_pct:.1}% step  ({overall_pct:.1}% total)")
        };
        let _ = write!(
            body,
            r#"<text x="{:.1}" y="{:.1}" font-family="{FONT_FAMILY}" font-size="10.5" fill="{}">{}</text>"#,
            funnel_x + funnel_w + 14.0,
            cy + 4.0,
            opts.theme.muted,
            xml_escape(&stat_text)
        );
    }

    svg.raw(&body);
    Ok(svg.finish())
}

// =============================================================================
// 10. Pie / Donut Chart
// =============================================================================

pub fn pie_svg(labels: &[Option<String>], values: &[Option<f64>], opts_val: &Value) -> Result<String> {
    let opts = ChartOpts::parse(opts_val, 740.0, 430.0)?;
    if labels.is_empty() || values.is_empty() {
        return Err(ParamError("labels and values must not be empty".into()));
    }
    if labels.len() != values.len() {
        return Err(ParamError(format!(
            "labels length ({}) does not match values length ({})",
            labels.len(),
            values.len()
        )));
    }
    let clean_lbls = clean_labels(labels);
    let mut slices = Vec::new();
    let mut total = 0.0;
    for (lbl, &v) in clean_lbls.into_iter().zip(values.iter()) {
        let x = validate_finite_opt(v, "pie values")?.unwrap_or(0.0);
        if x < 0.0 {
            return Err(ParamError("pie values must be non-negative".into()));
        }
        if x > 0.0 {
            total += x;
            slices.push((lbl, x));
        }
    }
    if total <= 0.0 {
        return Err(ParamError("pie values must sum to a positive number".into()));
    }

    let mut svg = SvgBuilder::new(opts.width, opts.height, opts.theme);
    svg.draw_background();
    let top_y = svg.draw_header(opts.title.as_deref(), opts.subtitle.as_deref(), 24.0) + 12.0;

    let legend_w = if opts.legend { 230.0 } else { 0.0 };
    let avail_w = (opts.width - legend_w - 48.0).max(140.0);
    let avail_h = (opts.height - top_y - 24.0).max(140.0);
    let radius = (avail_w.min(avail_h) * 0.44).max(40.0);
    let cx = 24.0 + avail_w * 0.5;
    let cy = top_y + avail_h * 0.5;
    let inner_r = if opts.donut { radius * 0.56 } else { 0.0 };

    let mut body = String::new();
    if slices.len() == 1 {
        let color = opts.theme.palette[0];
        let _ = write!(
            body,
            r#"<circle cx="{cx:.2}" cy="{cy:.2}" r="{radius:.2}" fill="{color}"/>"#
        );
        if opts.donut {
            let _ = write!(
                body,
                r#"<circle cx="{cx:.2}" cy="{cy:.2}" r="{inner_r:.2}" fill="{}"/>"#,
                opts.theme.background
            );
        }
    } else {
        let mut angle = -std::f64::consts::FRAC_PI_2;
        for (i, &(_, val)) in slices.iter().enumerate() {
            let sweep = (val / total) * std::f64::consts::TAU;
            let end_angle = angle + sweep;
            let large_arc = if sweep > std::f64::consts::PI { 1 } else { 0 };
            let x1 = cx + radius * angle.cos();
            let y1 = cy + radius * angle.sin();
            let x2 = cx + radius * end_angle.cos();
            let y2 = cy + radius * end_angle.sin();
            let color = opts.theme.palette[i % 8];

            if opts.donut {
                let ix1 = cx + inner_r * end_angle.cos();
                let iy1 = cy + inner_r * end_angle.sin();
                let ix2 = cx + inner_r * angle.cos();
                let iy2 = cy + inner_r * angle.sin();
                let _ = write!(
                    body,
                    r#"<path d="M {x1:.2} {y1:.2} A {radius:.2} {radius:.2} 0 {large_arc} 1 {x2:.2} {y2:.2} L {ix1:.2} {iy1:.2} A {inner_r:.2} {inner_r:.2} 0 {large_arc} 0 {ix2:.2} {iy2:.2} Z" fill="{color}" stroke="{bg}" stroke-width="2"/>"#,
                    bg = opts.theme.background
                );
            } else {
                let _ = write!(
                    body,
                    r#"<path d="M {cx:.2} {cy:.2} L {x1:.2} {y1:.2} A {radius:.2} {radius:.2} 0 {large_arc} 1 {x2:.2} {y2:.2} Z" fill="{color}" stroke="{bg}" stroke-width="2"/>"#,
                    bg = opts.theme.background
                );
            }
            angle = end_angle;
        }
    }

    if opts.donut {
        let _ = write!(
            body,
            r#"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="{FONT_FAMILY}" font-size="11" fill="{}">Total</text>"#,
            cy - 6.0,
            opts.theme.muted
        );
        let _ = write!(
            body,
            r#"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="{FONT_FAMILY}" font-size="16" font-weight="bold" fill="{}">{}</text>"#,
            cy + 14.0,
            opts.theme.fg,
            xml_escape(&fmt_num(total))
        );
    }

    if opts.legend {
        let lx = opts.width - legend_w - 10.0;
        let mut ly = top_y + 20.0;
        for (i, (lbl, val)) in slices.iter().enumerate() {
            if ly > opts.height - 18.0 {
                break;
            }
            let pct = (val / total) * 100.0;
            let color = opts.theme.palette[i % 8];
            let _ = write!(
                body,
                r#"<rect x="{lx:.1}" y="{:.1}" width="12" height="12" rx="3" fill="{color}"/>"#,
                ly - 10.0
            );
            let _ = write!(
                body,
                r#"<text x="{:.1}" y="{ly:.1}" font-family="{FONT_FAMILY}" font-size="11" fill="{}">{}</text>"#,
                lx + 18.0,
                opts.theme.fg,
                xml_escape(&truncate_label(lbl, 16))
            );
            let _ = write!(
                body,
                r#"<text x="{:.1}" y="{ly:.1}" text-anchor="end" font-family="{FONT_FAMILY}" font-size="10.5" fill="{}">{pct:.1}%</text>"#,
                opts.width - 20.0,
                opts.theme.muted
            );
            ly += 24.0;
        }
    }

    svg.raw(&body);
    Ok(svg.finish())
}

// =============================================================================
// 11. Sparkline (Compact Inline SVG: line / area / bar)
// =============================================================================

pub fn sparkline_svg(values: &[Option<f64>], opts_val: &Value) -> Result<String> {
    let opts = ChartOpts::parse(opts_val, 120.0, 32.0)?;
    let mut vals = Vec::with_capacity(values.len());
    for &v in values {
        if let Some(x) = validate_finite_opt(v, "sparkline values")? {
            vals.push(x);
        }
    }
    if vals.is_empty() {
        return Err(ParamError("sparkline values must contain at least one non-null number".into()));
    }

    let mut svg = SvgBuilder::new(opts.width, opts.height, opts.theme);
    let pad = 4.0;
    let w = (opts.width - 2.0 * pad).max(4.0);
    let h = (opts.height - 2.0 * pad).max(4.0);

    let min_v = vals.iter().copied().fold(f64::INFINITY, f64::min);
    let max_v = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = (max_v - min_v).max(1e-12);
    let color = opts.theme.palette[0];
    let hi_color = opts.theme.palette[2];

    let mut body = String::new();
    if opts.variant == "bar" {
        let base_min = min_v.min(0.0);
        let base_max = max_v.max(0.0);
        let bspan = (base_max - base_min).max(1e-12);
        let zero_y = pad + h - ((0.0 - base_min) / bspan) * h;
        let slot = w / vals.len() as f64;
        let bw = (slot * 0.72).max(1.0);
        for (i, &v) in vals.iter().enumerate() {
            let bx = pad + i as f64 * slot + (slot - bw) * 0.5;
            let py = pad + h - ((v - base_min) / bspan) * h;
            let by = py.min(zero_y);
            let bh = (py - zero_y).abs().max(1.0);
            let fill = if v < 0.0 { hi_color } else { color };
            let _ = write!(
                body,
                r#"<rect x="{bx:.2}" y="{by:.2}" width="{bw:.2}" height="{bh:.2}" rx="1" fill="{fill}"/>"#
            );
        }
    } else {
        let n = vals.len();
        let pts: Vec<(f64, f64)> = vals
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let px = if n == 1 {
                    pad + w * 0.5
                } else {
                    pad + (i as f64 / (n - 1) as f64) * w
                };
                let py = if (max_v - min_v).abs() < 1e-12 {
                    pad + h * 0.5
                } else {
                    pad + h - ((v - min_v) / span) * h
                };
                (px, py)
            })
            .collect();

        if pts.len() >= 2 {
            let d = build_line_path(&pts, opts.smooth);
            if opts.variant == "area" || opts.area {
                let _ = write!(
                    body,
                    r#"<path d="{d} L {:.2} {:.2} L {:.2} {:.2} Z" fill="{color}" fill-opacity="0.22"/>"#,
                    pts[pts.len() - 1].0,
                    pad + h,
                    pts[0].0,
                    pad + h
                );
            }
            let _ = write!(
                body,
                r#"<path d="{d}" fill="none" stroke="{color}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#
            );
        }
        // Highlight last point
        let last = pts[pts.len() - 1];
        let _ = write!(
            body,
            r#"<circle cx="{:.2}" cy="{:.2}" r="2.6" fill="{hi_color}"/>"#,
            last.0, last.1
        );
    }

    svg.raw(&body);
    Ok(svg.finish())
}

// =============================================================================
// 12. Timeline / Gantt Chart
// =============================================================================

pub fn timeline_svg(items_val: &Value, opts_val: &Value) -> Result<String> {
    let opts = ChartOpts::parse(opts_val, 800.0, 440.0)?;
    let arr = items_val
        .as_array()
        .ok_or_else(|| ParamError("items must be a JSON array of {label, start, end, group?}".into()))?;
    if arr.is_empty() {
        return Err(ParamError("timeline items must not be empty".into()));
    }

    struct Item {
        label: String,
        start: f64,
        end: f64,
        group: Option<String>,
    }

    let mut items = Vec::with_capacity(arr.len());
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut group_order: Vec<String> = Vec::new();
    let mut group_map: HashMap<String, usize> = HashMap::new();

    for (idx, it) in arr.iter().enumerate() {
        let obj = it
            .as_object()
            .ok_or_else(|| ParamError(format!("items[{idx}] must be a JSON object")))?;
        let label = obj
            .get("label")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("Task {}", idx + 1));
        let start = obj
            .get("start")
            .and_then(|v| v.as_f64())
            .filter(|n| n.is_finite())
            .ok_or_else(|| ParamError(format!("items[{idx}].start must be a finite number")))?;
        let end = obj
            .get("end")
            .and_then(|v| v.as_f64())
            .filter(|n| n.is_finite())
            .ok_or_else(|| ParamError(format!("items[{idx}].end must be a finite number")))?;
        if end < start {
            return Err(ParamError(format!(
                "items[{idx}].end ({end}) must be >= start ({start})"
            )));
        }
        let group = obj
            .get("group")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        if let Some(ref g) = group {
            if !group_map.contains_key(g) {
                let id = group_order.len();
                group_order.push(g.clone());
                group_map.insert(g.clone(), id);
            }
        }
        min_x = min_x.min(start);
        max_x = max_x.max(end);
        items.push(Item {
            label,
            start,
            end,
            group,
        });
    }

    let (x_min, x_max, x_ticks) = nice_ticks(min_x, max_x, 6);

    let mut svg = SvgBuilder::new(opts.width, opts.height, opts.theme);
    svg.draw_background();
    let mut top_y = svg.draw_header(opts.title.as_deref(), opts.subtitle.as_deref(), 24.0) + 6.0;

    if opts.legend && !group_order.is_empty() {
        let leg: Vec<(&str, &str)> = group_order
            .iter()
            .enumerate()
            .map(|(i, g)| (g.as_str(), opts.theme.palette[i % 8]))
            .collect();
        top_y = svg.draw_horizontal_legend(&leg, 24.0, top_y, opts.width - 48.0) + 6.0;
    } else {
        top_y += 6.0;
    }

    let max_lbl = items.iter().map(|it| it.label.chars().count()).max().unwrap_or(6).min(20);
    let left_pad = (max_lbl as f64 * 6.8 + 28.0).clamp(90.0, 185.0);
    let right_pad = 28.0;
    let bottom_pad = if opts.x_label.is_some() { 56.0 } else { 40.0 };
    let rect = PlotRect {
        x: left_pad,
        y: top_y,
        w: (opts.width - left_pad - right_pad).max(60.0),
        h: (opts.height - top_y - bottom_pad).max(60.0),
    };

    svg.draw_plot_bg(rect);
    svg.draw_x_axis_line(rect, opts.x_label.as_deref());

    let span = (x_max - x_min).max(1e-12);
    let map_x = |v: f64| rect.x + ((v - x_min) / span) * rect.w;

    let mut body = String::new();
    for &t in &x_ticks {
        let px = map_x(t);
        if px < rect.x - 1.0 || px > rect.right() + 1.0 {
            continue;
        }
        if opts.grid {
            let _ = write!(
                body,
                r#"<line x1="{px:.1}" y1="{:.1}" x2="{px:.1}" y2="{:.1}" stroke="{}" stroke-width="1"/>"#,
                rect.y, rect.bottom(), opts.theme.grid
            );
        }
        let _ = write!(
            body,
            r#"<text x="{px:.1}" y="{:.1}" text-anchor="middle" font-family="{FONT_FAMILY}" font-size="10.5" fill="{}">{}</text>"#,
            rect.bottom() + 17.0,
            opts.theme.muted,
            xml_escape(&fmt_num(t))
        );
    }

    let slot = rect.h / items.len() as f64;
    let bar_h = (slot * 0.56).clamp(8.0, 32.0);
    for (i, it) in items.iter().enumerate() {
        let cy = rect.y + (i as f64 + 0.5) * slot;
        let x0 = map_x(it.start);
        let x1 = map_x(it.end);
        let bw = (x1 - x0).max(4.0);
        let color_idx = it
            .group
            .as_ref()
            .and_then(|g| group_map.get(g).copied())
            .unwrap_or(i);
        let color = opts.theme.palette[color_idx % 8];

        let _ = write!(
            body,
            r#"<rect x="{x0:.2}" y="{:.2}" width="{bw:.2}" height="{bar_h:.2}" rx="4" fill="{color}"/>"#,
            cy - bar_h * 0.5
        );
        let _ = write!(
            body,
            r#"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="{FONT_FAMILY}" font-size="10.5" fill="{}">{}</text>"#,
            rect.x - 10.0,
            cy + 3.8,
            opts.theme.fg,
            xml_escape(&truncate_label(&it.label, 20))
        );
    }

    svg.raw(&body);
    Ok(svg.finish())
}
