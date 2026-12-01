# utf8mb4_general_ci Generator

This generator builds the Rust weight table used by `utf8mb4_general_ci`.

The input is the official Unicode 3.0.0 UnicodeData file:

```text
https://www.unicode.org/Public/3.0-Update/UnicodeData-3.0.0.txt
```

Generate the table with:

```sh
python3 tools/general_ci/generate.py \
  --unicode-data /path/to/UnicodeData-3.0.0.txt \
  --out src/generated/general_ci.rs
```

Each BMP code point weighs as its simple uppercase mapping. In Latin, Greek
and Cyrillic (U+0000..U+04FF, U+1E00..U+1FFF), canonical decompositions of the
form `letter + nonspacing mark` are followed to the base letter first. A few
MySQL-specific weights (U+00DF, U+0419, U+0439) are listed as overrides.
Supplementary-plane characters are handled in Rust and weigh as U+FFFD.
