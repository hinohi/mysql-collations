# mysql-collations for Python

Python bindings for the `mysql-collations` Rust crate, which implements MySQL
`utf8mb4` collations.

## Requirements

CPython 3.10 or later. Free-threaded builds are supported from 3.15.

Each platform has two wheels:

- `cp310-abi3`: the `abi3` stable ABI, for GIL-enabled CPython 3.10 to 3.14.
- `cp315-abi3.abi3t`: the `abi3t` stable ABI, for CPython 3.15 and later,
  GIL-enabled or free-threaded.

Free-threaded CPython 3.13t and 3.14t have no stable ABI and no wheel.

## Usage

```python
import functools
from mysql_collations import Utf8mb4UnicodeCi as ci

ci.eq("Straße", "STRASSE")  # True
ci.compare("a", "B")  # -1
ci.weight_string("ß").hex()  # '0fea0fea', as MySQL WEIGHT_STRING()

names = ["b", "A", "a\t", "a "]
sorted(names, key=functools.cmp_to_key(ci.compare))  # ['a\t', 'A', 'a ', 'b']

groups: dict[bytes, list[str]] = {}
for name in names:
    groups.setdefault(ci.sort_key(name), []).append(name)
```

The module exports one class per collation, named as in the Rust crate:
`Utf8mb4Bin`, `Utf8mb4GeneralCi`, `Utf8mb4UnicodeCi` and `Utf8mb4_0900AiCi`.
They are not instantiated: every method is a static method, and `NAME` holds the
MySQL collation name. The `Collation` protocol in the type stubs describes any
of these classes: annotate a parameter as `c: Collation` (not `type[Collation]`)
and import it under `if TYPE_CHECKING:`, since it does not exist at runtime.

## Ordering and keys

- `compare(left, right)` returns -1, 0 or 1 in MySQL order. Sort with
  `functools.cmp_to_key(Utf8mb4UnicodeCi.compare)`.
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
uv build --wheel -p 3.10
uv build --wheel -p 3.15
```

These write the two wheels into `dist/`. PyO3 picks the ABI from the
interpreter: `abi3` below 3.15 and `abi3t` from 3.15. The wheels are tagged
for the build machine. Wheels for other Linux machines need a
manylinux build (see maturin's `--compatibility` option).

## Development

```sh
cd python
uv run pytest
```

uv rebuilds the extension when the Rust sources change.
