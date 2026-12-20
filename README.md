# 八色鳥 baseniao (v0.2.0)

![baseniao Hero](assets/baseniao-hero.jpg)

![baseniao Logo](assets/baseniao-logo.jpg)

**Pure-Rust In-Database Data Visualization, Image Privacy/pHash & QR/Barcode/TWQR Engine for PostgreSQL 19 (`pgrx 0.19.5`) + Standalone Multi-Core CLI** — #14 in the Taiwan Wildlife PostgreSQL Extension Series (*Pitta nympha*, Fairy Pitta / 仙八色鶇).

## Why Rust-Only (No Portable PL/pgSQL Twin)

Unlike the first 13 Taiwan Wildlife extensions—which focus on in-database data cleaning, statistics, and domain parsing and therefore ship with 100% bit-identical PL/pgSQL portable twins—**`baseniao` is intentionally Rust-only**.

High-resolution vector layout, anti-aliased rasterization, glyph shaping, and PNG compression sit cleanly beyond what PL/pgSQL is designed to express. By embedding pure-Rust SVG generation, `resvg` + `tiny-skia` rasterization, and **DejaVu Sans Regular & Bold** (`include_bytes!`) directly inside a single `8.8 MiB` `baseniao.so` binary, PostgreSQL gains:

- **Zero external C or system-font dependencies**: No Cairo, no Fontconfig, no ImageMagick, no headless browser—compiles cleanly on both `x86_64` and `ARM64`.
- **In-memory end-to-end analytics**: Complete the full pipeline—cleaning, aggregation, statistical modeling, and direct chart rendering—inside PostgreSQL memory without serializing rows out to Python or external BI servers.
- **Pure functional contract**: All **29 public functions** are strictly `IMMUTABLE` and `PARALLEL SAFE`, enabling direct use inside `GENERATED ALWAYS AS (...) STORED` columns, expression indexes, and multi-worker Parallel Queries.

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

## Colorblind-Friendly / Accessibility Showcase (色盲友善與無障礙視覺展示)

Roughly 1 in 12 men and 1 in 200 women live with some form of color vision deficiency, and production dashboards and printed reports are often viewed in grayscale. A chart that looks clear to its author can become unreadable for a colleague, a customer, or an auditor. For that reason `baseniao 0.1.0` ships two scientific themes dedicated to accessibility: **`okabe_ito`** for categorical series and **`viridis`** for continuous values. Both are rendered below directly inside `PostgreSQL 19.0` at `scale = 2.0`.

### 7. Multi-Series Line Chart — `okabe_ito` (Colorblind-Safe Categorical Palette)

The Okabe–Ito palette separates its series by **blue, orange, bluish green, and vermilion** instead of the classic red/green pairing. Blue and orange stay clearly different under deuteranopia and protanopia (red-green deficiencies), and the four hues also remain distinguishable under tritanopia (blue-yellow deficiency). Each region's line is therefore easy to follow, and the legend swatches match the lines exactly.

![Regional API p95 Latency multi-series line chart in the okabe_ito colorblind-safe theme](assets/gallery/07_okabe_ito_multi_line.png)

```sql
SELECT baseniao_svg_to_png(
  baseniao_multi_line_svg(
    ARRAY['00:00','02:00','04:00','06:00','08:00','10:00','12:00','14:00','16:00','18:00','20:00','22:00'],
    '[
      {"name":"Taipei","values":[42,38,35,40,68,95,112,108,120,134,98,61]},
      {"name":"Taichung","values":[30,27,25,29,52,74,81,79,88,97,72,45]},
      {"name":"Kaohsiung","values":[55,51,48,53,70,83,90,86,92,101,110,78]},
      {"name":"Hualien","values":[18,16,15,17,26,38,44,47,45,41,33,24]}
    ]'::jsonb,
    '{"theme":"okabe_ito","title":"Regional API p95 Latency (Okabe-Ito, Colorblind-Safe)","subtitle":"Four regions stay distinct for deuteranopia, protanopia and tritanopia readers","x_label":"Hour of Day","y_label":"p95 Latency (ms)","width":860,"height":480}'::jsonb
  ),
  2.0
);
```

### 8. Matrix Heatmap — `viridis` (Perceptually Uniform Continuous Scale)

Viridis moves from dark purple through blue and green to yellow with **monotonically increasing luminance**. Because the ordering is carried by brightness rather than by hue alone, low and high cells stay in the same order for readers with any color vision deficiency, and the heatmap remains readable when a report is printed or photocopied in grayscale. Every cell also prints its numeric value with a contrast-aware text color, so the data never depends on color alone.

![Weekly ticket-site load heatmap in the viridis perceptually uniform theme](assets/gallery/08_viridis_heatmap.png)

