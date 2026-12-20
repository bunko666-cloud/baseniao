# 八色鳥 baseniao (v0.1.0)

![baseniao Hero](assets/baseniao-hero.jpg)

![baseniao Logo](assets/baseniao-logo.jpg)

**Pure-Rust In-Database Data Visualization (SVG + PNG) for PostgreSQL 19 (`pgrx 0.19.5`)** — #14 in the Taiwan Wildlife PostgreSQL Extension Series (*Pitta nympha*, Fairy Pitta / 仙八色鶇).

## Why Rust-Only (No Portable PL/pgSQL Twin)

Unlike the first 13 Taiwan Wildlife extensions—which focus on in-database data cleaning, statistics, and domain parsing and therefore ship with 100% bit-identical PL/pgSQL portable twins—**`baseniao` is intentionally Rust-only**.

High-resolution vector layout, anti-aliased rasterization, glyph shaping, and PNG compression sit cleanly beyond what PL/pgSQL is designed to express. By embedding pure-Rust SVG generation, `resvg` + `tiny-skia` rasterization, and **DejaVu Sans Regular & Bold** (`include_bytes!`) directly inside a single `8.8 MiB` `baseniao.so` binary, PostgreSQL gains:

- **Zero external C or system-font dependencies**: No Cairo, no Fontconfig, no ImageMagick, no headless browser—compiles cleanly on both `x86_64` and `ARM64`.
- **In-memory end-to-end analytics**: Complete the full pipeline—cleaning, aggregation, statistical modeling, and direct chart rendering—inside PostgreSQL memory without serializing rows out to Python or external BI servers.
- **Pure functional contract**: All **16 public functions** are strictly `IMMUTABLE`, `PARALLEL SAFE`, and `STRICT`, enabling direct use inside `GENERATED ALWAYS AS (...) STORED` columns, expression indexes, and multi-worker Parallel Queries.

## Live PostgreSQL 19.0 Gallery

Every PNG below was rendered directly inside `PostgreSQL 19.0 (Debian 19.0-2.pgdg13+1)` on `x86_64` via `baseniao_svg_to_png(baseniao_*_svg(...), 2.0)` with zero external libraries.

### 1. Multi-Series Line Chart — `pitta_nympha` (Default Taiwan Fairy Pitta)
![Taiwan Seasonal Temperature Profiles](assets/gallery/01_pitta_nympha_multi_line.png)

### 2. Grouped Bar Chart (Dark Mode) — `pitta_rainbow`
![Throughput Index by Pipeline Stage](assets/gallery/02_pitta_rainbow_grouped_bar.png)

### 3. Scatter Plot with OLS Regression & R² — `washi` (和紙)
![Cache Hit Ratio vs Query Throughput](assets/gallery/03_washi_scatter_regression.png)

### 4. Matrix Heatmap — `ukiyoe` (浮世繪)
![Weekly Cluster Load Intensity](assets/gallery/04_ukiyoe_heatmap.png)

### 5. Multi-Group Boxplot (IQR & Outliers) — `seaborn_deep`
![Execution Latency Distribution by Plan Node](assets/gallery/05_seaborn_deep_boxplot.png)

### 6. Conversion Funnel — `matcha` (抹茶侘寂)
![Developer Adoption Funnel](assets/gallery/06_matcha_funnel.png)

## 16 Built-in Themes (4 Categories)

Query all themes at runtime with `SELECT baseniao_themes();` or inspect any palette with `SELECT baseniao_palette('pitta_nympha');`.

| Category | Theme Name | Display Name | Background |
| :--- | :--- | :--- | :--- |
| **Pitta (八色鳥羽色)** | `pitta_nympha` | Taiwan Fairy Pitta (仙八色鶇, default) | `#FCFBF7` |
| **Pitta (八色鳥羽色)** | `pitta_rainbow` | Rainbow Pitta (彩虹八色鳥, dark) | `#12151C` |
| **Pitta (八色鳥羽色)** | `pitta_blue_winged` | Blue-winged Pitta (藍翅八色鳥) | `#FFFFFF` |
| **Pitta (八色鳥羽色)** | `pitta_banded` | Banded Pitta (斑紋八色鳥) | `#FBF8F1` |
| **Seaborn** | `seaborn_deep` | Seaborn Deep | `#FFFFFF` |
| **Seaborn** | `seaborn_muted` | Seaborn Muted | `#FFFFFF` |
| **Seaborn** | `seaborn_pastel` | Seaborn Pastel | `#FFFFFF` |
| **Seaborn** | `seaborn_dark` | Seaborn Dark | `#181B22` |
| **Scientific** | `okabe_ito` | Okabe-Ito (Colorblind-Safe) | `#FFFFFF` |
| **Scientific** | `viridis` | Viridis (Perceptually Uniform) | `#FFFFFF` |
| **Japanese (日系美學)** | `washi` | Washi (和紙) | `#FAF7F0` |
| **Japanese (日系美學)** | `ukiyoe` | Ukiyo-e (浮世繪) | `#F6EFE1` |
| **Japanese (日系美學)** | `matcha` | Matcha (抹茶侘寂) | `#F7F8F3` |
| **Japanese (日系美學)** | `aizome` | Aizome (藍染) | `#F8FAFC` |
| **Japanese (日系美學)** | `sakura` | Sakura (櫻吹雪) | `#FFF9FA` |
| **Japanese (日系美學)** | `sumi` | Sumi (水墨朱印) | `#FAFAF8` |

