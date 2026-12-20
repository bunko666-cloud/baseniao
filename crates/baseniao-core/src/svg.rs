//! Shared SVG construction, XML escaping, option parsing, and Wilkinson/Heckbert nice ticks.

use crate::themes::{get_theme, ParamError, Result, Theme};
use serde_json::Value;
use std::fmt::Write;

pub const FONT_FAMILY: &str = "Sarasa Mono TC, sans-serif";

#[derive(Debug, Clone)]
pub struct ChartOpts {
    pub theme: &'static Theme,
    pub width: f64,
    pub height: f64,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub x_label: Option<String>,
    pub y_label: Option<String>,
    pub legend: bool,
    pub grid: bool,
    pub show_values: bool,
    pub smooth: bool,
    pub area: bool,
    pub horizontal: bool,
    pub mode: String,
    pub regression: bool,
    pub donut: bool,
    pub variant: String,
    pub show_mean: bool,
    pub show_median: bool,
    pub color_bar: bool,
}

impl ChartOpts {
    pub fn parse(val: &Value, default_w: f64, default_h: f64) -> Result<Self> {
        let obj = match val {
            Value::Null => None,
            Value::Object(m) => Some(m),
            _ => {
                return Err(ParamError(
                    "opts must be a JSON object (e.g. '{}'::jsonb)".into(),
                ))
            }
        };

        let get_str = |k: &str| -> Option<String> {
            obj.and_then(|m| m.get(k))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        };
        let get_bool = |k: &str, def: bool| -> bool {
            obj.and_then(|m| m.get(k))
                .and_then(|v| v.as_bool())
                .unwrap_or(def)
        };
        let get_f64 = |k: &str, def: f64| -> Result<f64> {
            match obj.and_then(|m| m.get(k)) {
                None | Some(Value::Null) => Ok(def),
                Some(v) => v
                    .as_f64()
                    .filter(|x| x.is_finite())
                    .ok_or_else(|| ParamError(format!("opts.{k} must be a finite number"))),
            }
        };

        let theme_name = get_str("theme").unwrap_or_else(|| "pitta_nympha".to_string());
        let theme = get_theme(&theme_name)?;

        let width = get_f64("width", default_w)?;
        let height = get_f64("height", default_h)?;
        if !(32.0..=4096.0).contains(&width) {
            return Err(ParamError(format!(
                "opts.width ({width}) must be between 32 and 4096"
            )));
        }
        if !(16.0..=4096.0).contains(&height) {
            return Err(ParamError(format!(
                "opts.height ({height}) must be between 16 and 4096"
            )));
        }

        let mode = get_str("mode").unwrap_or_else(|| "grouped".to_string());
        if mode != "grouped" && mode != "stacked" {
            return Err(ParamError(format!(
                "opts.mode must be 'grouped' or 'stacked', got '{mode}'"
            )));
        }

        let variant = get_str("variant").unwrap_or_else(|| "line".to_string());
        if variant != "line" && variant != "bar" && variant != "area" {
            return Err(ParamError(format!(
                "opts.variant must be 'line', 'bar', or 'area', got '{variant}'"
            )));
        }

        Ok(Self {
            theme,
            width,
            height,
            title: get_str("title").filter(|s| !s.trim().is_empty()),
            subtitle: get_str("subtitle").filter(|s| !s.trim().is_empty()),
            x_label: get_str("x_label").filter(|s| !s.trim().is_empty()),
            y_label: get_str("y_label").filter(|s| !s.trim().is_empty()),
            legend: get_bool("legend", true),
            grid: get_bool("grid", true),
            show_values: get_bool("show_values", false),
            smooth: get_bool("smooth", false),
            area: get_bool("area", false),
            horizontal: get_bool("horizontal", false),
            mode,
            regression: get_bool("regression", false),
            donut: get_bool("donut", false),
            variant,
            show_mean: get_bool("show_mean", true),
            show_median: get_bool("show_median", true),
            color_bar: get_bool("color_bar", true),
        })
    }
}

pub fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c if c.is_control() && c != '\n' && c != '\t' => {}
            c => out.push(c),
        }
    }
    out
}

fn char_display_width(c: char) -> usize {
    let cp = c as u32;
    if (0x2E80..=0x9FFF).contains(&cp)
        || (0xF900..=0xFAFF).contains(&cp)
        || (0xFE10..=0xFE6F).contains(&cp)
        || (0xFF00..=0xFF60).contains(&cp)
        || (0xFFE0..=0xFFE6).contains(&cp)
    {
        2
    } else {
        1
    }
}

pub fn truncate_label(s: &str, max_cols: usize) -> String {
    let total_w: usize = s.chars().map(char_display_width).sum();
    if total_w <= max_cols {
        return s.to_string();
    }
    if max_cols <= 1 {
        return "…".to_string();
    }
    let budget = max_cols - 1;
    let mut used = 0;
    let mut out = String::new();
    for c in s.chars() {
        let w = char_display_width(c);
        if used + w > budget {
            break;
        }
        out.push(c);
        used += w;
    }
    out.push('…');
    out
}

