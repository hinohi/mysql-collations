# Weight Table Generator

This generator builds the Rust weight tables in `src/generated`.

The inputs are official Unicode data files:

| Table | Collation | Input |
|---|---|---|
| `uca400.rs` | `utf8mb4_unicode_ci` | https://www.unicode.org/Public/UCA/4.0.0/allkeys-4.0.0.txt |
| `uca900.rs` | `utf8mb4_0900_ai_ci` | https://www.unicode.org/Public/UCA/9.0.0/allkeys.txt |
| `general_ci.rs` | `utf8mb4_general_ci` | https://www.unicode.org/Public/3.0-Update/UnicodeData-3.0.0.txt |

Generate the tables with:

```sh
python3 tools/tables/generate.py \
  --uca400 /path/to/allkeys-4.0.0.txt \
  --uca900 /path/to/allkeys.txt \
  --unicode-data /path/to/UnicodeData-3.0.0.txt \
  --out-dir src/generated
```

The script formats its output with `rustfmt`, which must be on `PATH`.

## UCA tables

Only primary weights of single-code-point entries are emitted. MySQL 8.4
applies no contractions, so multi-code-point entries are skipped, and
secondary and tertiary weights are discarded.

- `uca400.rs` covers the BMP. A code point with more than 8 primary weights
  (only U+FDFA) is left out, because MySQL gives it implicit weights. Every
  supplementary character weighs as U+FFFD.
- `uca900.rs` keeps at most the first 8 collation elements of each code point
  (only U+FDFA has more).

## utf8mb4_general_ci table

Each BMP code point weighs as its simple uppercase mapping. In Latin, Greek
and Cyrillic (U+0000..U+04FF, U+1E00..U+1FFF), canonical decompositions of the
form `letter + nonspacing mark` are followed to the base letter first. A few
MySQL-specific weights (U+00DF, U+0419, U+0439) are listed as overrides. The
table stores the difference between each weight and its code point.
Supplementary characters are handled in Rust and weigh as U+FFFD.

## Layout

Every table is a three-stage trie of 16-bit values (`trie.py`, read by
`src/trie.rs`): 16 code points per block and 32 blocks per chunk. Identical
blocks and chunks are stored once, and a block whose values increase by one
per code point is stored as its first value alone. The arrays hold no
pointers, so loading the library needs no relocation per entry.

A UCA trie value is the single weight of a code point, or refers to a shared
array of longer weight sequences (`src/uca.rs`).

| Table | Size |
|---|---|
| `uca400.rs` | 26 KB |
| `uca900.rs` | 51 KB |
| `general_ci.rs` | 3.5 KB |
