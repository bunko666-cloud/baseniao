-- Upgrade baseniao from 0.1.0 to 0.2.0: add Group E (6 image privacy/pHash) + Group F (7 QR/barcode/TWQR/e-invoice) functions.
/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:245
-- baseniao::baseniao_barcode_png
CREATE  FUNCTION "baseniao_barcode_png"(
	"code" TEXT, /* & str */
	"symbology" TEXT DEFAULT 'code128', /* & str */
	"opts" jsonb DEFAULT '{}'::jsonb /* JsonB */
) RETURNS bytea /* Vec < u8 > */
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_barcode_png_wrapper';
/* </end connected objects> */

/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:236
-- baseniao::baseniao_barcode_svg
CREATE  FUNCTION "baseniao_barcode_svg"(
	"code" TEXT, /* & str */
	"symbology" TEXT DEFAULT 'code128', /* & str */
	"opts" jsonb DEFAULT '{}'::jsonb /* JsonB */
) RETURNS TEXT /* String */
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_barcode_svg_wrapper';
/* </end connected objects> */

/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:169
-- baseniao::baseniao_img_inspect
CREATE  FUNCTION "baseniao_img_inspect"(
	"img" bytea /* Vec < u8 > */
) RETURNS jsonb /* JsonB */
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_img_inspect_wrapper';
/* </end connected objects> */

/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:201
-- baseniao::baseniao_img_phash
CREATE  FUNCTION "baseniao_img_phash"(
	"img" bytea /* Vec < u8 > */
) RETURNS TEXT /* String */
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_img_phash_wrapper';
/* </end connected objects> */

/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:206
-- baseniao::baseniao_img_phash_distance
CREATE  FUNCTION "baseniao_img_phash_distance"(
	"hash_a" TEXT, /* & str */
	"hash_b" TEXT /* & str */
) RETURNS INT /* i32 */
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_img_phash_distance_wrapper';
/* </end connected objects> */

/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:182
-- baseniao::baseniao_img_resize
CREATE  FUNCTION "baseniao_img_resize"(
	"img" bytea, /* Vec < u8 > */
	"max_width" INT, /* i32 */
	"max_height" INT, /* i32 */
	"opts" jsonb DEFAULT '{}'::jsonb /* JsonB */
) RETURNS bytea /* Vec < u8 > */
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_img_resize_wrapper';
/* </end connected objects> */

/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:174
-- baseniao::baseniao_img_strip_exif
CREATE  FUNCTION "baseniao_img_strip_exif"(
	"img" bytea, /* Vec < u8 > */
	"opts" jsonb DEFAULT '{}'::jsonb /* JsonB */
) RETURNS bytea /* Vec < u8 > */
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_img_strip_exif_wrapper';
/* </end connected objects> */

/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:192
-- baseniao::baseniao_img_watermark
CREATE  FUNCTION "baseniao_img_watermark"(
	"img" bytea, /* Vec < u8 > */
	"label" TEXT, /* & str */
	"opts" jsonb DEFAULT '{}'::jsonb /* JsonB */
) RETURNS bytea /* Vec < u8 > */
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_img_watermark_wrapper';
/* </end connected objects> */

/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:231
-- baseniao::baseniao_qr_decode
CREATE  FUNCTION "baseniao_qr_decode"(
	"img" bytea /* Vec < u8 > */
) RETURNS jsonb /* JsonB */
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_qr_decode_wrapper';
/* </end connected objects> */

/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:223
-- baseniao::baseniao_qr_png
CREATE  FUNCTION "baseniao_qr_png"(
	"payload" TEXT, /* & str */
	"opts" jsonb DEFAULT '{}'::jsonb /* JsonB */
) RETURNS bytea /* Vec < u8 > */
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_qr_png_wrapper';
/* </end connected objects> */

/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:215
-- baseniao::baseniao_qr_svg
CREATE  FUNCTION "baseniao_qr_svg"(
	"payload" TEXT, /* & str */
	"opts" jsonb DEFAULT '{}'::jsonb /* JsonB */
) RETURNS TEXT /* String */
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_qr_svg_wrapper';
/* </end connected objects> */

/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:254
-- baseniao::baseniao_tw_einvoice_qr_png
CREATE  FUNCTION "baseniao_tw_einvoice_qr_png"(
	"invoice_no" TEXT, /* & str */
	"roc_date" TEXT, /* & str */
	"random_code" TEXT, /* & str */
	"sales_amt" INT, /* i32 */
	"total_amt" INT, /* i32 */
	"buyer_ubn" TEXT, /* & str */
	"seller_ubn" TEXT, /* & str */
	"opts" jsonb DEFAULT '{}'::jsonb /* JsonB */
) RETURNS bytea /* Vec < u8 > */
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_tw_einvoice_qr_png_wrapper';
/* </end connected objects> */

/* <begin connected objects> */
-- crates/baseniao-pg/src/lib.rs:278
-- baseniao::baseniao_twqr_png
CREATE  FUNCTION "baseniao_twqr_png"(
	"bank_code" TEXT, /* & str */
	"account" TEXT, /* & str */
	"amount" INT DEFAULT NULL, /* Option < i32 > */
	"memo" TEXT DEFAULT NULL, /* Option < & str > */
	"opts" jsonb DEFAULT '{}'::jsonb /* JsonB */
) RETURNS bytea /* Vec < u8 > */
IMMUTABLE PARALLEL SAFE
LANGUAGE c /* Rust */
AS 'MODULE_PATHNAME', 'baseniao_twqr_png_wrapper';
/* </end connected objects> */

