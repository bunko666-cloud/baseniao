BEGIN;
SET LOCAL statement_timeout = '60s';
SET LOCAL temp_file_limit = '256MB';

CREATE EXTENSION IF NOT EXISTS baseniao VERSION '0.2.0';

-- 1. pg_proc audit: all 29 functions IMMUTABLE + PARALLEL SAFE
DO $$
DECLARE
    total_cnt int;
    pure_cnt  int;
BEGIN
    SELECT count(*),
           count(*) FILTER (WHERE provolatile = 'i' AND proparallel = 's')
      INTO total_cnt, pure_cnt
      FROM pg_proc
     WHERE proname LIKE 'baseniao_%';

    IF total_cnt <> 29 OR pure_cnt <> 29 THEN
        RAISE EXCEPTION 'pg_proc audit failed: total=%, pure=%', total_cnt, pure_cnt;
    END IF;
    RAISE NOTICE '01 pg_proc audit PASSED: %/% functions IMMUTABLE + PARALLEL SAFE', pure_cnt, total_cnt;
END $$;

-- 2. Group E: Image EXIF/GPS inspect, strip, resize, watermark, pHash
DO $$
DECLARE
    raw_jpg      bytea := pg_read_binary_file('/workspace/2026/12/20/baseniao_v020/tmp/sample_with_exif.jpg');
    distinct_png bytea := pg_read_binary_file('/workspace/2026/12/20/baseniao_v020/tmp/sample_distinct.png');
    info_before  jsonb;
    stripped_jpg bytea;
    stripped_wp  bytea;
    info_after   jsonb;
    resized_png  bytea;
    info_resized jsonb;
    wm_png       bytea;
    h_orig       text;
    h_stripped   text;
    h_resized    text;
    h_distinct   text;
    d_same       int;
    d_recomp     int;
    d_resize     int;
    d_distinct   int;
BEGIN
    info_before := baseniao_img_inspect(raw_jpg);
    IF (info_before->>'format') <> 'jpeg'
       OR (info_before->>'width')::int <> 640
       OR (info_before->>'height')::int <> 400
       OR (info_before->>'has_exif')::boolean IS NOT TRUE
       OR (info_before->>'has_gps')::boolean IS NOT TRUE
       OR (info_before->>'exif_tag_count')::int < 4 THEN
        RAISE EXCEPTION 'img_inspect before failed: %', info_before;
    END IF;
    RAISE NOTICE '02 img_inspect BEFORE PASSED: format=%, %x%, has_exif=%, exif_tags=%, has_gps=%',
        info_before->>'format', info_before->>'width', info_before->>'height',
        info_before->>'has_exif', info_before->>'exif_tag_count', info_before->>'has_gps';

    stripped_jpg := baseniao_img_strip_exif(raw_jpg, '{"format":"jpeg","quality":85}'::jsonb);
    info_after := baseniao_img_inspect(stripped_jpg);
    IF (info_after->>'has_exif')::boolean IS NOT FALSE
       OR (info_after->>'has_gps')::boolean IS NOT FALSE
       OR (info_after->>'exif_tag_count')::int <> 0 THEN
        RAISE EXCEPTION 'img_strip_exif failed: %', info_after;
    END IF;
    RAISE NOTICE '03 img_strip_exif AFTER PASSED: format=%, bytes=%->%, has_exif=%, exif_tags=%, has_gps=%',
        info_after->>'format', info_before->>'byte_len', info_after->>'byte_len',
        info_after->>'has_exif', info_after->>'exif_tag_count', info_after->>'has_gps';

    stripped_wp := baseniao_img_strip_exif(raw_jpg, '{"format":"webp"}'::jsonb);
    IF (baseniao_img_inspect(stripped_wp)->>'format') <> 'webp' THEN
        RAISE EXCEPTION 'webp conversion failed';
    END IF;

    resized_png := baseniao_img_resize(raw_jpg, 320, 320, '{"format":"png"}'::jsonb);
    info_resized := baseniao_img_inspect(resized_png);
    IF (info_resized->>'width')::int <> 320 OR (info_resized->>'height')::int <> 200
       OR (info_resized->>'has_exif')::boolean IS NOT FALSE THEN
        RAISE EXCEPTION 'img_resize failed: %', info_resized;
    END IF;
    RAISE NOTICE '04 img_resize PASSED: 640x400 -> %x%, has_exif=%',
        info_resized->>'width', info_resized->>'height', info_resized->>'has_exif';

    wm_png := baseniao_img_watermark(raw_jpg, 'BASENIAO v0.2.0', '{"position":"diagonal","opacity":0.35,"color":"#ffffff","format":"png"}'::jsonb);
    IF (baseniao_img_inspect(wm_png)->>'width')::int <> 640
       OR (baseniao_img_inspect(wm_png)->>'has_exif')::boolean IS NOT FALSE THEN
        RAISE EXCEPTION 'img_watermark failed';
    END IF;
    RAISE NOTICE '05 img_watermark PASSED: png_bytes=%', octet_length(wm_png);

    h_orig     := baseniao_img_phash(raw_jpg);
    h_stripped := baseniao_img_phash(stripped_jpg);
    h_resized  := baseniao_img_phash(resized_png);
    h_distinct := baseniao_img_phash(distinct_png);

    d_same     := baseniao_img_phash_distance(h_orig, h_orig);
    d_recomp   := baseniao_img_phash_distance(h_orig, h_stripped);
    d_resize   := baseniao_img_phash_distance(h_orig, h_resized);
    d_distinct := baseniao_img_phash_distance(h_orig, h_distinct);

    IF d_same <> 0 OR d_recomp > 4 OR d_resize > 4 OR d_distinct < 10 THEN
        RAISE EXCEPTION 'pHash distances out of bounds: same=%, recomp=%, resize=%, distinct=%',
            d_same, d_recomp, d_resize, d_distinct;
    END IF;
    RAISE NOTICE '06 img_phash PASSED: orig=% same=% recomp=% resize=% distinct=%',
        h_orig, d_same, d_recomp, d_resize, d_distinct;
