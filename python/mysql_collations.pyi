"""MySQL 8.4 string collations implemented in Rust."""

from typing import Literal, Self, final

__all__ = ["Collation"]

@final
class Collation:
    """A MySQL 8.4 collation.

    Supported names are utf8mb4_bin, utf8mb4_general_ci, utf8mb4_unicode_ci
    and utf8mb4_0900_ai_ci.
    """

    def __new__(cls, name: str) -> Self: ...
    @property
    def name(self) -> str:
        """The MySQL collation name."""

    def sort_key(self, s: str, /) -> bytes:
        """Return a key that is equal for two strings exactly when they compare equal.

        The key does not follow the collation order for PAD SPACE collations;
        sort with functools.cmp_to_key(collation.compare) instead.
        """

    def weight_string(self, s: str, /) -> bytes:
        """Return the bytes of MySQL WEIGHT_STRING(s)."""

    def compare(self, left: str, right: str, /) -> Literal[-1, 0, 1]:
        """Compare two strings, returning -1, 0 or 1 as MySQL orders them."""

    def eq(self, left: str, right: str, /) -> bool:
        """Return whether two strings are equal under this collation."""

    def __eq__(self, other: object, /) -> bool: ...
    def __hash__(self) -> int: ...
