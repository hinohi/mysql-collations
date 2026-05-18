# mysql-collations

Rust implementations of MySQL string collations for migration and compatibility
work.

The initial target is `utf8mb4_bin` and `utf8mb4_unicode_ci`, with later support
planned for `utf8mb4_general_ci` and `utf8mb4_0900_ai_ci`.

## Compatibility policy

- Input is Rust `&str`, matching valid `utf8mb4` text.
- MySQL is used as an oracle for behavior tests.
- MySQL source arrays and implementation code are not copied.
- `utf8mb4_unicode_ci` tables should be generated from Unicode UCA 4.0.0
  `allkeys` data.
- Version-specific MySQL differences should become explicit versioned
  collations.

## Current status

- `utf8mb4_bin`: initial Rust comparison key implementation.
- `utf8mb4_unicode_ci`: planned.
- License: undecided.

## Project layout

- `src/`: crate API and collation implementations.
- `tools/`: data generators and oracle-test helpers.