END $$;

-- 3. Group F: QR SVG/PNG/Decode, Code128, EAN-13, Taiwan E-Invoice QR, TWQR
DO $$
DECLARE
    qr_s    text;
    qr_p    bytea;
    dec     jsonb;
    c128_s  text;
    c128_p  bytea;
    ean_p   bytea;
    einv_p  bytea;
    einv_d  jsonb;
    twqr_p  bytea;
    twqr_d  jsonb;
    twqr_n  bytea;
BEGIN
    qr_s := baseniao_qr_svg('https://bunko666-cloud.github.io/baseniao/', '{"size":256,"ec_level":"M"}'::jsonb);
    IF left(qr_s, 5) <> '<svg ' THEN
        RAISE EXCEPTION 'qr_svg invalid';
    END IF;

    qr_p := baseniao_qr_png('https://bunko666-cloud.github.io/baseniao/', '{"size":256,"ec_level":"M"}'::jsonb);
    dec := baseniao_qr_decode(qr_p);
    IF (dec->>'count')::int <> 1
       OR (dec->'items'->0->>'payload') <> 'https://bunko666-cloud.github.io/baseniao/'
       OR (dec->'items'->0->>'ec_level') <> 'M' THEN
        RAISE EXCEPTION 'qr_png -> qr_decode roundtrip failed: %', dec;
    END IF;
    RAISE NOTICE '07 qr_png -> qr_decode PASSED: version=%, ec=%, payload=%',
        dec->'items'->0->>'version', dec->'items'->0->>'ec_level', dec->'items'->0->>'payload';

    c128_s := baseniao_barcode_svg('BASENIAO-020', 'code128', '{}'::jsonb);
    c128_p := baseniao_barcode_png('BASENIAO-020', 'code128', '{}'::jsonb);
    ean_p  := baseniao_barcode_png('471008841201', 'ean13', '{}'::jsonb);
    IF left(c128_s, 5) <> '<svg ' OR octet_length(c128_p) < 500 OR octet_length(ean_p) < 500 THEN
        RAISE EXCEPTION 'barcode generation failed';
    END IF;
    RAISE NOTICE '08 barcodes PASSED: code128_png=% bytes, ean13_png=% bytes',
        octet_length(c128_p), octet_length(ean_p);

    einv_p := baseniao_tw_einvoice_qr_png(
        'AB12345678', '1151220', '4321', 1000, 1050, '00000000', '12345678',
        '{"size":300,"items":[{"name":"TaipeiOolong","qty":2,"price":525}]}'::jsonb
    );
    einv_d := baseniao_qr_decode(einv_p);
    IF (einv_d->>'count')::int <> 1
       OR left(einv_d->'items'->0->>'payload', 77) <> 'AB1234567811512204321000003e80000041a0000000012345678000000000000000000000000' THEN
        RAISE EXCEPTION 'tw_einvoice_qr_png roundtrip failed: %', einv_d;
    END IF;
    RAISE NOTICE '09 tw_einvoice_qr_png -> qr_decode PASSED: payload_len=%',
        length(einv_d->'items'->0->>'payload');

    twqr_p := baseniao_twqr_png('004', '001234567890', 500, 'Coffee', '{"size":300}'::jsonb);
    twqr_d := baseniao_qr_decode(twqr_p);
    IF (twqr_d->>'count')::int <> 1
       OR (twqr_d->'items'->0->>'payload') NOT LIKE 'TWQRP://%D5=004&D6=0000001234567890&D10=901&D1=50000&D9=Coffee' THEN
        RAISE EXCEPTION 'twqr_png roundtrip failed: %', twqr_d;
    END IF;
    twqr_n := baseniao_twqr_png('822', '123456789012');
    IF (baseniao_qr_decode(twqr_n)->>'count')::int <> 1 THEN
        RAISE EXCEPTION 'twqr_png default NULL args failed';
    END IF;
    RAISE NOTICE '10 twqr_png -> qr_decode PASSED: payload=%', twqr_d->'items'->0->>'payload';
