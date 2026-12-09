# UCA 9.0.0 Generator

This generator builds the Rust primary-weight table used by
`utf8mb4_0900_ai_ci`.

The input is the official Unicode UCA 9.0.0 allkeys file:

```text
https://www.unicode.org/Public/UCA/9.0.0/allkeys.txt
```

Generate the table with:

```sh
python3 tools/uca900/generate.py \
  --allkeys /path/to/allkeys-9.0.0.txt \
  --out src/generated/uca900.rs
```

Only single-code-point entries are emitted. MySQL 8.4 `utf8mb4_0900_ai_ci`
does not apply DUCET contractions, so multi-code-point entries are skipped.
Secondary and tertiary weights are discarded, and each code point keeps at
most its first 8 collation elements (only U+FDFA has more).

The table is written as flat arrays of sorted code points, `u16` offsets and
concatenated weights. They hold no pointers, so loading the library needs no
relocation per entry. The script formats its output with `rustfmt`, which must
be on `PATH`.
