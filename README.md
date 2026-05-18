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

- `utf8mb4_bin`: initial implementation checked against MySQL 5.7/8.0 fixtures.
- `utf8mb4_unicode_ci`: initial UCA 4.0.0 primary-weight implementation
  checked against MySQL 5.7/8.0 fixtures and full single-character sweeps.
- License: undecided.

## Project layout

- `src/`: crate API and collation implementations.
- `fixtures/`: checked-in behavior observed from MySQL.
- `tools/`: data generators and fixture helpers.
