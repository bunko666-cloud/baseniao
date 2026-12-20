//! 八色鳥 (baseniao) 0.1.0 — Pure-Rust In-Database Data Visualization for PostgreSQL (pgrx 0.19.5).
//!
//! 16 IMMUTABLE + PARALLEL SAFE + STRICT pure functions:
//!   - 12 SVG chart generators (line, multi_line, bar, grouped_bar, scatter, hist,
//!     boxplot, heatmap, funnel, pie, sparkline, timeline)
//!   - 2 rasterization / encoding helpers (svg_to_png, svg_data_uri)
//!   - 2 theme introspection helpers (palette, themes) covering 16 curated themes.

use pgrx::prelude::*;
use pgrx::JsonB;

mod charts;
mod render;
mod svg;
mod themes;

use themes::ParamError;

::pgrx::pg_module_magic!(name, version);

fn fail(msg: String) -> ! {
    ereport!(
        ERROR,
        PgSqlErrorCode::ERRCODE_INVALID_PARAMETER_VALUE,
        format!("baseniao: {msg}")
    );
}

fn ok<T>(r: themes::Result<T>) -> T {
    match r {
        Ok(v) => v,
        Err(ParamError(m)) => fail(m),
    }
}

// =========================================================================
// Group A: 12 Chart SVG Generators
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
// Group B: Rasterization & Theme Utilities (4 functions)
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
// Pure-Rust Unit Tests (cargo test --lib)
// =========================================================================

#[cfg(test)]
mod unit_tests {
    use super::*;
    use serde_json::json;

    fn lbls(s: &[&str]) -> Vec<Option<String>> {
        s.iter().map(|x| Some((*x).to_string())).collect()
    }

    fn nums(v: &[f64]) -> Vec<Option<f64>> {
        v.iter().map(|&x| Some(x)).collect()
    }

    #[test]
    fn test_all_16_themes_present_and_valid() {
        assert_eq!(themes::THEMES.len(), 16);
        let list = themes::all_themes_json();
        assert_eq!(list.as_array().unwrap().len(), 16);
        for t in themes::THEMES {
            let found = themes::get_theme(t.name).unwrap();
            assert_eq!(found.name, t.name);
            assert_eq!(found.palette.len(), 8);
            assert_eq!(found.gradient.len(), 5);
            let j = themes::theme_to_json(found);
            assert_eq!(j["name"], t.name);
        }
        assert!(themes::get_theme("nonexistent_theme").is_err());
    }

