//! MySQL-compatible collations for Rust strings.
//!
//! This crate starts with the `utf8mb4` collations that matter when moving
//! MySQL-backed systems to Rust and SQLite. The implementation deliberately
//! treats MySQL as a test oracle, not as a source for copied tables or code.

use core::cmp::Ordering;

pub mod utf8mb4_bin;

/// A MySQL collation implementation for Rust `str` values.
pub trait Collation {
    /// MySQL collation name.
    const NAME: &'static str;

    /// Returns a comparison key for this collation.
    ///
    /// The key is intended to preserve MySQL comparison semantics, including
    /// PAD SPACE behavior where applicable. It is not yet promised to be a
    /// byte-for-byte match for MySQL's `WEIGHT_STRING()` output.
    fn sort_key(s: &str) -> Vec<u8>;

    /// Compares two strings using this collation.
    fn compare(left: &str, right: &str) -> Ordering {
        Self::sort_key(left).cmp(&Self::sort_key(right))
    }

    /// Tests equality using this collation.
    fn eq(left: &str, right: &str) -> bool {
        Self::compare(left, right).is_eq()
    }
}

/// MySQL `utf8mb4_bin`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4Bin;

impl Collation for Utf8mb4Bin {
    const NAME: &'static str = "utf8mb4_bin";

    fn sort_key(s: &str) -> Vec<u8> {
        utf8mb4_bin::sort_key(s)
    }
}

/// MySQL `utf8mb4_unicode_ci`.
///
/// This collation will be generated from Unicode UCA 4.0.0 data. It is kept
/// out of the public `Collation` implementations until the generated table and
/// oracle tests exist.
pub mod utf8mb4_unicode_ci {
    pub const NAME: &str = "utf8mb4_unicode_ci";
}

#[cfg(test)]
mod tests {
    use super::{Collation, Utf8mb4Bin};
    use core::cmp::Ordering;

    #[test]
    fn utf8mb4_bin_compares_unicode_scalar_values() {
        assert_eq!(Utf8mb4Bin::compare("A", "a"), Ordering::Less);
        assert_eq!(Utf8mb4Bin::compare("🍣", "🍺"), Ordering::Less);
    }

    #[test]
    fn utf8mb4_bin_uses_pad_space_comparison() {
        assert!(Utf8mb4Bin::eq("abc", "abc "));
        assert!(Utf8mb4Bin::eq("abc", "abc   "));
        assert_eq!(Utf8mb4Bin::compare("abc !", "abc"), Ordering::Greater);
    }
}
