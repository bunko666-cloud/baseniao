# Third-Party Notices

## Sarasa Gothic (`SarasaMonoTC-Regular.ttf.gz`, `SarasaMonoTC-Bold.ttf.gz`)

- Upstream project: [Sarasa Gothic](https://github.com/be5invis/Sarasa-Gothic) (by Belleve Invis)
- License: **SIL Open Font License 1.1 (OFL-1.1)**
- Usage in `baseniao`: Subsetted (`pyftsubset`) to retain Basic Latin, Latin-1 Supplement, General Punctuation, Currency/Technical/Box/Geometric Symbols, CJK Symbols and Punctuation, Hiragana, Katakana, Bopomofo, Halfwidth and Fullwidth Forms, and the full CJK Unified Ideographs block (`U+4E00..U+9FFF`, 20,992 ideographs covering both Traditional Chinese and Simplified Chinese), then gzip-compressed and embedded into `baseniao-core` so PostgreSQL charts and watermarks render CJK text without system font dependencies.