    #[test]
    fn test_xml_escaping_and_nice_ticks() {
        assert_eq!(svg::xml_escape(r#"A & B <C> "D" 'E'"#), "A &amp; B &lt;C&gt; &quot;D&quot; &#39;E&#39;");
        let (lo, hi, ticks) = svg::nice_ticks(3.2, 97.8, 6);
        assert!(lo <= 3.2 && hi >= 97.8 && ticks.len() >= 4);
        let (lo2, hi2, ticks2) = svg::nice_ticks(5.0, 5.0, 5);
        assert!(lo2 < 5.0 && hi2 > 5.0 && ticks2.len() >= 2);
    }

    #[test]
    fn test_line_and_multi_line_svg() {
        let s1 = charts::line_svg(
            &lbls(&["Jan", "Feb", "Mar", "Apr"]),
            &[Some(10.0), None, Some(25.0), Some(18.0)],
            &json!({"title": "A & B <Sales>", "area": true, "smooth": true, "show_values": true}),
        )
        .unwrap();
        assert!(s1.starts_with("<svg") && s1.ends_with("</svg>"));
        assert!(s1.contains("A &amp; B &lt;Sales&gt;"));

        let s2 = charts::multi_line_svg(
            &lbls(&["Q1", "Q2", "Q3", "Q4"]),
            &json!([
                {"name": "North", "values": [12, 18, 22, 30]},
                {"name": "South", "values": [9, 14, 19, 24]}
            ]),
            &json!({"theme": "pitta_nympha", "smooth": true}),
        )
        .unwrap();
        assert!(s2.contains("North") && s2.contains("South"));
    }

    #[test]
    fn test_bar_and_grouped_bar_svg() {
        let b1 = charts::bar_svg(
            &lbls(&["A", "B", "C"]),
            &nums(&[-12.5, 20.0, 35.0]),
            &json!({"horizontal": true, "show_values": true, "theme": "pitta_blue_winged"}),
        )
        .unwrap();
        assert!(b1.contains("<rect"));

        let b2 = charts::grouped_bar_svg(
            &lbls(&["2024", "2025", "2026"]),
            &json!([
                {"name": "Web", "values": [40, 55, 70]},
                {"name": "App", "values": [25, 48, 82]}
            ]),
            &json!({"mode": "grouped", "theme": "pitta_rainbow"}),
        )
        .unwrap();
        assert!(b2.contains("Web") && b2.contains("App"));

        let b3 = charts::grouped_bar_svg(
            &lbls(&["2024", "2025"]),
            &json!([
                {"name": "Web", "values": [40, 55]},
                {"name": "App", "values": [25, 48]}
            ]),
            &json!({"mode": "stacked", "theme": "pitta_banded"}),
        )
        .unwrap();
        assert!(b3.contains("<rect"));
    }

    #[test]
    fn test_scatter_hist_boxplot_svg() {
        let sc = charts::scatter_svg(
            &nums(&[1.0, 2.0, 3.0, 4.0, 5.0]),
            &nums(&[2.1, 4.0, 5.9, 8.2, 10.1]),
            &json!({"regression": true, "theme": "washi", "title": "OLS Fit"}),
        )
        .unwrap();
        assert!(sc.contains("R² ="));

        let hi = charts::hist_svg(
            &nums(&[1.0, 2.0, 2.5, 3.0, 3.1, 3.8, 4.2, 5.0, 6.5, 8.0]),
            6,
            &json!({"theme": "okabe_ito"}),
        )
        .unwrap();
        assert!(hi.contains("Mean:") && hi.contains("Median:"));

        let bp = charts::boxplot_svg(
            &lbls(&["Alpha", "Beta"]),
            &json!([[10, 12, 14, 15, 16, 18, 35], [20, 22, 23, 25, 27, 29]]),
            &json!({"theme": "seaborn_deep"}),
        )
        .unwrap();
        assert!(bp.contains("Alpha") && bp.contains("Beta"));
    }

    #[test]
    fn test_heatmap_funnel_pie_sparkline_timeline_svg() {
        let hm = charts::heatmap_svg(
            &lbls(&["Mon", "Tue"]),
            &lbls(&["AM", "PM", "Eve"]),
            &json!([[10, 45, 80], [20, 60, 95]]),
            &json!({"theme": "ukiyoe"}),
        )
        .unwrap();
        assert!(hm.contains("Mon") && hm.contains("Eve"));

        let fnl = charts::funnel_svg(
            &lbls(&["Visit", "Signup", "Trial", "Paid"]),
            &nums(&[10000.0, 3200.0, 1100.0, 420.0]),
            &json!({"theme": "matcha"}),
        )
        .unwrap();
        assert!(fnl.contains("<polygon") && fnl.contains("100.0% overall"));

        let pie = charts::pie_svg(
            &lbls(&["Rust", "SQL", "Go"]),
            &nums(&[55.0, 30.0, 15.0]),
            &json!({"donut": true, "theme": "sakura"}),
        )
        .unwrap();
        assert!(pie.contains("Total") && pie.contains("55.0%"));

        for variant in ["line", "area", "bar"] {
            let sp = charts::sparkline_svg(
                &nums(&[3.0, 5.0, 2.0, 8.0, 6.0, 9.0]),
                &json!({"variant": variant, "theme": "aizome"}),
            )
            .unwrap();
            assert!(sp.starts_with("<svg") && sp.ends_with("</svg>"));
        }

        let tl = charts::timeline_svg(
            &json!([
                {"label": "Design", "start": 0, "end": 3, "group": "Plan"},
                {"label": "Build", "start": 2, "end": 7, "group": "Eng"},
                {"label": "Verify", "start": 6, "end": 9, "group": "QA"}
            ]),
            &json!({"theme": "sumi", "title": "Release Schedule"}),
        )
        .unwrap();
        assert!(tl.contains("Design") && tl.contains("Release Schedule"));
    }

    #[test]
    fn test_svg_to_png_and_data_uri_and_errors() {
        let svg_str = charts::line_svg(
            &lbls(&["A", "B", "C"]),
            &nums(&[10.0, 25.0, 18.0]),
            &json!({"title": "PNG Test", "theme": "pitta_nympha"}),
        )
        .unwrap();

        let png = render::svg_to_png(&svg_str, 1.5).unwrap();
        assert!(png.len() > 1000);
        assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);

        let uri = render::svg_data_uri(&svg_str).unwrap();
        assert!(uri.starts_with("data:image/svg+xml;base64,"));

        // Error cases
        assert!(render::svg_to_png(&svg_str, 0.0).is_err());
        assert!(render::svg_to_png(&svg_str, 9.0).is_err());
        assert!(render::svg_to_png("not-xml", 1.0).is_err());
        assert!(charts::line_svg(&[], &[], &json!({})).is_err());
        assert!(charts::hist_svg(&nums(&[1.0]), 0, &json!({})).is_err());
        assert!(charts::funnel_svg(&lbls(&["A"]), &nums(&[-1.0]), &json!({})).is_err());
    }
}
