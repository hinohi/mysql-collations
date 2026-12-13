# Full Single-Character Sweep

Full sweeps are generated outside the repository because the resulting JSONL
files are large.

Last local audit:

- Date: 2026-12-13
- MySQL versions: 5.7.44, 8.0.46, 8.4.13, 9.7.4
- Collations: `utf8mb4_bin`, `utf8mb4_general_ci`, `utf8mb4_unicode_ci`,
  `utf8mb4_0900_ai_ci` (absent in 5.7)
- Case set: `full-chars`
- Rows per weights file: about 1.11 million
- Approximate size per weights file: 176 MB

Results:

- Ignored Rust full-fixture tests passed for every collation on every version.
  All versions produce identical weights.

Notable observations:

- `utf8mb4_general_ci` and `utf8mb4_unicode_ci` treat supplementary-plane
  characters as `FFFD`.
- `utf8mb4_unicode_ci`: BMP unknown/private-use characters use implicit BMP
  weights. UCA 4.0.0 contraction sequences are not applied; comparison is
  based on per-character primary weights. Very long singleton expansions, such
  as U+FDFA, fall back to implicit BMP weight behavior.
- `utf8mb4_general_ci`: each BMP character weighs as one 16-bit value, the
  UnicodeData 3.0.0 uppercase of its base letter. Canonical decompositions are
  followed only for `letter + nonspacing mark` in Latin, Greek and Cyrillic.
  U+00DF weighs as `S`, and U+0419/U+0439 are not decomposed.
- `utf8mb4_0900_ai_ci`: UCA 9.0.0 DUCET contractions are not applied. Hangul
  syllables are decomposed into conjoining jamo for the whole U+AC00..U+D7AF
  block. U+FDFA keeps only its first 8 collation elements.
