# baseniao CLI Guide (v0.2.0)

`baseniao` (八色鳥) is a standalone pure-Rust command-line tool that shares 100% of its core engine (`baseniao-core`) with the PostgreSQL 19 `baseniao` extension. It requires no PostgreSQL server, no ImageMagick, no ExifTool, and no system fonts.

## 1. Download & Setup (macOS / Linux)

Download the pre-built archive for your platform from the [v0.2.0 Release page](https://github.com/bunko666-cloud/baseniao/releases/tag/v0.2.0):

- **Apple Silicon Mac (M1/M2/M3/M4)**: `baseniao-v0.2.0-macos-arm64.tar.gz`
- **Intel Mac**: `baseniao-v0.2.0-macos-x86_64.tar.gz`
- **Linux x86_64**: `baseniao-v0.2.0-linux-x86_64.tar.gz`

Extract the archive and verify the checksum:

```bash
tar -xzf baseniao-v0.2.0-macos-arm64.tar.gz
```

### macOS Gatekeeper (First-Run Quarantine Removal)

On macOS, clear the quarantine attribute once before running the binary:

```bash
xattr -d com.apple.quarantine ./baseniao
./baseniao --version
```

Optionally move it into your `PATH`:

```bash
sudo mv ./baseniao /usr/local/bin/baseniao
```

---

## 2. Image Privacy, Resize, Watermark & Perceptual Hash

### Inspect EXIF / GPS / Format / SHA-256

```bash
baseniao img-inspect photo.jpg
```

### Strip All EXIF, GPS, XMP & IPTC Metadata (Single File)

```bash
baseniao img-strip-exif photo.jpg -o clean.jpg --format jpeg --quality 85
```

Convert to lossless WebP while stripping metadata:

```bash
baseniao img-strip-exif photo.jpg -o clean.webp --format webp
```

### Aspect-Ratio-Preserving Resize / Thumbnail (Strips EXIF)

```bash
baseniao img-resize photo.jpg -o thumb.png --max-width 800 --max-height 800 --format png
```

### Semi-Transparent Text Watermark (Embedded DejaVu Sans)

```bash
baseniao img-watermark photo.jpg -o marked.png \
  --label "CONFIDENTIAL" \
  --position diagonal \
  --opacity 0.35 \
  --color "#ffffff"
```

Supported `--position` values: `diagonal`, `bottom_right`, `center`.

### 64-Bit Perceptual Hash (pHash) & Hamming Distance

```bash
H1=$(baseniao img-phash photo_a.jpg)
H2=$(baseniao img-phash photo_b.jpg)
baseniao img-phash-distance "$H1" "$H2"
```

- `0`: visually identical
- `1..6`: resized or recompressed duplicate
- `>= 12`: distinct images

---

## 3. Multi-Core Directory Batch Processing (`batch`)

Strip EXIF/GPS across an entire photo directory and all nested subdirectories while preserving folder structure and leaving originals untouched:

```bash
baseniao batch img-strip-exif ./raw_photos -r -o ./clean_photos \
  -j 4 --report-json ./batch_report.json
```

Batch resize + convert to WebP:

```bash
baseniao batch img-resize ./raw_photos -r -o ./thumbs \
  --max-width 1024 --max-height 1024 --format webp -j 4
```

Batch watermark an entire folder:

```bash
baseniao batch img-watermark ./raw_photos -r -o ./watermarked \
  --label "DRAFT 2026" --position bottom_right --opacity 0.45 -j 4
```

Batch inspect or compute pHash / decode QR codes into a JSON report:

```bash
baseniao batch img-inspect ./raw_photos -r --report-json ./exif_audit.json
baseniao batch img-phash ./raw_photos -r --report-json ./phashes.json
baseniao batch qr-decode ./scanned_qrs -r --report-json ./decoded_qrs.json
```

---

## 4. QR Codes, 1D Barcodes, Taiwan E-Invoice & TWQR

### Generate QR Code (PNG / SVG) & Decode

```bash
baseniao qr-png "https://bunko666-cloud.github.io/baseniao/" -o qr.png --size 280 --ec-level M
baseniao qr-svg "https://bunko666-cloud.github.io/baseniao/" -o qr.svg --size 280 --ec-level M
baseniao qr-decode qr.png
```

### Generate 1D Barcodes (Code 128 & EAN-13)

```bash
baseniao barcode-png "BASENIAO-020" --symbology code128 -o code128.png
baseniao barcode-png "471008841201" --symbology ean13 -o ean13.png
```

EAN-13 accepts 12 digits (auto-appends the check digit) or 13 digits (validates the check digit).

### Generate Taiwan MOF E-Invoice Left QR (統一發票左 QR)

```bash
baseniao tw-einvoice-qr \
  --invoice-no AB12345678 \
  --roc-date 1151220 \
  --random-code 4321 \
  --sales-amt 1000 \
  --total-amt 1050 \
  --buyer-ubn 00000000 \
  --seller-ubn 12345678 \
  -o einvoice_left_qr.png --size 300
```

### Generate Taiwan TWQR Payment QR (TWQRP://)

```bash
baseniao twqr-png \
  --bank-code 004 \
  --account 001234567890 \
  --amount 500 \
  --memo "Coffee" \
  -o twqr_payment.png --size 300
```

Both Taiwan E-Invoice QR and TWQR PNGs round-trip cleanly through `baseniao qr-decode`.
