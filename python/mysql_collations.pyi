"""MySQL 8.4 string collations implemented in Rust."""

from typing import Final, Literal, Protocol, final

__all__ = ["Collation", "Utf8mb4Bin", "Utf8mb4GeneralCi", "Utf8mb4UnicodeCi", "Utf8mb4_0900AiCi"]

class Collation(Protocol):
    """Any collation class of this module, for annotations such as `c: Collation`."""

    @property
    def NAME(self) -> str:
        """The MySQL collation name."""

    @staticmethod
    def sort_key(s: str, /) -> bytes:
        """Return a key that is equal for two strings exactly when they compare equal.

        The key does not follow the collation order for PAD SPACE collations;
        sort with functools.cmp_to_key(compare) instead.
        """

    @staticmethod
    def weight_string(s: str, /) -> bytes:
        """Return the bytes of MySQL WEIGHT_STRING(s)."""

    @staticmethod
    def compare(left: str, right: str, /) -> Literal[-1, 0, 1]:
        """Compare two strings, returning -1, 0 or 1 as MySQL orders them."""

    @staticmethod
    def eq(left: str, right: str, /) -> bool:
        """Return whether two strings are equal under this collation."""

@final
class Utf8mb4Bin:
    """The MySQL 8.4 collation utf8mb4_bin."""

    NAME: Final = "utf8mb4_bin"
    @staticmethod
    def sort_key(s: str, /) -> bytes:
        """Return a key that is equal for two strings exactly when they compare equal.

        The key does not follow the collation order for PAD SPACE collations;
        sort with functools.cmp_to_key(compare) instead.
        """

    @staticmethod
    def weight_string(s: str, /) -> bytes:
        """Return the bytes of MySQL WEIGHT_STRING(s)."""

    @staticmethod
    def compare(left: str, right: str, /) -> Literal[-1, 0, 1]:
        """Compare two strings, returning -1, 0 or 1 as MySQL orders them."""

    @staticmethod
    def eq(left: str, right: str, /) -> bool:
        """Return whether two strings are equal under this collation."""

@final
class Utf8mb4GeneralCi:
    """The MySQL 8.4 collation utf8mb4_general_ci."""

    NAME: Final = "utf8mb4_general_ci"
    @staticmethod
    def sort_key(s: str, /) -> bytes:
        """Return a key that is equal for two strings exactly when they compare equal.

        The key does not follow the collation order for PAD SPACE collations;
        sort with functools.cmp_to_key(compare) instead.
        """

    @staticmethod
    def weight_string(s: str, /) -> bytes:
        """Return the bytes of MySQL WEIGHT_STRING(s)."""

    @staticmethod
    def compare(left: str, right: str, /) -> Literal[-1, 0, 1]:
        """Compare two strings, returning -1, 0 or 1 as MySQL orders them."""

    @staticmethod
    def eq(left: str, right: str, /) -> bool:
        """Return whether two strings are equal under this collation."""

@final
class Utf8mb4UnicodeCi:
    """The MySQL 8.4 collation utf8mb4_unicode_ci."""

    NAME: Final = "utf8mb4_unicode_ci"
    @staticmethod
    def sort_key(s: str, /) -> bytes:
        """Return a key that is equal for two strings exactly when they compare equal.

        The key does not follow the collation order for PAD SPACE collations;
        sort with functools.cmp_to_key(compare) instead.
        """

    @staticmethod
    def weight_string(s: str, /) -> bytes:
        """Return the bytes of MySQL WEIGHT_STRING(s)."""

    @staticmethod
    def compare(left: str, right: str, /) -> Literal[-1, 0, 1]:
        """Compare two strings, returning -1, 0 or 1 as MySQL orders them."""

    @staticmethod
    def eq(left: str, right: str, /) -> bool:
        """Return whether two strings are equal under this collation."""

@final
class Utf8mb4_0900AiCi:
    """The MySQL 8.4 collation utf8mb4_0900_ai_ci."""

    NAME: Final = "utf8mb4_0900_ai_ci"
    @staticmethod
    def sort_key(s: str, /) -> bytes:
        """Return a key that is equal for two strings exactly when they compare equal.

        The key does not follow the collation order for PAD SPACE collations;
        sort with functools.cmp_to_key(compare) instead.
        """

    @staticmethod
    def weight_string(s: str, /) -> bytes:
        """Return the bytes of MySQL WEIGHT_STRING(s)."""

    @staticmethod
    def compare(left: str, right: str, /) -> Literal[-1, 0, 1]:
        """Compare two strings, returning -1, 0 or 1 as MySQL orders them."""

    @staticmethod
    def eq(left: str, right: str, /) -> bool:
        """Return whether two strings are equal under this collation."""