END $$;

-- 4. SQLSTATE 22023 error handling on unknown opts & invalid arguments
DO $$
DECLARE
    caught int := 0;
BEGIN
    BEGIN
        PERFORM baseniao_img_strip_exif(pg_read_binary_file('/workspace/2026/12/20/baseniao_v020/tmp/sample_with_exif.jpg'), '{"bad_opt":1}'::jsonb);
    EXCEPTION WHEN invalid_parameter_value THEN
        caught := caught + 1;
    END;

    BEGIN
        PERFORM baseniao_qr_png('test', '{"typo_key":true}'::jsonb);
    EXCEPTION WHEN invalid_parameter_value THEN
        caught := caught + 1;
    END;

    BEGIN
        PERFORM baseniao_barcode_svg('4006381333930', 'ean13');
    EXCEPTION WHEN invalid_parameter_value THEN
        caught := caught + 1;
    END;

    BEGIN
        PERFORM baseniao_tw_einvoice_qr_png('BAD', '1151220', '1234', 100, 105, '00000000', '12345678');
    EXCEPTION WHEN invalid_parameter_value THEN
        caught := caught + 1;
    END;

    IF caught <> 4 THEN
        RAISE EXCEPTION 'SQLSTATE 22023 check failed: caught=%/4', caught;
    END IF;
    RAISE NOTICE '11 SQLSTATE 22023 validation PASSED (4/4)';
END $$;

-- 5. Export SHA-256 checksums for CLI bit-identity verification
CREATE TEMP TABLE pg_hashes AS
SELECT 'img_strip_exif_jpg' AS op,
       encode(sha256(baseniao_img_strip_exif(pg_read_binary_file('/workspace/2026/12/20/baseniao_v020/tmp/sample_with_exif.jpg'), '{"format":"jpeg","quality":85}'::jsonb)), 'hex') AS sha256
UNION ALL
SELECT 'img_resize_320',
       encode(sha256(baseniao_img_resize(pg_read_binary_file('/workspace/2026/12/20/baseniao_v020/tmp/sample_with_exif.jpg'), 320, 320, '{"format":"png"}'::jsonb)), 'hex')
UNION ALL
SELECT 'img_watermark_diag',
       encode(sha256(baseniao_img_watermark(pg_read_binary_file('/workspace/2026/12/20/baseniao_v020/tmp/sample_with_exif.jpg'), 'BASENIAO v0.2.0', '{"position":"diagonal","opacity":0.35,"color":"#ffffff","format":"png"}'::jsonb)), 'hex')
UNION ALL
SELECT 'qr_png',
       encode(sha256(baseniao_qr_png('https://bunko666-cloud.github.io/baseniao/', '{"size":280,"ec_level":"M"}'::jsonb)), 'hex')
UNION ALL
SELECT 'barcode_code128',
       encode(sha256(baseniao_barcode_png('BASENIAO-020', 'code128', '{}'::jsonb)), 'hex')
UNION ALL
SELECT 'barcode_ean13',
       encode(sha256(baseniao_barcode_png('471008841201', 'ean13', '{}'::jsonb)), 'hex')
UNION ALL
SELECT 'tw_einvoice_qr',
       encode(sha256(baseniao_tw_einvoice_qr_png('AB12345678','1151220','4321',1000,1050,'00000000','12345678','{"size":300}'::jsonb)), 'hex')
UNION ALL
SELECT 'twqr_png',
       encode(sha256(baseniao_twqr_png('004','001234567890',500,'Coffee','{"size":300}'::jsonb)), 'hex');

SELECT op, sha256 FROM pg_hashes ORDER BY op;

-- 6. Parallel Query benchmark: 1,000 rows (4 workers vs 0 workers)
DROP TABLE IF EXISTS qr_bench;
CREATE UNLOGGED TABLE qr_bench AS
SELECT g AS id, 'https://bunko666-cloud.github.io/baseniao/item/' || g AS url
FROM generate_series(1, 1000) AS g;
ANALYZE qr_bench;

SET LOCAL parallel_tuple_cost = 0;
SET LOCAL parallel_setup_cost = 0;
SET LOCAL min_parallel_table_scan_size = 0;

SET LOCAL max_parallel_workers_per_gather = 4;
EXPLAIN (ANALYZE, BUFFERS)
SELECT sum(octet_length(baseniao_qr_png(url, '{"size":180,"ec_level":"M"}'::jsonb))) FROM qr_bench;

SET LOCAL max_parallel_workers_per_gather = 0;
EXPLAIN (ANALYZE, BUFFERS)
SELECT sum(octet_length(baseniao_qr_png(url, '{"size":180,"ec_level":"M"}'::jsonb))) FROM qr_bench;

DROP TABLE qr_bench;
COMMIT;
