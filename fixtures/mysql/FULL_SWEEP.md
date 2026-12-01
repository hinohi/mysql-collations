# Full Single-Character Sweep

Full sweeps are generated outside the repository because the resulting JSONL
files are large.

Last local audit:

- Date: 2026-12-01
- MySQL versions: 5.7.44, 8.0.46 and 8.4.13
- Collations: `utf8mb4_bin`, `utf8mb4_unicode_ci`
- Case set: `full-chars`
- Rows per collation/version weights file: 1,112,109
- Approximate size per weights file: 176 MB

Results:

- `utf8mb4_bin`: MySQL 5.7, 8.0 and 8.4 fixtures matched after ignoring the
  `mysql_version` label.
- `utf8mb4_unicode_ci`: MySQL 5.7, 8.0 and 8.4 fixtures matched after ignoring
  the `mysql_version` label.
- Ignored Rust full-fixture tests passed for both collations against the
  generated full fixtures.

Notable observations:

- `utf8mb4_unicode_ci` treats supplementary-plane characters as `FFFD`.
- BMP unknown/private-use characters use implicit BMP weights.
- UCA 4.0.0 contraction sequences are not applied wholesale by MySQL
  `utf8mb4_unicode_ci`; comparison is based on per-character primary weights.
- Very long singleton expansions, such as U+FDFA, fall back to implicit BMP
  weight behavior.
