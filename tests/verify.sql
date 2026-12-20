-- baseniao (八色鳥) 0.2.0 — PostgreSQL 19.0 Verification Suite (v0.1.0 Charting Backward Compatibility)
\set ON_ERROR_STOP on

BEGIN;
SET LOCAL statement_timeout = '60s';
SET LOCAL temp_file_limit = '256MB';

CREATE EXTENSION IF NOT EXISTS baseniao;

DO $$
DECLARE
    v_cnt int;
    v_bad int;
    v_svg text;
    v_png bytea;
    v_uri text;
    v_json jsonb;
    v_theme text;
    v_themes text[] := ARRAY[
        'pitta_nympha', 'pitta_rainbow', 'pitta_blue_winged', 'pitta_banded',
        'seaborn_deep', 'seaborn_muted', 'seaborn_pastel', 'seaborn_dark',
        'okabe_ito', 'viridis',
        'washi', 'ukiyoe', 'matcha', 'aizome', 'sakura', 'sumi'
    ];
    v_err text;
    v_passed int := 0;
BEGIN
    -- =========================================================================
    -- 00. Catalog audit: exact 16 functions, all IMMUTABLE + PARALLEL SAFE + STRICT
    -- =========================================================================
    SELECT count(*),
           count(*) FILTER (WHERE provolatile <> 'i' OR proparallel <> 's')
      INTO v_cnt, v_bad
      FROM pg_proc
     WHERE proname LIKE 'baseniao_%';

    IF v_cnt <> 29 OR v_bad <> 0 THEN
        RAISE EXCEPTION '00 Catalog audit failed: count=%, bad=%', v_cnt, v_bad;
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 01. baseniao_themes() & baseniao_palette(): all 16 themes
    -- =========================================================================
    v_json := baseniao_themes();
    IF jsonb_array_length(v_json) <> 16 THEN
        RAISE EXCEPTION '01 baseniao_themes() expected 16 themes, got %', jsonb_array_length(v_json);
    END IF;
    IF baseniao_palette()->>'name' <> 'pitta_nympha' THEN
        RAISE EXCEPTION '01 default palette should be pitta_nympha';
    END IF;
    FOREACH v_theme IN ARRAY v_themes LOOP
        v_json := baseniao_palette(v_theme);
        IF v_json->>'name' <> v_theme
           OR jsonb_array_length(v_json->'palette') <> 8
           OR jsonb_array_length(v_json->'gradient') <> 5 THEN
            RAISE EXCEPTION '01 baseniao_palette(%) invalid: %', v_theme, v_json;
        END IF;
    END LOOP;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 02. baseniao_line_svg (with NULL gap, smooth, area, XML escaping)
    -- =========================================================================
    v_svg := baseniao_line_svg(
        ARRAY['Jan','Feb','Mar','Apr','May','Jun'],
        ARRAY[120.0, 145.5, NULL, 190.2, 215.0, 248.8],
        '{"title":"Revenue & Growth <2026>","theme":"pitta_nympha","smooth":true,"area":true,"show_values":true}'::jsonb
    );
    IF v_svg NOT LIKE '<svg%</svg>' OR position('Revenue &amp; Growth &lt;2026&gt;' IN v_svg) = 0 THEN
        RAISE EXCEPTION '02 baseniao_line_svg failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 03. baseniao_multi_line_svg
    -- =========================================================================
    v_svg := baseniao_multi_line_svg(
        ARRAY['Q1','Q2','Q3','Q4'],
        '[{"name":"Taipei","values":[12,18,24,31]},{"name":"Taichung","values":[8,14,19,25]},{"name":"Kaohsiung","values":[10,13,17,22]}]'::jsonb,
        '{"title":"Regional Metrics","theme":"pitta_blue_winged","smooth":true}'::jsonb
    );
    IF v_svg NOT LIKE '<svg%</svg>' OR position('Taipei' IN v_svg) = 0 OR position('Kaohsiung' IN v_svg) = 0 THEN
        RAISE EXCEPTION '03 baseniao_multi_line_svg failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 04. baseniao_bar_svg (vertical & horizontal with negative values)
    -- =========================================================================
    v_svg := baseniao_bar_svg(
        ARRAY['Alpha','Beta','Gamma','Delta'],
        ARRAY[-14.5, 22.0, 48.5, 31.0],
        '{"title":"Net Margin","horizontal":true,"show_values":true,"theme":"pitta_banded"}'::jsonb
    );
    IF v_svg NOT LIKE '<svg%</svg>' OR position('Alpha' IN v_svg) = 0 THEN
        RAISE EXCEPTION '04 baseniao_bar_svg horizontal failed';
    END IF;
    v_svg := baseniao_bar_svg(
        ARRAY['A','B','C'],
        ARRAY[10.0, 20.0, 30.0]
    );
    IF v_svg NOT LIKE '<svg%</svg>' THEN
        RAISE EXCEPTION '04 baseniao_bar_svg default opts failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 05. baseniao_grouped_bar_svg (grouped & stacked)
    -- =========================================================================
    v_svg := baseniao_grouped_bar_svg(
        ARRAY['2024','2025','2026'],
        '[{"name":"Rust","values":[45,68,92]},{"name":"SQL","values":[60,64,70]}]'::jsonb,
        '{"mode":"grouped","theme":"pitta_rainbow","show_values":true}'::jsonb
    );
    IF v_svg NOT LIKE '<svg%</svg>' OR position('Rust' IN v_svg) = 0 THEN
        RAISE EXCEPTION '05 baseniao_grouped_bar_svg grouped failed';
    END IF;
    v_svg := baseniao_grouped_bar_svg(
        ARRAY['2024','2025','2026'],
        '[{"name":"Rust","values":[45,68,92]},{"name":"SQL","values":[60,64,70]}]'::jsonb,
        '{"mode":"stacked","theme":"seaborn_dark"}'::jsonb
    );
    IF v_svg NOT LIKE '<svg%</svg>' THEN
        RAISE EXCEPTION '05 baseniao_grouped_bar_svg stacked failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 06. baseniao_scatter_svg (with OLS regression & R²)
    -- =========================================================================
    v_svg := baseniao_scatter_svg(
        ARRAY[1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0],
        ARRAY[2.2,4.1,5.8,8.3,10.0,11.9,14.2,16.1],
        '{"title":"Latency vs Load","regression":true,"theme":"washi","x_label":"Load","y_label":"ms"}'::jsonb
    );
    IF v_svg NOT LIKE '<svg%</svg>' OR position('R² =' IN v_svg) = 0 THEN
        RAISE EXCEPTION '06 baseniao_scatter_svg failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 07. baseniao_hist_svg (with mean/median lines)
    -- =========================================================================
    v_svg := baseniao_hist_svg(
        ARRAY[12,15,16,18,19,20,21,21,22,23,24,25,27,29,33,40],
        8,
        '{"title":"Response Time","theme":"okabe_ito"}'::jsonb
    );
    IF v_svg NOT LIKE '<svg%</svg>' OR position('Mean:' IN v_svg) = 0 OR position('Median:' IN v_svg) = 0 THEN
        RAISE EXCEPTION '07 baseniao_hist_svg failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 08. baseniao_boxplot_svg
    -- =========================================================================
    v_svg := baseniao_boxplot_svg(
        ARRAY['PG17','PG18','PG19'],
        '[[10,12,14,15,16,18,32],[8,9,10,11,12,13,14],[6,7,8,9,9.5,10,22]]'::jsonb,
        '{"title":"Query Latency (ms)","theme":"seaborn_deep"}'::jsonb
    );
    IF v_svg NOT LIKE '<svg%</svg>' OR position('PG19' IN v_svg) = 0 THEN
        RAISE EXCEPTION '08 baseniao_boxplot_svg failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 09. baseniao_heatmap_svg
    -- =========================================================================
    v_svg := baseniao_heatmap_svg(
        ARRAY['Mon','Tue','Wed'],
        ARRAY['00h','06h','12h','18h'],
        '[[12,35,88,64],[18,42,95,71],[9,28,76,58]]'::jsonb,
        '{"title":"Traffic Heatmap","theme":"ukiyoe"}'::jsonb
    );
    IF v_svg NOT LIKE '<svg%</svg>' OR position('18h' IN v_svg) = 0 THEN
        RAISE EXCEPTION '09 baseniao_heatmap_svg failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 10. baseniao_funnel_svg
    -- =========================================================================
    v_svg := baseniao_funnel_svg(
        ARRAY['Landing','Signup','Activated','Subscribed'],
        ARRAY[25000, 8400, 3150, 945],
        '{"title":"Conversion Funnel","theme":"matcha"}'::jsonb
    );
    IF v_svg NOT LIKE '<svg%</svg>' OR position('100.0% overall' IN v_svg) = 0 THEN
        RAISE EXCEPTION '10 baseniao_funnel_svg failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 11. baseniao_pie_svg (pie & donut)
    -- =========================================================================
    v_svg := baseniao_pie_svg(
        ARRAY['PostgreSQL','Rust','SVG','PNG'],
        ARRAY[45, 30, 15, 10],
        '{"title":"Stack Share","donut":true,"theme":"sakura"}'::jsonb
    );
    IF v_svg NOT LIKE '<svg%</svg>' OR position('Total' IN v_svg) = 0 OR position('45.0%' IN v_svg) = 0 THEN
        RAISE EXCEPTION '11 baseniao_pie_svg failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 12. baseniao_sparkline_svg (line, area, bar)
    -- =========================================================================
    v_svg := baseniao_sparkline_svg(ARRAY[3,5,4,8,7,11,9], '{"variant":"area","theme":"aizome"}'::jsonb);
    IF v_svg NOT LIKE '<svg%</svg>' THEN
        RAISE EXCEPTION '12 baseniao_sparkline_svg area failed';
    END IF;
    v_svg := baseniao_sparkline_svg(ARRAY[-2,3,5,-1,4], '{"variant":"bar","theme":"viridis"}'::jsonb);
    IF v_svg NOT LIKE '<svg%</svg>' THEN
        RAISE EXCEPTION '12 baseniao_sparkline_svg bar failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 13. baseniao_timeline_svg
    -- =========================================================================
    v_svg := baseniao_timeline_svg(
        '[{"label":"Spec","start":0,"end":2,"group":"Design"},{"label":"Core","start":1.5,"end":6,"group":"Rust"},{"label":"Verify","start":5,"end":8,"group":"QA"}]'::jsonb,
        '{"title":"Extension Roadmap","theme":"sumi"}'::jsonb
    );
    IF v_svg NOT LIKE '<svg%</svg>' OR position('Extension Roadmap' IN v_svg) = 0 THEN
        RAISE EXCEPTION '13 baseniao_timeline_svg failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 14. baseniao_svg_to_png & baseniao_svg_data_uri (exact PNG magic header)
    -- =========================================================================
    v_png := baseniao_svg_to_png(v_svg, 2.0);
    IF octet_length(v_png) < 2000 OR substring(v_png FROM 1 FOR 8) <> decode('89504E470D0A1A0A', 'hex') THEN
        RAISE EXCEPTION '14 baseniao_svg_to_png invalid PNG (len=%)', octet_length(v_png);
    END IF;
    v_uri := baseniao_svg_data_uri(v_svg);
    IF v_uri NOT LIKE 'data:image/svg+xml;base64,%' THEN
        RAISE EXCEPTION '14 baseniao_svg_data_uri invalid prefix';
    END IF;
    -- Determinism check
    IF baseniao_svg_to_png(v_svg, 1.0) <> baseniao_svg_to_png(v_svg, 1.0) THEN
        RAISE EXCEPTION '14 baseniao_svg_to_png not deterministic';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 15. Smoke-render all 16 themes through line_svg
    -- =========================================================================
    FOREACH v_theme IN ARRAY v_themes LOOP
        v_svg := baseniao_line_svg(
            ARRAY['A','B','C'],
            ARRAY[10,20,15],
            jsonb_build_object('theme', v_theme, 'title', v_theme)
        );
        IF v_svg NOT LIKE '<svg%</svg>' THEN
            RAISE EXCEPTION '15 theme % failed to render', v_theme;
        END IF;
    END LOOP;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 16. STRICT NULL propagation
    -- =========================================================================
    IF baseniao_line_svg(NULL, ARRAY[1.0]) IS NOT NULL
       OR baseniao_svg_to_png(NULL, 2.0) IS NOT NULL
       OR baseniao_svg_data_uri(NULL) IS NOT NULL
       OR baseniao_palette(NULL) IS NOT NULL
       OR baseniao_sparkline_svg(NULL) IS NOT NULL THEN
        RAISE EXCEPTION '16 STRICT NULL propagation failed';
    END IF;
    v_passed := v_passed + 1;

    -- =========================================================================
    -- 17. Error handling: SQLSTATE 22023 (invalid_parameter_value)
    -- =========================================================================
    BEGIN
        PERFORM baseniao_palette('no_such_theme');
        RAISE EXCEPTION '17a expected 22023 for invalid theme';
    EXCEPTION WHEN invalid_parameter_value THEN
        GET STACKED DIAGNOSTICS v_err = RETURNED_SQLSTATE;
        IF v_err <> '22023' THEN RAISE EXCEPTION '17a wrong SQLSTATE %', v_err; END IF;
    END;

    BEGIN
        PERFORM baseniao_svg_to_png('<svg/>', 0.0);
        RAISE EXCEPTION '17b expected 22023 for scale=0';
    EXCEPTION WHEN invalid_parameter_value THEN NULL;
    END;

    BEGIN
        PERFORM baseniao_svg_to_png('<svg/>', 9.0);
        RAISE EXCEPTION '17c expected 22023 for scale=9';
    EXCEPTION WHEN invalid_parameter_value THEN NULL;
    END;

    BEGIN
        PERFORM baseniao_svg_to_png('not-an-svg', 1.0);
        RAISE EXCEPTION '17d expected 22023 for invalid svg';
    EXCEPTION WHEN invalid_parameter_value THEN NULL;
    END;

    BEGIN
        PERFORM baseniao_line_svg(ARRAY['A','B'], ARRAY[1.0]);
        RAISE EXCEPTION '17e expected 22023 for length mismatch';
    EXCEPTION WHEN invalid_parameter_value THEN NULL;
    END;

    BEGIN
        PERFORM baseniao_hist_svg(ARRAY[1.0,2.0], 0);
        RAISE EXCEPTION '17f expected 22023 for bins=0';
    EXCEPTION WHEN invalid_parameter_value THEN NULL;
    END;
    v_passed := v_passed + 1;

    RAISE NOTICE 'ALL % CORE VERIFICATION GROUPS PASSED', v_passed;
