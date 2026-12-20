//! 八色鳥 (baseniao) 0.2.1 — Standalone Pure-Rust Image Privacy, pHash & QR/Barcode CLI.
//!
//! Shares 100% of its core engine with the PostgreSQL 19 `baseniao` extension
//! (bit-for-bit identical output) and adds multi-core `batch` directory processing.

use baseniao_core::{codes, imaging, themes};
use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Parser)]
#[command(
    name = "baseniao",
    version,
    about = "baseniao (八色鳥) — Pure-Rust Image Privacy (EXIF/GPS strip), Resize, Watermark, pHash & QR/Barcode/TWQR CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, Copy, ValueEnum)]
enum BatchOp {
    ImgInspect,
    ImgStripExif,
    ImgResize,
    ImgWatermark,
    ImgPhash,
    QrDecode,
}

#[derive(Subcommand)]
enum Commands {
    /// Inspect image format, dimensions, EXIF/GPS flags, and SHA-256
    ImgInspect {
        /// Input image file
        input: PathBuf,
    },
    /// Strip all EXIF/GPS/XMP/IPTC metadata via clean re-encoding
    ImgStripExif {
        /// Input image file
        input: PathBuf,
        /// Output image file
        #[arg(short, long)]
        output: PathBuf,
        /// Output format: png, jpeg, webp
        #[arg(long)]
        format: Option<String>,
        /// JPEG quality (1..100)
        #[arg(long)]
        quality: Option<i64>,
        /// Additional JSON options
        #[arg(long, default_value = "{}")]
        opts: String,
    },
    /// Aspect-ratio-preserving resize/thumbnail (strips EXIF)
    ImgResize {
        /// Input image file
        input: PathBuf,
        /// Output image file
        #[arg(short, long)]
        output: PathBuf,
        /// Maximum output width
        #[arg(long)]
        max_width: i32,
        /// Maximum output height
        #[arg(long)]
        max_height: i32,
        /// Output format: png, jpeg, webp
        #[arg(long)]
        format: Option<String>,
        /// JPEG quality (1..100)
        #[arg(long)]
        quality: Option<i64>,
        /// Additional JSON options
        #[arg(long, default_value = "{}")]
        opts: String,
    },
    /// Apply a semi-transparent text watermark (embedded Sarasa Mono TC, strips EXIF)
    ImgWatermark {
        /// Input image file
        input: PathBuf,
        /// Output image file
        #[arg(short, long)]
        output: PathBuf,
        /// Watermark text label
        #[arg(long)]
        label: String,
        /// Position: diagonal, bottom_right, center
        #[arg(long)]
        position: Option<String>,
        /// Opacity in (0, 1]
        #[arg(long)]
        opacity: Option<f64>,
        /// Hex text color (e.g. #ffffff)
        #[arg(long)]
        color: Option<String>,
        /// Output format: png, jpeg, webp
        #[arg(long)]
        format: Option<String>,
        /// JPEG quality (1..100)
        #[arg(long)]
        quality: Option<i64>,
        /// Additional JSON options
        #[arg(long, default_value = "{}")]
        opts: String,
    },
    /// Compute 64-bit DCT perceptual hash (16-char hex)
    ImgPhash {
        /// Input image file
        input: PathBuf,
    },
    /// Compute Hamming distance (0..64) between two 16-char hex pHashes
    ImgPhashDistance {
        hash_a: String,
        hash_b: String,
    },
    /// Generate a crisp SVG QR code
    QrSvg {
        /// Payload text
        payload: String,
        /// Output SVG file (omit to write to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[arg(long)]
        size: Option<i64>,
        #[arg(long)]
        ec_level: Option<String>,
        #[arg(long)]
        fg: Option<String>,
        #[arg(long)]
        bg: Option<String>,
        #[arg(long)]
        margin: Option<i64>,
        #[arg(long, default_value = "{}")]
        opts: String,
    },
    /// Generate a crisp pixel-exact PNG QR code
    QrPng {
        /// Payload text
        payload: String,
        /// Output PNG file
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long)]
        size: Option<i64>,
        #[arg(long)]
        ec_level: Option<String>,
        #[arg(long)]
        fg: Option<String>,
        #[arg(long)]
        bg: Option<String>,
        #[arg(long)]
        margin: Option<i64>,
        #[arg(long, default_value = "{}")]
        opts: String,
    },
    /// Decode QR code(s) from an image file
    QrDecode {
        /// Input image file
        input: PathBuf,
    },
    /// Generate a 1D barcode SVG (code128 or ean13)
    BarcodeSvg {
        /// Barcode content
        code: String,
        /// Symbology: code128 or ean13
        #[arg(long, default_value = "code128")]
        symbology: String,
        /// Output SVG file (omit to write to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[arg(long)]
        height: Option<i64>,
        #[arg(long)]
        module_width: Option<i64>,
        #[arg(long)]
        margin: Option<i64>,
        #[arg(long)]
        no_text: bool,
        #[arg(long)]
        fg: Option<String>,
        #[arg(long)]
        bg: Option<String>,
        #[arg(long, default_value = "{}")]
        opts: String,
    },
    /// Generate a 1D barcode PNG (code128 or ean13)
    BarcodePng {
        /// Barcode content
        code: String,
        /// Output PNG file
        #[arg(short, long)]
        output: PathBuf,
        /// Symbology: code128 or ean13
        #[arg(long, default_value = "code128")]
        symbology: String,
        #[arg(long)]
        height: Option<i64>,
        #[arg(long)]
        module_width: Option<i64>,
        #[arg(long)]
        margin: Option<i64>,
        #[arg(long)]
        no_text: bool,
        #[arg(long)]
        fg: Option<String>,
        #[arg(long)]
        bg: Option<String>,
        #[arg(long, default_value = "{}")]
        opts: String,
    },
    /// Generate Taiwan MOF E-Invoice Left QR PNG (77-char validated header)
    TwEinvoiceQr {
        #[arg(long)]
        invoice_no: String,
        #[arg(long)]
        roc_date: String,
        #[arg(long)]
        random_code: String,
        #[arg(long)]
        sales_amt: i32,
        #[arg(long)]
        total_amt: i32,
        #[arg(long)]
        buyer_ubn: String,
        #[arg(long)]
        seller_ubn: String,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long)]
        aes_cipher: Option<String>,
        #[arg(long)]
        size: Option<i64>,
        #[arg(long)]
        ec_level: Option<String>,
        #[arg(long, default_value = "{}")]
        opts: String,
    },
    /// Generate Taiwan TWQR (TWQRP://) payment QR PNG
    TwqrPng {
        #[arg(long)]
        bank_code: String,
        #[arg(long)]
        account: String,
        #[arg(long)]
        amount: Option<i32>,
        #[arg(long)]
        memo: Option<String>,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long)]
        size: Option<i64>,
        #[arg(long)]
        ec_level: Option<String>,
        #[arg(long, default_value = "{}")]
        opts: String,
    },
    /// List all 16 built-in charting themes as JSON
    Themes,
    /// Process a directory of images in parallel across CPU cores
    Batch {
        /// Batch operation to perform
        #[arg(value_enum)]
        op: BatchOp,
        /// Input directory containing images
        input_dir: PathBuf,
        /// Recurse into subdirectories (preserving folder hierarchy)
        #[arg(short, long)]
        recursive: bool,
        /// Output directory (required for img-strip-exif, img-resize, img-watermark)
        #[arg(short, long)]
        output_dir: Option<PathBuf>,
        /// Number of parallel worker threads (default: available CPU cores)
        #[arg(short, long)]
        jobs: Option<usize>,
        /// Continue processing remaining files if an individual file fails
        #[arg(long, default_value_t = true)]
        continue_on_error: bool,
        /// Write structured JSON summary report to this file
        #[arg(long)]
        report_json: Option<PathBuf>,
        /// Output format: png, jpeg, webp
        #[arg(long)]
        format: Option<String>,
        /// JPEG quality (1..100)
        #[arg(long)]
        quality: Option<i64>,
        /// Maximum width (for img-resize)
        #[arg(long)]
        max_width: Option<i32>,
        /// Maximum height (for img-resize)
        #[arg(long)]
        max_height: Option<i32>,
        /// Watermark text (for img-watermark)
        #[arg(long)]
        label: Option<String>,
        /// Watermark position: diagonal, bottom_right, center
        #[arg(long)]
        position: Option<String>,
        /// Watermark opacity in (0, 1]
        #[arg(long)]
        opacity: Option<f64>,
        /// Watermark hex color
        #[arg(long)]
        color: Option<String>,
        /// Additional JSON options
        #[arg(long, default_value = "{}")]
        opts: String,
    },
}

