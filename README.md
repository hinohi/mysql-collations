# mysql-collations

Rust implementations of MySQL string collations for migration and compatibility
work.

## Supported collations

The supported MySQL version is 8.4. Behavior of other MySQL versions is not
tracked.

| Collation | Pad attribute | Weight source |
|---|---|---|
| `utf8mb4_bin` | PAD SPACE | Unicode scalar value |
| `utf8mb4_general_ci` | PAD SPACE | UnicodeData 3.0.0 uppercase and base letters |
| `utf8mb4_unicode_ci` | PAD SPACE | UCA 4.0.0 primary weights |
| `utf8mb4_0900_ai_ci` | NO PAD | UCA 9.0.0 primary weights |

Every collation is checked against MySQL 8.4 fixtures and a full
single-character sweep. License: undecided.

## Compatibility policy

- Input is Rust `&str`, matching valid `utf8mb4` text.
- MySQL is used to generate behavior fixtures for tests.
- MySQL source arrays and implementation code are not copied. Weight tables are
  generated from official Unicode data files.

## Usage

```rust
use mysql_collations::{Collation, Utf8mb4_0900AiCi, Utf8mb4GeneralCi, Utf8mb4UnicodeCi};

assert!(Utf8mb4UnicodeCi::eq("ß", "ss"));
assert!(Utf8mb4UnicodeCi::eq("🍣", "🍺"));
assert!(Utf8mb4GeneralCi::eq("ß", "s"));
assert!(!Utf8mb4_0900AiCi::eq("a", "a "));
assert_eq!(
    Utf8mb4UnicodeCi::weight_string("ß"),
    Utf8mb4UnicodeCi::weight_string("ss"),
);
```

`sort_key()` returns a finite comparison key. For PAD SPACE collations it trims
trailing collation-space weights. Use `compare()` for ordering and
`weight_string()` when you need MySQL `WEIGHT_STRING()`-style bytes.

## Python

Python bindings for CPython 3.15 and later live in `python/`. See
[`python/README.md`](python/README.md).

## Project layout

- `src/`: crate API and collation implementations.
- `python/`: Python bindings.
- `fixtures/`: checked-in behavior observed from MySQL.
- `tools/`: data generators and fixture helpers.
