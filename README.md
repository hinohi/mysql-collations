# mysql-collations

MySQL `utf8mb4` collations for Rust and Python.

Compare, sort and key strings exactly as MySQL does, without a MySQL server.
This is meant for code moved out of MySQL, such as into application code,
SQLite or an in-memory index, that must keep MySQL's equality and ordering.

## Supported collations

| Collation | Pad attribute | Weights |
|---|---|---|
| `utf8mb4_bin` | PAD SPACE | Unicode scalar value |
| `utf8mb4_general_ci` | PAD SPACE | UnicodeData 3.0.0 uppercase of the base letter |
| `utf8mb4_unicode_ci` | PAD SPACE | UCA 4.0.0 primary weights |
| `utf8mb4_0900_ai_ci` | NO PAD | UCA 9.0.0 primary weights |

For each collation the library provides comparison, equality, a hashable key
and the bytes of MySQL `WEIGHT_STRING()`.

## Compatibility policy

- **MySQL versions.** Behavior is checked against MySQL 5.7, 8.0, 8.4 and 9.7
  (5.7.44, 8.0.46, 8.4.13 and 9.7.4), which all behave identically for these
  collations. MySQL 5.7 has no `utf8mb4_0900_ai_ci`. Later MySQL versions are
  supported for as long as they keep the same behavior.
- **How it is checked.** Fixtures recorded from each MySQL version are checked
  in under `fixtures/mysql/` and run in the normal test suites. Every Unicode
  scalar value as a single-character string was also compared against each
  version (see [`fixtures/mysql/FULL_SWEEP.md`](fixtures/mysql/FULL_SWEEP.md)).
- **Input.** Input is valid UTF-8 text (`&str` in Rust, `str` in Python),
  which matches valid `utf8mb4` data. Characters outside the Basic
  Multilingual Plane weigh as U+FFFD in `utf8mb4_general_ci` and
  `utf8mb4_unicode_ci`, as in MySQL.
- **Provenance.** MySQL serves only as a test oracle. Weight tables are
  generated from the official Unicode data files; no MySQL source code or
  tables are copied.
- **Python.** CPython 3.10 or later; free-threaded CPython from 3.15.

## Usage

### Rust

```toml
[dependencies]
mysql-collations = "0.1"
```

Each collation is a zero-sized type implementing the `Collation` trait.

```rust
use core::cmp::Ordering;
use mysql_collations::{Collation, Utf8mb4_0900AiCi, Utf8mb4GeneralCi, Utf8mb4UnicodeCi};

assert!(Utf8mb4UnicodeCi::eq("Straße", "STRASSE"));
assert!(Utf8mb4GeneralCi::eq("ß", "s"));
assert!(!Utf8mb4_0900AiCi::eq("a", "a "));
assert_eq!(Utf8mb4UnicodeCi::compare("a", "B"), Ordering::Less);

// Sort like `ORDER BY name COLLATE utf8mb4_unicode_ci`.
let mut names = vec!["b", "A", "a\t", "a "];
names.sort_by(|a, b| Utf8mb4UnicodeCi::compare(a, b));
assert_eq!(names, ["a\t", "A", "a ", "b"]);

// The bytes of MySQL `WEIGHT_STRING()`.
assert_eq!(Utf8mb4UnicodeCi::weight_string("ß"), [0x0f, 0xea, 0x0f, 0xea]);
```

See the crate documentation for details.

### Python

```sh
pip install mysql-collations
```

```python
import functools
from mysql_collations import Utf8mb4UnicodeCi as ci

ci.eq("Straße", "STRASSE")  # True
ci.compare("a", "B")  # -1
ci.weight_string("ß").hex()  # '0fea0fea'

names = ["b", "A", "a\t", "a "]
sorted(names, key=functools.cmp_to_key(ci.compare))  # ['a\t', 'A', 'a ', 'b']
```

See [`python/README.md`](python/README.md) for the full API.

### Ordering, keys and `WEIGHT_STRING()`