/// Format numbers cleanly for axes and data labels.
pub fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return "0".to_string();
    }
    let v = if v.abs() < 1e-12 { 0.0 } else { v };
    let abs = v.abs();
    if abs >= 1_000_000_000.0 {
        trim_zeros(&format!("{:.2}", v / 1_000_000_000.0)) + "B"
    } else if abs >= 1_000_000.0 {
        trim_zeros(&format!("{:.2}", v / 1_000_000.0)) + "M"
    } else if abs >= 10_000.0 {
        trim_zeros(&format!("{:.1}", v / 1_000.0)) + "K"
    } else if (v - v.round()).abs() < 1e-9 && abs < 1e9 {
        format!("{}", v.round() as i64)
    } else if abs >= 100.0 {
        trim_zeros(&format!("{:.1}", v))
    } else if abs >= 1.0 {
        trim_zeros(&format!("{:.2}", v))
    } else {
        trim_zeros(&format!("{:.3}", v))
    }
}

fn trim_zeros(s: &str) -> String {
    if !s.contains('.') {
        return s.to_string();
    }
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" || trimmed.is_empty() {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Heckbert / Wilkinson nice axis ticks.
/// Returns (nice_min, nice_max, ticks).
pub fn nice_ticks(mut min_val: f64, mut max_val: f64, target_ticks: usize) -> (f64, f64, Vec<f64>) {
    let target = target_ticks.clamp(2, 12) as f64;
    if !min_val.is_finite() || !max_val.is_finite() {
        return (0.0, 1.0, vec![0.0, 0.5, 1.0]);
    }
    if min_val > max_val {
        std::mem::swap(&mut min_val, &mut max_val);
    }
    if (max_val - min_val).abs() < 1e-12 {
        let pad = if min_val.abs() > 1e-9 {
            min_val.abs() * 0.2
        } else {
            1.0
        };
        min_val -= pad;
        max_val += pad;
    }

    let range = nice_num(max_val - min_val, false);
    let step = nice_num(range / (target - 1.0), true);
    let nice_min = (min_val / step).floor() * step;
    let nice_max = (max_val / step).ceil() * step;

    let mut ticks = Vec::new();
    let mut x = nice_min;
    let limit = nice_max + step * 0.5;
    let mut guard = 0;
    while x <= limit && guard < 64 {
        let clean = if x.abs() < step * 1e-9 { 0.0 } else { x };
        ticks.push(clean);
        x += step;
        guard += 1;
    }
    if ticks.len() < 2 {
        ticks = vec![nice_min, nice_max];
    }
    (nice_min, nice_max, ticks)
}

fn nice_num(range: f64, round: bool) -> f64 {
    let exp = range.log10().floor();
    let frac = range / 10f64.powf(exp);
    let nice_frac = if round {
        if frac < 1.5 {
            1.0
        } else if frac < 3.0 {
            2.0
        } else if frac < 7.0 {
            5.0
        } else {
            10.0
        }
    } else if frac <= 1.0 {
        1.0
    } else if frac <= 2.0 {
        2.0
    } else if frac <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice_frac * 10f64.powf(exp)
}

#[derive(Debug, Clone, Copy)]
pub struct PlotRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl PlotRect {
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
}

pub struct SvgBuilder {
    buf: String,
    pub width: f64,
    pub height: f64,
    pub theme: &'static Theme,
}

impl SvgBuilder {
    pub fn new(width: f64, height: f64, theme: &'static Theme) -> Self {
        let mut buf = String::with_capacity(4096);
        let _ = write!(
            buf,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.0}" height="{h:.0}" viewBox="0 0 {w:.0} {h:.0}">"#,
            w = width,
            h = height
        );
        Self {
            buf,
            width,
            height,
            theme,
        }
    }

    pub fn raw(&mut self, s: &str) {
        self.buf.push_str(s);
    }

    pub fn draw_background(&mut self) {
        let _ = write!(
            self.buf,
            r#"<rect x="0" y="0" width="{:.1}" height="{:.1}" rx="10" fill="{}"/>"#,
            self.width, self.height, self.theme.background
        );
    }

    pub fn draw_plot_bg(&mut self, rect: PlotRect) {
        let _ = write!(
            self.buf,
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="4" fill="{}"/>"#,
            rect.x, rect.y, rect.w, rect.h, self.theme.plot_bg
        );
    }

    /// Draws title and optional subtitle; returns the Y position below the header.
    pub fn draw_header(&mut self, title: Option<&str>, subtitle: Option<&str>, left_pad: f64) -> f64 {
        let mut y: f64 = 20.0;
        if let Some(t) = title {
            y += 14.0;
            let _ = write!(
                self.buf,
                r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="16" font-weight="bold" fill="{}">{}</text>"#,
                left_pad,
                y,
                FONT_FAMILY,
                self.theme.fg,
                xml_escape(t)
            );
            y += 6.0;
        }
        if let Some(sub) = subtitle {
            y += 14.0;
            let _ = write!(
                self.buf,
                r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="11.5" fill="{}">{}</text>"#,
                left_pad,
                y,
                FONT_FAMILY,
                self.theme.muted,
                xml_escape(sub)
            );
            y += 8.0;
        }
        y.max(24.0)
    }

    /// Draws a horizontal legend bar; returns the Y position below it.
    pub fn draw_horizontal_legend(&mut self, items: &[(&str, &str)], left_x: f64, top_y: f64, max_w: f64) -> f64 {
        if items.is_empty() {
            return top_y;
        }
        let mut cx = left_x;
        let mut cy = top_y + 10.0;
        let right_limit = left_x + max_w;
        for &(name, color) in items {
            let label = truncate_label(name, 26);
            let approx_w = 18.0 + (label.chars().count() as f64) * 6.8 + 16.0;
            if cx > left_x && cx + approx_w > right_limit {
                cx = left_x;
                cy += 18.0;
            }
            let _ = write!(
                self.buf,
                r#"<rect x="{:.1}" y="{:.1}" width="11" height="11" rx="2.5" fill="{}"/>"#,
                cx,
                cy - 9.0,
                color
            );
            let _ = write!(
                self.buf,
                r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="11" fill="{}">{}</text>"#,
                cx + 15.0,
                cy,
                FONT_FAMILY,
                self.theme.fg,
                xml_escape(&label)
            );
            cx += approx_w;
        }
        cy + 12.0
    }

    pub fn draw_y_axis_and_grid(
        &mut self,
        rect: PlotRect,
        y_min: f64,
        y_max: f64,
        ticks: &[f64],
        show_grid: bool,
        y_label: Option<&str>,
    ) {
        let span = (y_max - y_min).max(1e-12);
        for &t in ticks {
            let py = rect.bottom() - ((t - y_min) / span) * rect.h;
            if py < rect.y - 1.0 || py > rect.bottom() + 1.0 {
                continue;
            }
            if show_grid {
                let _ = write!(
                    self.buf,
                    r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1"/>"#,
                    rect.x, py, rect.right(), py, self.theme.grid
                );
            }
            let _ = write!(
                self.buf,
                r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1"/>"#,
                rect.x - 4.0, py, rect.x, py, self.theme.axis
            );
            let _ = write!(
                self.buf,
                r#"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="{}" font-size="10.5" fill="{}">{}</text>"#,
                rect.x - 8.0,
                py + 3.5,
                FONT_FAMILY,
                self.theme.muted,
                xml_escape(&fmt_num(t))
            );
        }
        let _ = write!(
            self.buf,
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1.2"/>"#,
            rect.x, rect.y, rect.x, rect.bottom(), self.theme.axis
        );
        if let Some(lbl) = y_label {
            let cx = 16.0;
            let cy = rect.y + rect.h * 0.5;
            let _ = write!(
                self.buf,
                r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="11.5" font-weight="bold" fill="{}" transform="rotate(-90 {:.1} {:.1})">{}</text>"#,
                cx,
                cy,
                FONT_FAMILY,
                self.theme.muted,
                cx,
                cy,
                xml_escape(lbl)
            );
        }
    }

    pub fn draw_x_axis_line(&mut self, rect: PlotRect, x_label: Option<&str>) {
        let _ = write!(
            self.buf,
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1.2"/>"#,
            rect.x, rect.bottom(), rect.right(), rect.bottom(), self.theme.axis
        );
        if let Some(lbl) = x_label {
            let _ = write!(
                self.buf,
                r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="11.5" font-weight="bold" fill="{}">{}</text>"#,
                rect.x + rect.w * 0.5,
                self.height - 12.0,
                FONT_FAMILY,
                self.theme.muted,
                xml_escape(lbl)
            );
        }
    }

    pub fn draw_x_category_labels(&mut self, rect: PlotRect, labels: &[String], centers: &[f64]) {
        if labels.is_empty() || centers.is_empty() {
            return;
        }
        let max_fit = ((rect.w / 62.0).floor() as usize).max(2);
        let step = if labels.len() > max_fit {
            (labels.len() + max_fit - 1) / max_fit
        } else {
            1
        };
        let max_chars = if labels.len() <= 8 { 16 } else { 11 };
        for (i, lbl) in labels.iter().enumerate() {
            if i % step != 0 && i != labels.len() - 1 {
                continue;
            }
            if i >= centers.len() {
                break;
            }
            let cx = centers[i];
            let _ = write!(
                self.buf,
                r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1"/>"#,
                cx,
                rect.bottom(),
                cx,
                rect.bottom() + 4.0,
                self.theme.axis
            );
            let _ = write!(
                self.buf,
                r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="10.5" fill="{}">{}</text>"#,
                cx,
                rect.bottom() + 17.0,
                FONT_FAMILY,
                self.theme.muted,
                xml_escape(&truncate_label(lbl, max_chars))
            );
        }
    }

    pub fn finish(mut self) -> String {
        self.buf.push_str("</svg>");
        self.buf
    }
}