## 16 Public Functions (`IMMUTABLE STRICT PARALLEL SAFE`)

### Chart Generators (SVG `text`)

| Function Signature | Return | Description |
| :--- | :--- | :--- |
| `baseniao_line_svg(labels text[], values float8[], opts jsonb DEFAULT '{}')` | `text` | Single-series line / area chart with gridlines and optional point markers |
| `baseniao_multi_line_svg(labels text[], series jsonb, opts jsonb DEFAULT '{}')` | `text` | Multi-series comparison line chart with automatic legend layout |
| `baseniao_bar_svg(labels text[], values float8[], opts jsonb DEFAULT '{}')` | `text` | Vertical or horizontal bar chart with optional value annotations |
| `baseniao_grouped_bar_svg(labels text[], series jsonb, opts jsonb DEFAULT '{}')` | `text` | Grouped or stacked multi-series bar chart |
| `baseniao_scatter_svg(x float8[], y float8[], opts jsonb DEFAULT '{}')` | `text` | Scatter plot with optional automatic OLS linear regression line and R² |
| `baseniao_hist_svg(values float8[], bins int DEFAULT 12, opts jsonb DEFAULT '{}')` | `text` | Histogram with configurable bins plus mean / median reference lines |
| `baseniao_boxplot_svg(groups text[], data jsonb, opts jsonb DEFAULT '{}')` | `text` | Multi-group boxplot with Q1/Median/Q3 boxes, 1.5×IQR whiskers, and outliers |
| `baseniao_heatmap_svg(row_labels text[], col_labels text[], matrix jsonb, opts jsonb DEFAULT '{}')` | `text` | 2D matrix heatmap with contrast-aware cell labels |
| `baseniao_funnel_svg(stages text[], values float8[], opts jsonb DEFAULT '{}')` | `text` | Conversion funnel with stage-to-stage and overall conversion rates |
| `baseniao_pie_svg(labels text[], values float8[], opts jsonb DEFAULT '{}')` | `text` | Pie or donut chart with percentage labels and legend |
| `baseniao_sparkline_svg(values float8[], opts jsonb DEFAULT '{}')` | `text` | Compact inline sparkline SVG designed for table rows and `GENERATED` columns |
| `baseniao_timeline_svg(items jsonb, opts jsonb DEFAULT '{}')` | `text` | Interval / Gantt timeline chart |

### Rasterization & Theme Utilities

| Function Signature | Return | Description |
| :--- | :--- | :--- |
| `baseniao_svg_to_png(svg text, scale float8 DEFAULT 2.0)` | `bytea` | Pure-Rust `resvg` + `tiny-skia` PNG rasterizer with embedded DejaVu Sans fonts |
| `baseniao_svg_data_uri(svg text)` | `text` | Base64 `data:image/svg+xml;base64,...` URI for direct HTML / Markdown embedding |
| `baseniao_palette(theme text DEFAULT 'pitta_nympha')` | `jsonb` | Returns full color palette and surface tokens for the requested theme |
| `baseniao_themes()` | `jsonb` | Lists all 16 built-in themes with categories and display names |

## Quick SQL Examples

```sql
CREATE EXTENSION baseniao;

-- 1. Render a scatter plot with OLS regression and convert directly to 2x Retina PNG
SELECT octet_length(
  baseniao_svg_to_png(
    baseniao_scatter_svg(
      ARRAY[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
      ARRAY[2.2, 4.1, 5.8, 8.3, 10.0, 11.9, 14.2, 16.1],
      '{"title":"Latency vs Load","regression":true,"theme":"washi","x_label":"Load","y_label":"ms"}'::jsonb
    ),
    2.0
  )
);

-- 2. Store pre-rendered sparklines inside a GENERATED ALWAYS AS (...) STORED column
CREATE TABLE metric_trends (
  metric_id text PRIMARY KEY,
  samples   float8[] NOT NULL,
  spark_svg text GENERATED ALWAYS AS (
    baseniao_sparkline_svg(samples, '{"theme":"pitta_nympha","width":140,"height":32}'::jsonb)
  ) STORED
);
```

## Verification Summary (PostgreSQL 19.0)

- **Environment**: `PostgreSQL 19.0 (Debian 19.0-2.pgdg13+1)`, `x86_64`, `pgrx 0.19.5`, `baseniao.so` (`8.8 MiB`, release LTO thin)
- **Rust unit tests**: **7/7 passed** (`cargo test --manifest-path rust/Cargo.toml --lib`)
- **PG 19.0 live verification (`tests/verify.sql`)**: **18/18 core verification groups passed**, including `GENERATED ALWAYS AS (...) STORED` sparklines (2/2 rows)
- **Parallel Query**: **5,000 sparklines** aggregated across **4 Parallel Workers** in **10.422 ms** (`Workers Planned: 4, Workers Launched: 4`)
- **Catalog check**: 16/16 functions verified `provolatile = 'i'`, `proparallel = 's'`, `proisstrict = true`

## License & Third-Party Notices

- Extension code: **Apache License 2.0** (see [`LICENSE`](LICENSE))
- Embedded DejaVu Sans fonts: **Bitstream Vera / Public Domain** (see [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md))
