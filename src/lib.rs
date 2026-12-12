//! MySQL-compatible collations for Rust strings.
//!
//! This crate starts with the `utf8mb4` collations that matter when moving
//! MySQL-backed systems to Rust and SQLite. The implementation deliberately
//! treats MySQL as a test oracle, not as a source for copied tables or code.
//!
//! ```
//! use mysql_collations::{Collation, Utf8mb4UnicodeCi};
//!
//! assert!(Utf8mb4UnicodeCi::eq("ß", "ss"));
//! assert!(Utf8mb4UnicodeCi::eq("🍣", "🍺"));
//! ```

use core::cmp::Ordering;

mod generated;
mod pad_space;
mod trie;
mod uca;
mod utf8mb4_0900_ai_ci;
mod utf8mb4_bin;
mod utf8mb4_general_ci;
mod utf8mb4_unicode_ci;

pub use utf8mb4_0900_ai_ci::Utf8mb4_0900AiCi;
pub use utf8mb4_bin::Utf8mb4Bin;
pub use utf8mb4_general_ci::Utf8mb4GeneralCi;
pub use utf8mb4_unicode_ci::Utf8mb4UnicodeCi;

/// A MySQL collation implementation for Rust `str` values.
pub trait Collation {
    /// MySQL collation name.
    const NAME: &'static str;

    /// Returns this collation's finite comparison key.
    ///
    /// The key omits trailing collation-space weights for PAD SPACE collations.
    /// PAD SPACE ordering may still need virtual trailing spaces, so callers
    /// should use [`Collation::compare`] for ordering.
    fn sort_key(s: &str) -> Vec<u8>;

    /// Returns MySQL `WEIGHT_STRING()`-style bytes for this collation.
    ///
    /// Unlike [`Collation::sort_key`], this preserves explicit trailing
    /// collation-space weights. The output is checked against MySQL 8.4
    /// fixtures for the implemented collations.
    fn weight_string(s: &str) -> Vec<u8> {
        Self::sort_key(s)
    }

    /// Compares two strings using this collation.
    fn compare(left: &str, right: &str) -> Ordering;

    /// Tests equality using this collation.
    fn eq(left: &str, right: &str) -> bool {
        Self::compare(left, right).is_eq()
    }
}

/// Encodes 16-bit weights as big-endian bytes into a key that starts with the
/// given capacity in bytes and ends up holding no spare capacity.
fn encode_weights(weights: impl Iterator<Item = u16>, capacity: usize) -> Vec<u8> {
    let mut key = Vec::with_capacity(capacity);
    // `for_each` lets the weight iterators fold internally, which is faster
    // than pulling them one weight at a time through `collect`.
    weights.for_each(|weight| key.extend_from_slice(&weight.to_be_bytes()));
    key.shrink_to_fit();
    key
}

#[cfg(test)]
mod tests {
    use super::{Collation, Utf8mb4Bin, Utf8mb4UnicodeCi};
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

    #[test]
    fn utf8mb4_unicode_ci_uses_primary_weights() {
        assert!(Utf8mb4UnicodeCi::eq("A", "a"));
        assert!(Utf8mb4UnicodeCi::eq("ä", "a\u{0308}"));
        assert!(Utf8mb4UnicodeCi::eq("ß", "ss"));
        assert!(Utf8mb4UnicodeCi::eq("あ", "ア"));
        assert!(Utf8mb4UnicodeCi::eq("ア", "ｱ"));
    }

    #[test]
    fn utf8mb4_unicode_ci_uses_pad_space_comparison() {
        assert!(Utf8mb4UnicodeCi::eq("abc", "abc "));
        assert!(Utf8mb4UnicodeCi::eq("abc", "abc\u{00a0}"));
        assert!(!Utf8mb4UnicodeCi::eq("abc", "abc\t"));
        assert_eq!(Utf8mb4UnicodeCi::compare("abc!", "abc"), Ordering::Greater);
    }

    #[test]
    fn utf8mb4_unicode_ci_ignores_unassigned_uca400_characters() {
        assert!(Utf8mb4UnicodeCi::eq("🍣", "🍺"));
        assert!(!Utf8mb4UnicodeCi::eq("", "🍣"));
    }
}