```sql
SELECT baseniao_svg_to_png(
  baseniao_heatmap_svg(
    ARRAY['Mon','Tue','Wed','Thu','Fri','Sat','Sun'],
    ARRAY['00-03','03-06','06-09','09-12','12-15','15-18','18-21','21-24'],
    '[
      [12, 8, 35, 72, 64, 78, 91, 48],
      [14, 9, 38, 75, 66, 80, 94, 51],
      [13, 8, 36, 74, 68, 82, 96, 53],
      [15, 10, 39, 77, 70, 84, 98, 55],
      [17, 11, 41, 79, 73, 88, 100, 62],
      [22, 15, 28, 58, 76, 90, 97, 70],
      [20, 13, 24, 52, 71, 85, 89, 60]
    ]'::jsonb,
    '{"theme":"viridis","title":"Weekly Ticket-Site Load by Time Block (Viridis)","subtitle":"Perceptually uniform luminance stays ordered for every color vision and in grayscale print","x_label":"Time Block","color_bar":true,"width":860,"height":480}'::jsonb
  ),
  2.0
);
```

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

## What Is New in v0.2.0 (3-Crate Workspace + Standalone CLI)

`baseniao v0.2.0` refactors the codebase into a clean **3-crate Cargo workspace** with zero C dependencies:

1. `crates/baseniao-core`: Pure-Rust engine (SVG/PNG charting, image EXIF/GPS privacy, resize, watermark, 64-bit pHash, QR SVG/PNG/decode, Code 128, EAN-13, Taiwan MOF E-Invoice Left QR, TWQR).
2. `crates/baseniao-pg`: Thin `pgrx 0.19.5` PostgreSQL 19 wrapper exposing all **29 `IMMUTABLE PARALLEL SAFE`** functions with SQLSTATE `22023` parameter validation.
3. `crates/baseniao-cli`: Standalone `baseniao` binary (zero PostgreSQL dependency) with multi-core `batch` directory processing and pre-built **macOS ARM64 / macOS x86_64 / Linux x86_64** releases.

### v0.2.0 Visual Samples (Bit-Identical Between PG 19.0 & CLI)

| Diagonal Watermark (EXIF Stripped) | Code 128 Barcode | Taiwan E-Invoice Left QR | Taiwan TWQR Payment QR |
| :---: | :---: | :---: | :---: |
| ![Watermarked Sample](assets/v020/watermarked.png) | ![Code 128 Sample](assets/v020/barcode_code128.png) | ![Taiwan E-Invoice QR](assets/v020/tw_einvoice_qr.png) | ![TWQR Sample](assets/v020/twqr_payment.png) |

### Standalone CLI Quick Start

