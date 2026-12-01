# mysql-collations

Rust implementations of MySQL string collations for migration and compatibility
work.

The initial target is `utf8mb4_bin` and `utf8mb4_unicode_ci`, with later support
planned for `utf8mb4_general_ci` and `utf8mb4_0900_ai_ci`.

## Compatibility policy

- Input is Rust `&str`, matching valid `utf8mb4` text.
- MySQL is used to generate behavior fixtures for tests.
- MySQL source arrays and implementation code are not copied.
- `utf8mb4_unicode_ci` tables are generated from Unicode UCA 4.0.0 `allkeys`
  data.
- Version-specific MySQL differences should become explicit versioned
  collations.

## Current status

- `utf8mb4_bin`: initial implementation checked against MySQL 5.7/8.0/8.4 fixtures.
- `utf8mb4_unicode_ci`: initial UCA 4.0.0 primary-weight implementation
  checked against MySQL 5.7/8.0/8.4 fixtures and full single-character sweeps.
- License: undecided.

## Usage

```rust
use mysql_collations::Utf8mb4UnicodeCi;

assert!(Utf8mb4UnicodeCi::eq("ß", "ss"));
assert!(Utf8mb4UnicodeCi::eq("🍣", "🍺"));
assert_eq!(
    Utf8mb4UnicodeCi::weight_string("ß"),
    Utf8mb4UnicodeCi::weight_string("ss"),
);
```

`sort_key()` returns a finite comparison key and trims trailing collation-space
weights for PAD SPACE semantics. Use `compare()` for ordering and
`weight_string()` when you need MySQL `WEIGHT_STRING()`-style bytes.

MySQL 5.7, 8.0 and 8.4 show identical behavior for both collations, so each
collation has a single implementation.

## Project layout

- `src/`: crate API and collation implementations.
- `fixtures/`: checked-in behavior observed from MySQL.
- `tools/`: data generators and fixture helpers.
