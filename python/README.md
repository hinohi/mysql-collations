# mysql-collations for Python

Python bindings for the `mysql-collations` Rust crate, which implements MySQL
8.4 `utf8mb4` collations.

## Requirements

CPython 3.15 or later, GIL-enabled or free-threaded. The extension is built
for the `abi3t` stable ABI, so one wheel per platform serves all of them.

## Usage

```python
import functools
from mysql_collations import Collation

ci = Collation("utf8mb4_unicode_ci")

ci.eq("Straße", "STRASSE")  # True
ci.compare("a", "B")  # -1
ci.weight_string("ß").hex()  # '0fea0fea', as MySQL WEIGHT_STRING()

names = ["b", "A", "a\t", "a "]
sorted(names, key=functools.cmp_to_key(ci.compare))  # ['a\t', 'A', 'a ', 'b']

groups: dict[bytes, list[str]] = {}
for name in names:
    groups.setdefault(ci.sort_key(name), []).append(name)
```

`Collation` accepts `utf8mb4_bin`, `utf8mb4_general_ci`, `utf8mb4_unicode_ci`
and `utf8mb4_0900_ai_ci`, and raises `ValueError` for other names. Collation
objects are immutable, hashable and picklable, and can be shared between
threads.

## Ordering and keys

- `compare(left, right)` returns -1, 0 or 1 in MySQL order. Sort with
  `functools.cmp_to_key(collation.compare)`.
- `sort_key(s)` returns bytes that are equal for two strings exactly when they
  compare equal, so it works as a dict key or for deduplication. It follows the
  collation order only for the NO PAD collation `utf8mb4_0900_ai_ci`. PAD SPACE
  collations compare as if the shorter string were padded with spaces, which a
  finite key cannot express: MySQL sorts `"a\t"` before `"a"`, but its key is
  larger.
- `weight_string(s)` returns the bytes of MySQL `WEIGHT_STRING()`, which keep
  trailing spaces.

Arguments must be `str`. Strings with lone surrogates raise
`UnicodeEncodeError`. Each call encodes its arguments to UTF-8 in a temporary
buffer, so `str` objects do not keep a cached UTF-8 copy afterwards.

## Building

```sh
cd python
uv build --wheel
```

This writes `dist/mysql_collations-<version>-cp315-abi3t-<platform>.whl`. The
wheel is tagged for the build machine. Wheels for other Linux machines need a
manylinux build (see maturin's `--compatibility` option).

## Development

```sh
cd python
uv run pytest
```

uv rebuilds the extension when the Rust sources change.
