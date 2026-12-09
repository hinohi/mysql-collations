# UCA 4.0.0 Generator

This generator builds the Rust primary-weight table used by
`utf8mb4_unicode_ci`.

The input is the official Unicode UCA 4.0.0 allkeys file:

```text
https://www.unicode.org/Public/UCA/4.0.0/allkeys-4.0.0.txt
```

Generate the table with:

```sh
python3 tools/uca400/generate.py \
  --allkeys /path/to/allkeys-4.0.0.txt \
  --out src/generated/uca400.rs
```

The generated Rust file contains only primary weights. Secondary and tertiary
weights are intentionally discarded for `utf8mb4_unicode_ci` comparison.

Only single BMP code points with at most 8 primary weights are emitted. MySQL
8.4 `utf8mb4_unicode_ci` applies no contractions, weighs supplementary
characters as U+FFFD, and gives longer expansions (only U+FDFA) implicit
weights.

The table is written as flat arrays of sorted code points, `u16` offsets and
concatenated weights. They hold no pointers, so loading the library
needs no relocation per entry. The script formats its output with `rustfmt`,
which must be on `PATH`.