fn parse_opts_map(raw: &str) -> Result<Map<String, Value>, String> {
    let val: Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid --opts JSON: {e}"))?;
    match val {
        Value::Object(m) => Ok(m),
        _ => Err("--opts must be a JSON object".into()),
    }
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("failed to read '{}': {e}", path.display()))
}

fn write_bytes(path: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create directory '{}': {e}", parent.display()))?;
        }
    }
    fs::write(path, data).map_err(|e| format!("failed to write '{}': {e}", path.display()))
}

fn is_image_file(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "jpg" | "jpeg" | "png" | "webp" | "gif" | "bmp"
    )
}

fn collect_images(root: &Path, recursive: bool) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = fs::read_dir(&dir)
            .map_err(|e| format!("failed to read dir '{}': {e}", dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("dir entry error: {e}"))?;
            let path = entry.path();
            if path.is_dir() {
                if recursive {
                    stack.push(path);
                }
            } else if path.is_file() && is_image_file(&path) {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

fn output_path_for(rel: &Path, out_root: &Path, format: Option<&str>) -> PathBuf {
    let mut target = out_root.join(rel);
    if let Some(fmt) = format {
        let lower = fmt.trim().to_ascii_lowercase();
        let ext = match lower.as_str() {
            "jpeg" | "jpg" => "jpg",
            "webp" => "webp",
            "png" => "png",
            other => other,
        };
        target.set_extension(ext);
    }
    target
}

#[derive(Debug, Serialize)]
struct BatchItemResult {
    input: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    output: Option<String>,
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.command {
        Commands::ImgInspect { input } => {
            let bytes = read_bytes(&input)?;
            let info = imaging::img_inspect(&bytes).map_err(|e| e.0)?;
            println!("{}", serde_json::to_string_pretty(&info).unwrap());
        }
        Commands::ImgStripExif {
            input,
            output,
            format,
            quality,
            opts,
        } => {
            let mut m = parse_opts_map(&opts)?;
            if let Some(f) = format {
                m.insert("format".into(), Value::String(f));
            }
            if let Some(q) = quality {
                m.insert("quality".into(), Value::Number(q.into()));
            }
            let bytes = read_bytes(&input)?;
            let out = imaging::img_strip_exif(&bytes, &Value::Object(m)).map_err(|e| e.0)?;
            write_bytes(&output, &out)?;
        }
        Commands::ImgResize {
            input,
            output,
            max_width,
            max_height,
            format,
            quality,
            opts,
        } => {
            let mut m = parse_opts_map(&opts)?;
            if let Some(f) = format {
                m.insert("format".into(), Value::String(f));
            }
            if let Some(q) = quality {
                m.insert("quality".into(), Value::Number(q.into()));
            }
            let bytes = read_bytes(&input)?;
            let out = imaging::img_resize(&bytes, max_width, max_height, &Value::Object(m))
                .map_err(|e| e.0)?;
            write_bytes(&output, &out)?;
        }
        Commands::ImgWatermark {
            input,
            output,
            label,
            position,
            opacity,
            color,
            format,
            quality,
            opts,
        } => {
            let mut m = parse_opts_map(&opts)?;
            if let Some(p) = position {
                m.insert("position".into(), Value::String(p));
            }
            if let Some(o) = opacity {
                m.insert("opacity".into(), json!(o));
            }
            if let Some(c) = color {
                m.insert("color".into(), Value::String(c));
            }
            if let Some(f) = format {
                m.insert("format".into(), Value::String(f));
            }
            if let Some(q) = quality {
                m.insert("quality".into(), Value::Number(q.into()));
            }
            let bytes = read_bytes(&input)?;
            let out =
                imaging::img_watermark(&bytes, &label, &Value::Object(m)).map_err(|e| e.0)?;
            write_bytes(&output, &out)?;
        }
        Commands::ImgPhash { input } => {
            let bytes = read_bytes(&input)?;
            let hash = imaging::img_phash(&bytes).map_err(|e| e.0)?;
            println!("{hash}");
        }
        Commands::ImgPhashDistance { hash_a, hash_b } => {
            let dist = imaging::img_phash_distance(&hash_a, &hash_b).map_err(|e| e.0)?;
            println!("{dist}");
        }
        Commands::QrSvg {
            payload,
            output,
            size,
            ec_level,
            fg,
            bg,
            margin,
            opts,
        } => {
            let mut m = parse_opts_map(&opts)?;
            if let Some(s) = size {
                m.insert("size".into(), Value::Number(s.into()));
            }
            if let Some(ec) = ec_level {
                m.insert("ec_level".into(), Value::String(ec));
            }
            if let Some(f) = fg {
                m.insert("fg".into(), Value::String(f));
            }
            if let Some(b) = bg {
                m.insert("bg".into(), Value::String(b));
            }
            if let Some(mg) = margin {
                m.insert("margin".into(), Value::Number(mg.into()));
            }
            let svg = codes::qr_svg(&payload, &Value::Object(m)).map_err(|e| e.0)?;
            if let Some(out) = output {
                write_bytes(&out, svg.as_bytes())?;
            } else {
                println!("{svg}");
            }
        }
        Commands::QrPng {
            payload,
            output,
            size,
            ec_level,
            fg,
            bg,
            margin,
            opts,
        } => {
            let mut m = parse_opts_map(&opts)?;
            if let Some(s) = size {
                m.insert("size".into(), Value::Number(s.into()));
            }
            if let Some(ec) = ec_level {
                m.insert("ec_level".into(), Value::String(ec));
            }
            if let Some(f) = fg {
                m.insert("fg".into(), Value::String(f));
            }
            if let Some(b) = bg {
                m.insert("bg".into(), Value::String(b));
            }
            if let Some(mg) = margin {
                m.insert("margin".into(), Value::Number(mg.into()));
            }
            let png = codes::qr_png(&payload, &Value::Object(m)).map_err(|e| e.0)?;
            write_bytes(&output, &png)?;
        }
        Commands::QrDecode { input } => {
            let bytes = read_bytes(&input)?;
            let res = codes::qr_decode(&bytes).map_err(|e| e.0)?;
            println!("{}", serde_json::to_string_pretty(&res).unwrap());
        }
        Commands::BarcodeSvg {
            code,
            symbology,
            output,
            height,
            module_width,
            margin,
            no_text,
            fg,
            bg,
            opts,
        } => {
            let mut m = parse_opts_map(&opts)?;
            if let Some(h) = height {
                m.insert("height".into(), Value::Number(h.into()));
            }
            if let Some(mw) = module_width {
                m.insert("module_width".into(), Value::Number(mw.into()));
            }
            if let Some(mg) = margin {
                m.insert("margin".into(), Value::Number(mg.into()));
            }
            if no_text {
                m.insert("show_text".into(), Value::Bool(false));
            }
            if let Some(f) = fg {
                m.insert("fg".into(), Value::String(f));
            }
            if let Some(b) = bg {
                m.insert("bg".into(), Value::String(b));
            }
            let svg = codes::barcode_svg(&code, &symbology, &Value::Object(m)).map_err(|e| e.0)?;
            if let Some(out) = output {
                write_bytes(&out, svg.as_bytes())?;
            } else {
                println!("{svg}");
            }
        }
        Commands::BarcodePng {
            code,
            output,
            symbology,
            height,
            module_width,
            margin,
            no_text,
            fg,
            bg,
            opts,
        } => {
            let mut m = parse_opts_map(&opts)?;
            if let Some(h) = height {
                m.insert("height".into(), Value::Number(h.into()));
            }
            if let Some(mw) = module_width {
                m.insert("module_width".into(), Value::Number(mw.into()));
            }
            if let Some(mg) = margin {
                m.insert("margin".into(), Value::Number(mg.into()));
            }
            if no_text {
                m.insert("show_text".into(), Value::Bool(false));
            }
            if let Some(f) = fg {
                m.insert("fg".into(), Value::String(f));
            }
            if let Some(b) = bg {
                m.insert("bg".into(), Value::String(b));
            }
            let png = codes::barcode_png(&code, &symbology, &Value::Object(m)).map_err(|e| e.0)?;
            write_bytes(&output, &png)?;
        }
        Commands::TwEinvoiceQr {
            invoice_no,
            roc_date,
            random_code,
            sales_amt,
            total_amt,
            buyer_ubn,
            seller_ubn,
            output,
            aes_cipher,
            size,
            ec_level,
            opts,
        } => {
            let mut m = parse_opts_map(&opts)?;
            if let Some(a) = aes_cipher {
                m.insert("aes_cipher".into(), Value::String(a));
            }
            if let Some(s) = size {
                m.insert("size".into(), Value::Number(s.into()));
            }
            if let Some(ec) = ec_level {
                m.insert("ec_level".into(), Value::String(ec));
            }
            let png = codes::tw_einvoice_qr_png(
                &invoice_no,
                &roc_date,
                &random_code,
                sales_amt,
                total_amt,
                &buyer_ubn,
                &seller_ubn,
                &Value::Object(m),
            )
            .map_err(|e| e.0)?;
            write_bytes(&output, &png)?;
        }
        Commands::TwqrPng {
            bank_code,
            account,
            amount,
            memo,
            output,
            size,
            ec_level,
            opts,
        } => {
            let mut m = parse_opts_map(&opts)?;
            if let Some(s) = size {
                m.insert("size".into(), Value::Number(s.into()));
            }
            if let Some(ec) = ec_level {
                m.insert("ec_level".into(), Value::String(ec));
            }
            let png = codes::twqr_png(
                &bank_code,
                &account,
                amount,
                memo.as_deref(),
                &Value::Object(m),
            )
            .map_err(|e| e.0)?;
            write_bytes(&output, &png)?;
        }
        Commands::Themes => {
            let list = themes::all_themes_json();
            println!("{}", serde_json::to_string_pretty(&list).unwrap());
        }
        Commands::Batch {
            op,
            input_dir,
            recursive,
            output_dir,
            jobs,
            continue_on_error,
            report_json,
            format,
            quality,
            max_width,
            max_height,
            label,
            position,
            opacity,
            color,
            opts,
        } => {
            let start = Instant::now();
            let needs_output = matches!(
                op,
                BatchOp::ImgStripExif | BatchOp::ImgResize | BatchOp::ImgWatermark
            );
            if needs_output && output_dir.is_none() {
                return Err("batch transform operations require -o / --output-dir".into());
            }
            if matches!(op, BatchOp::ImgResize) && (max_width.is_none() || max_height.is_none()) {
                return Err("batch img-resize requires --max-width and --max-height".into());
            }
            if matches!(op, BatchOp::ImgWatermark) && label.is_none() {
                return Err("batch img-watermark requires --label".into());
            }

            let mut m = parse_opts_map(&opts)?;
            if let Some(ref f) = format {
                m.insert("format".into(), Value::String(f.clone()));
            }
            if let Some(q) = quality {
                m.insert("quality".into(), Value::Number(q.into()));
            }
            if let Some(ref p) = position {
                m.insert("position".into(), Value::String(p.clone()));
            }
            if let Some(o) = opacity {
                m.insert("opacity".into(), json!(o));
            }
            if let Some(ref c) = color {
                m.insert("color".into(), Value::String(c.clone()));
            }
            let opts_val = Arc::new(Value::Object(m));

            let files = collect_images(&input_dir, recursive)?;
            let total = files.len();
            let workers = jobs
                .unwrap_or_else(|| {
                    std::thread::available_parallelism()
                        .map(|n| n.get())
                        .unwrap_or(4)
                })
                .clamp(1, 64);

            let queue = Arc::new(Mutex::new(files.into_iter()));
            let results = Arc::new(Mutex::new(Vec::<BatchItemResult>::with_capacity(total)));
            let abort_flag = Arc::new(Mutex::new(false));

            std::thread::scope(|s| {
                for _ in 0..workers {
                    let q = Arc::clone(&queue);
                    let res = Arc::clone(&results);
                    let abort = Arc::clone(&abort_flag);
                    let opts_ref = Arc::clone(&opts_val);
                    let in_root = &input_dir;
                    let out_root = output_dir.as_deref();
                    let fmt_ref = format.as_deref();
                    let lbl_ref = label.as_deref();

                    s.spawn(move || loop {
                        if !continue_on_error && *abort.lock().unwrap() {
                            break;
                        }
                        let next_path = { q.lock().unwrap().next() };
                        let Some(path) = next_path else { break };
                        let rel = path.strip_prefix(in_root).unwrap_or(&path);

                        let item = match read_bytes(&path) {
                            Err(e) => BatchItemResult {
                                input: path.display().to_string(),
                                output: None,
                                ok: false,
                                result: None,
                                error: Some(e),
                            },
                            Ok(bytes) => match op {
                                BatchOp::ImgInspect => match imaging::img_inspect(&bytes) {
                                    Ok(v) => BatchItemResult {
                                        input: path.display().to_string(),
                                        output: None,
                                        ok: true,
                                        result: Some(v),
                                        error: None,
                                    },
                                    Err(e) => BatchItemResult {
                                        input: path.display().to_string(),
                                        output: None,
                                        ok: false,
                                        result: None,
                                        error: Some(e.0),
                                    },
                                },
                                BatchOp::ImgPhash => match imaging::img_phash(&bytes) {
                                    Ok(h) => BatchItemResult {
                                        input: path.display().to_string(),
                                        output: None,
                                        ok: true,
                                        result: Some(json!({ "phash": h })),
                                        error: None,
                                    },
                                    Err(e) => BatchItemResult {
                                        input: path.display().to_string(),
                                        output: None,
                                        ok: false,
                                        result: None,
                                        error: Some(e.0),
                                    },
                                },
                                BatchOp::QrDecode => match codes::qr_decode(&bytes) {
                                    Ok(v) => BatchItemResult {
                                        input: path.display().to_string(),
                                        output: None,
                                        ok: true,
                                        result: Some(v),
                                        error: None,
                                    },
                                    Err(e) => BatchItemResult {
                                        input: path.display().to_string(),
                                        output: None,
                                        ok: false,
                                        result: None,
                                        error: Some(e.0),
                                    },
                                },
                                BatchOp::ImgStripExif => {
                                    let out_p = output_path_for(rel, out_root.unwrap(), fmt_ref);
                                    match imaging::img_strip_exif(&bytes, &opts_ref)
                                        .map_err(|e| e.0)
                                        .and_then(|out_bytes| {
                                            write_bytes(&out_p, &out_bytes).map(|_| out_bytes.len())
                                        }) {
                                        Ok(n) => BatchItemResult {
                                            input: path.display().to_string(),
                                            output: Some(out_p.display().to_string()),
                                            ok: true,
                                            result: Some(json!({ "output_bytes": n })),
                                            error: None,
                                        },
                                        Err(e) => BatchItemResult {
                                            input: path.display().to_string(),
                                            output: Some(out_p.display().to_string()),
                                            ok: false,
                                            result: None,
                                            error: Some(e),
                                        },
                                    }
                                }
                                BatchOp::ImgResize => {
                                    let out_p = output_path_for(rel, out_root.unwrap(), fmt_ref);
                                    match imaging::img_resize(
                                        &bytes,
                                        max_width.unwrap(),
                                        max_height.unwrap(),
                                        &opts_ref,
                                    )
                                    .map_err(|e| e.0)
                                    .and_then(|out_bytes| {
                                        write_bytes(&out_p, &out_bytes).map(|_| out_bytes.len())
                                    }) {
                                        Ok(n) => BatchItemResult {
                                            input: path.display().to_string(),
                                            output: Some(out_p.display().to_string()),
                                            ok: true,
                                            result: Some(json!({ "output_bytes": n })),
                                            error: None,
                                        },
                                        Err(e) => BatchItemResult {
                                            input: path.display().to_string(),
                                            output: Some(out_p.display().to_string()),
                                            ok: false,
                                            result: None,
                                            error: Some(e),
                                        },
                                    }
                                }
                                BatchOp::ImgWatermark => {
                                    let out_p = output_path_for(rel, out_root.unwrap(), fmt_ref);
                                    match imaging::img_watermark(
                                        &bytes,
                                        lbl_ref.unwrap(),
                                        &opts_ref,
                                    )
                                    .map_err(|e| e.0)
                                    .and_then(|out_bytes| {
                                        write_bytes(&out_p, &out_bytes).map(|_| out_bytes.len())
                                    }) {
                                        Ok(n) => BatchItemResult {
                                            input: path.display().to_string(),
                                            output: Some(out_p.display().to_string()),
                                            ok: true,
                                            result: Some(json!({ "output_bytes": n })),
                                            error: None,
                                        },
                                        Err(e) => BatchItemResult {
                                            input: path.display().to_string(),
                                            output: Some(out_p.display().to_string()),
                                            ok: false,
                                            result: None,
                                            error: Some(e),
                                        },
                                    }
                                }
                            },
                        };

                        if !item.ok && !continue_on_error {
                            *abort.lock().unwrap() = true;
                        }
                        res.lock().unwrap().push(item);
                    });
                }
            });

            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            let mut items = Arc::try_unwrap(results).unwrap().into_inner().unwrap();
            items.sort_by(|a, b| a.input.cmp(&b.input));
            let succeeded = items.iter().filter(|i| i.ok).count();
            let failed = items.len() - succeeded;

            let summary = json!({
                "total": total,
                "succeeded": succeeded,
                "failed": failed,
                "jobs": workers,
                "elapsed_ms": (elapsed_ms * 100.0).round() / 100.0,
                "items": items,
            });

            if let Some(report_path) = report_json {
                let text = serde_json::to_string_pretty(&summary).unwrap();
                write_bytes(&report_path, text.as_bytes())?;
            }
            println!(
                "batch complete: total={total} succeeded={succeeded} failed={failed} jobs={workers} elapsed_ms={:.2}",
                elapsed_ms
            );
            if failed > 0 && !continue_on_error {
                return Err(format!("batch aborted with {failed} failure(s)"));
            }
        }
    }
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("baseniao error: {err}");
        process::exit(1);
    }
}