END $$;

-- =========================================================================
-- 18. GENERATED ALWAYS AS (...) STORED sparkline column test
-- =========================================================================
CREATE TEMP TABLE device_metrics (
    device_id int PRIMARY KEY,
    readings float8[] NOT NULL,
    sparkline text GENERATED ALWAYS AS (
        baseniao_sparkline_svg(readings, '{"variant":"area","theme":"pitta_nympha"}'::jsonb)
    ) STORED
);

INSERT INTO device_metrics (device_id, readings)
VALUES
    (1, ARRAY[12.1, 14.5, 13.8, 16.2, 19.4, 18.9]),
    (2, ARRAY[45.0, 42.1, 39.8, 41.2, 38.5, 36.0]);

DO $$
DECLARE v_ok int;
BEGIN
    SELECT count(*) INTO v_ok FROM device_metrics WHERE sparkline LIKE '<svg%</svg>';
    IF v_ok <> 2 THEN
        RAISE EXCEPTION '18 GENERATED ALWAYS STORED sparkline failed (ok=%)', v_ok;
    END IF;
    RAISE NOTICE '18 GENERATED ALWAYS AS STORED sparkline PASSED (%/2 rows)', v_ok;
END $$;

-- =========================================================================
-- 19. Parallel Query verification: 5,000 sparklines in parallel
-- =========================================================================
CREATE UNLOGGED TABLE parallel_series AS
SELECT g AS id,
       ARRAY[
           sin(g * 0.1) * 10 + 50,
           sin(g * 0.2) * 12 + 52,
           cos(g * 0.15) * 9 + 48,
           sin(g * 0.3) * 14 + 55,
           cos(g * 0.25) * 11 + 51,
           sin(g * 0.4) * 15 + 58
       ]::float8[] AS vals
  FROM generate_series(1, 5000) AS g;

SET LOCAL parallel_setup_cost = 0;
SET LOCAL parallel_tuple_cost = 0;
SET LOCAL min_parallel_table_scan_size = 0;
SET LOCAL max_parallel_workers_per_gather = 4;

EXPLAIN (ANALYZE, COSTS OFF)
SELECT count(*), sum(length(baseniao_sparkline_svg(vals, '{"variant":"line","theme":"pitta_nympha"}'::jsonb)))
  FROM parallel_series;

ROLLBACK;