- `compare` and `eq` follow MySQL comparison, including PAD SPACE semantics.
- `sort_key` returns bytes that are equal for two strings exactly when they
  compare equal, so it works as a hash or dedup key. Its byte order matches
  the collation order only for the NO PAD collation `utf8mb4_0900_ai_ci`:
  PAD SPACE collations compare as if the shorter string were padded with
  spaces, which a finite key cannot express. Sort with `compare`.
- `weight_string` returns the bytes of MySQL `WEIGHT_STRING()`, which keep
  trailing spaces.

## Benchmarks

Measured on an Intel Core Ultra 7 165H, Linux, Rust 1.100 and CPython 3.15.
Each pair of inputs differs only in its last character, so `compare` reads
both strings to the end; `sort_key` builds the key of one string.

| Input | Text |
|---|---|
| ascii | `The quick brown fox jumps over the lazy dog` (43 characters) |
| latin | `Ärger über Öl und Straße in Göteborg` (36 characters) |
| japanese | `東京都千代田区丸の内一丁目アパート` (17 characters) |

### Speed

Rust, median time per call (`cargo bench`). For reference, `str::cmp` takes
3 ns on the same inputs.

| Collation | compare ascii | compare latin | compare japanese | sort_key ascii | sort_key latin | sort_key japanese |
|---|---|---|---|---|---|---|
| `utf8mb4_bin` | 39 ns | 36 ns | 40 ns | 50 ns | 41 ns | 38 ns |
| `utf8mb4_general_ci` | 95 ns | 84 ns | 65 ns | 76 ns | 74 ns | 68 ns |
| `utf8mb4_unicode_ci` | 328 ns | 313 ns | 247 ns | 127 ns | 128 ns | 145 ns |
| `utf8mb4_0900_ai_ci` | 313 ns | 316 ns | 282 ns | 124 ns | 119 ns | 121 ns |

Python, best time per call including call overhead
(`python/benches/bench.py`):

| Collation | compare ascii | compare latin | compare japanese | sort_key ascii | sort_key latin | sort_key japanese |
|---|---|---|---|---|---|---|
| `utf8mb4_bin` | 100 ns | 166 ns | 206 ns | 100 ns | 122 ns | 153 ns |
| `utf8mb4_general_ci` | 167 ns | 218 ns | 239 ns | 133 ns | 166 ns | 161 ns |
| `utf8mb4_unicode_ci` | 392 ns | 454 ns | 388 ns | 183 ns | 208 ns | 250 ns |
| `utf8mb4_0900_ai_ci` | 369 ns | 446 ns | 398 ns | 172 ns | 199 ns | 249 ns |

Sorting 10,000 words in Python with
`functools.cmp_to_key(Utf8mb4UnicodeCi.compare)` takes 8 ms.

### Memory

- **Heap.** `compare` and `eq` never allocate. `sort_key` and
  `weight_string` allocate only the returned key, two bytes per weight.
- **Static tables.** Weight tables are compressed tries in read-only data and
  need no initialization or relocation at load time: 26 KB for
  `utf8mb4_unicode_ci`, 51 KB for `utf8mb4_0900_ai_ci` and 3.5 KB for
  `utf8mb4_general_ci`. `utf8mb4_bin` has no table.
- **Python.** The extension module is 491 KiB on disk (x86-64 Linux), and
  importing it adds about 1.2 MiB of resident memory.

### Running the benchmarks

```sh
cargo bench --bench collations
cd python && uv run python benches/bench.py
```

## Project layout

- `src/`: crate API and collation implementations.
- `python/`: Python bindings.
- `benches/`: Rust benchmarks.
- `fixtures/`: checked-in behavior observed from MySQL.
- `tools/`: weight table generator and MySQL fixture tools.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

The weight tables in `src/generated/` are derived from Unicode data files and
are also subject to the [Unicode License v3](LICENSE-UNICODE). The SPDX
expression for the whole package is
`(MIT OR Apache-2.0) AND Unicode-3.0`.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in this project by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