Download pre-built binaries from [Releases (v0.2.0)](https://github.com/bunko666-cloud/baseniao/releases/tag/v0.2.0) and see the full guide in [`docs/CLI_GUIDE.md`](docs/CLI_GUIDE.md):

```bash
# Strip EXIF/GPS across an entire photo tree in parallel
baseniao batch img-strip-exif ./raw_photos -r -o ./clean_photos -j 4 --report-json ./report.json

# Generate a Taiwan TWQR payment QR and verify round-trip decoding
baseniao twqr-png --bank-code 004 --account 001234567890 --amount 500 --memo "Coffee" -o twqr.png
baseniao qr-decode twqr.png
```

## 29 Public Functions (`IMMUTABLE PARALLEL SAFE`)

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
| `baseniao_svg_to_png(svg text, scale float8 DEFAULT 2.0)` | `bytea` | Pure-Rust `resvg` + `tiny-skia` PNG rasterizer with embedded Sarasa Mono TC fonts (20,992 CJK ideographs) |
| `baseniao_svg_data_uri(svg text)` | `text` | Base64 `data:image/svg+xml;base64,...` URI for direct HTML / Markdown embedding |
| `baseniao_palette(theme text DEFAULT 'pitta_nympha')` | `jsonb` | Returns full color palette and surface tokens for the requested theme |
| `baseniao_themes()` | `jsonb` | Lists all 16 built-in themes with categories and display names |


### Group E: Image Privacy, Resize, Watermark & Perceptual Hash (6 functions)

| Function Signature | Return | Description |
| :--- | :--- | :--- |
| `baseniao_img_inspect(img bytea)` | `jsonb` | Inspect format, width, height, color_type, byte_len, `has_exif`, `exif_tag_count`, `has_gps`, and `sha256` |
| `baseniao_img_strip_exif(img bytea, opts jsonb DEFAULT '{}')` | `bytea` | Clean re-encode stripping all EXIF/GPS/XMP/IPTC metadata (`format`: `png`/`jpeg`/`webp`, `quality`: 1..100) |
| `baseniao_img_resize(img bytea, max_width int, max_height int, opts jsonb DEFAULT '{}')` | `bytea` | Aspect-ratio-preserving Lanczos3 resize/thumbnail with EXIF stripping |
| `baseniao_img_watermark(img bytea, label text, opts jsonb DEFAULT '{}')` | `bytea` | Semi-transparent text watermark via embedded Sarasa Mono TC (`position`: `diagonal`/`bottom_right`/`center`, `opacity`, `color`) |
| `baseniao_img_phash(img bytea)` | `text` | 64-bit DCT perceptual hash as 16-char lowercase hex |
| `baseniao_img_phash_distance(hash_a text, hash_b text)` | `int` | Hamming distance (0..64) between two 64-bit perceptual hashes |

### Group F: Barcodes, QR Codes, Taiwan E-Invoice & TWQR (7 functions)

| Function Signature | Return | Description |
| :--- | :--- | :--- |
| `baseniao_qr_svg(payload text, opts jsonb DEFAULT '{}')` | `text` | Crisp deterministic SVG QR code (`size`, `ec_level` L/M/Q/H, `fg`, `bg`, `margin`) |
| `baseniao_qr_png(payload text, opts jsonb DEFAULT '{}')` | `bytea` | Crisp pixel-exact PNG QR code |
| `baseniao_qr_decode(img bytea)` | `jsonb` | Pure-Rust `rqrr` QR decoder returning `{count, items: [{payload, version, ec_level}]}` |
| `baseniao_barcode_svg(code text, symbology text DEFAULT 'code128', opts jsonb DEFAULT '{}')` | `text` | 1D barcode SVG supporting `code128` and `ean13` (with checksum validation & human-readable text) |
| `baseniao_barcode_png(code text, symbology text DEFAULT 'code128', opts jsonb DEFAULT '{}')` | `bytea` | 1D barcode PNG rendered with embedded Sarasa Mono TC |
| `baseniao_tw_einvoice_qr_png(invoice_no, roc_date, random_code, sales_amt, total_amt, buyer_ubn, seller_ubn, opts)` | `bytea` | Validates Taiwan MOF 統一發票左 QR 77-char fixed header (+ optional `aes_cipher` / `items`) and renders scannable PNG |
| `baseniao_twqr_png(bank_code text, account text, amount int DEFAULT NULL, memo text DEFAULT NULL, opts jsonb DEFAULT '{}')` | `bytea` | Generates Taiwan TWQR (`TWQRP://...`) payment QR PNG, round-trip decodable by `baseniao_qr_decode` |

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

## Verification Summary (PostgreSQL 19.0 & Standalone CLI, v0.2.0)

- **Environment**: `PostgreSQL 19.0 (Debian 19.0-2.pgdg13+1)`, `x86_64`, `pgrx 0.19.5`, `baseniao.so` (`14 MiB`, release LTO thin), standalone `baseniao` CLI (`7.7 MiB`)
- **Workspace unit tests**: All tests passed with `RUSTFLAGS="-D warnings"` (0 compiler warnings)
- **PG 19.0 catalog audit**: **29/29** functions verified `provolatile = 'i'` and `proparallel = 's'`
- **v0.1.0 backward compatibility (`tests/verify.sql`)**: **18/18** core charting groups + `GENERATED ALWAYS AS (...) STORED` sparklines passed (5,000 sparklines in **10.771 ms** across 4 Parallel Workers)
- **v0.2.0 live verification (`tests/verify_v020.sql`)**:
  - EXIF + GPS strip: `has_exif=true, exif_tags=7, has_gps=true` (22,752 B) -> `has_exif=false, exif_tags=0, has_gps=false` (21,057 B)
  - pHash distances: identical=`0`, JPEG recompressed=`0`, resized 320x200=`0`, distinct image=`30`
  - QR / TWQR / Taiwan E-Invoice QR round-trip: **100% decoded** via `baseniao_qr_decode`
  - Parallel Query (1,000 rows `baseniao_qr_png`): **170.754 ms** (4-way parallel) vs **565.858 ms** (serial) — **3.31x speedup**
  - PG 19.0 vs CLI bit-identity: **8/8 operations 100% SHA-256 identical**
  - CLI multi-core batch (`baseniao batch img-strip-exif -r -j 4` on 200 nested EXIF+GPS JPEGs): **200/200 succeeded in 102.93 ms**

## License & Third-Party Notices

- Extension code: **Apache License 2.0** (see [`LICENSE`](LICENSE))
- Embedded Sarasa Mono TC fonts (v0.2.1+): **SIL Open Font License 1.1** (see [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md))

## v0.2.1 Highlights — Native Traditional & Simplified Chinese Rendering

- Replaced embedded DejaVu Sans with subsetted, gzip-compressed **Sarasa Mono TC** (`Regular` + `Bold`, 4.3 MiB each, covering all 20,992 CJK Unified Ideographs `U+4E00..U+9FFF`, Zhuyin, Kana, and fullwidth punctuation).
- Charts (`baseniao_*_svg` / `baseniao_svg_to_png`) and image watermarks (`baseniao_img_watermark`) render both Traditional Chinese (正體中文) and Simplified Chinese (简体中文) cleanly with zero system font dependencies.
- Upgraded SVG label truncation to CJK double-width display-column awareness.
- Verified on PostgreSQL 19.0 (`baseniao.so` 21 MiB, `baseniao` CLI 15 MiB): live TC+SC bar chart and diagonal watermark PNGs passed visual inspection, and PG 19.0 vs CLI watermark output is 100% SHA-256 bit-identical (`7edc7dc78b72c38aed47bd5ff19bd95156be1b7b1673c577f5d5a18bb63737e4`).
