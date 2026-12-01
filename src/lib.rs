//! MySQL-compatible collations for Rust strings.
//!
//! This crate starts with the `utf8mb4` collations that matter when moving
//! MySQL-backed systems to Rust and SQLite. The implementation deliberately
//! treats MySQL as a test oracle, not as a source for copied tables or code.
//!
//! ```
//! use mysql_collations::Utf8mb4UnicodeCi;
//!
//! assert!(Utf8mb4UnicodeCi::eq("ß", "ss"));
//! assert!(Utf8mb4UnicodeCi::eq("🍣", "🍺"));
//! ```

use core::cmp::Ordering;

pub mod utf8mb4_0900_ai_ci;
pub mod utf8mb4_bin;
pub mod utf8mb4_general_ci;
pub mod utf8mb4_unicode_ci;

mod generated;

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

impl Utf8mb4Bin {
    /// MySQL collation name.
    pub const NAME: &'static str = <Self as Collation>::NAME;

    /// Returns this collation's finite comparison key.
    pub fn sort_key(s: &str) -> Vec<u8> {
        <Self as Collation>::sort_key(s)
    }

    /// Returns MySQL `WEIGHT_STRING()`-style bytes for this collation.
    pub fn weight_string(s: &str) -> Vec<u8> {
        <Self as Collation>::weight_string(s)
    }

    /// Compares two strings using this collation.
    pub fn compare(left: &str, right: &str) -> Ordering {
        <Self as Collation>::compare(left, right)
    }

    /// Tests equality using this collation.
    pub fn eq(left: &str, right: &str) -> bool {
        <Self as Collation>::eq(left, right)
    }
}

impl Collation for Utf8mb4Bin {
    const NAME: &'static str = "utf8mb4_bin";

    fn sort_key(s: &str) -> Vec<u8> {
        utf8mb4_bin::sort_key(s)
    }

    fn weight_string(s: &str) -> Vec<u8> {
        utf8mb4_bin::weight_string(s)
    }

    fn compare(left: &str, right: &str) -> Ordering {
        utf8mb4_bin::compare(left, right)
    }
}

/// MySQL `utf8mb4_unicode_ci`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4UnicodeCi;

impl Utf8mb4UnicodeCi {
    /// MySQL collation name.
    pub const NAME: &'static str = <Self as Collation>::NAME;

    /// Returns this collation's finite comparison key.
    pub fn sort_key(s: &str) -> Vec<u8> {
        <Self as Collation>::sort_key(s)
    }

    /// Returns MySQL `WEIGHT_STRING()`-style bytes for this collation.
    pub fn weight_string(s: &str) -> Vec<u8> {
        <Self as Collation>::weight_string(s)
    }

    /// Compares two strings using this collation.
    pub fn compare(left: &str, right: &str) -> Ordering {
        <Self as Collation>::compare(left, right)
    }

    /// Tests equality using this collation.
    pub fn eq(left: &str, right: &str) -> bool {
        <Self as Collation>::eq(left, right)
    }
}

impl Collation for Utf8mb4UnicodeCi {
    const NAME: &'static str = "utf8mb4_unicode_ci";

    fn sort_key(s: &str) -> Vec<u8> {
        utf8mb4_unicode_ci::sort_key(s)
    }

    fn weight_string(s: &str) -> Vec<u8> {
        utf8mb4_unicode_ci::weight_string(s)
    }

    fn compare(left: &str, right: &str) -> Ordering {
        utf8mb4_unicode_ci::compare(left, right)
    }
}

/// MySQL `utf8mb4_general_ci`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4GeneralCi;

impl Utf8mb4GeneralCi {
    /// MySQL collation name.
    pub const NAME: &'static str = <Self as Collation>::NAME;

    /// Returns this collation's finite comparison key.
    pub fn sort_key(s: &str) -> Vec<u8> {
        <Self as Collation>::sort_key(s)
    }

    /// Returns MySQL `WEIGHT_STRING()`-style bytes for this collation.
    pub fn weight_string(s: &str) -> Vec<u8> {
        <Self as Collation>::weight_string(s)
    }

    /// Compares two strings using this collation.
    pub fn compare(left: &str, right: &str) -> Ordering {
        <Self as Collation>::compare(left, right)
    }

    /// Tests equality using this collation.
    pub fn eq(left: &str, right: &str) -> bool {
        <Self as Collation>::eq(left, right)
    }
}

impl Collation for Utf8mb4GeneralCi {
    const NAME: &'static str = "utf8mb4_general_ci";

    fn sort_key(s: &str) -> Vec<u8> {
        utf8mb4_general_ci::sort_key(s)
    }

    fn weight_string(s: &str) -> Vec<u8> {
        utf8mb4_general_ci::weight_string(s)
    }

    fn compare(left: &str, right: &str) -> Ordering {
        utf8mb4_general_ci::compare(left, right)
    }
}

/// MySQL `utf8mb4_0900_ai_ci`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4_0900AiCi;

impl Utf8mb4_0900AiCi {
    /// MySQL collation name.
    pub const NAME: &'static str = <Self as Collation>::NAME;

    /// Returns this collation's finite comparison key.
    pub fn sort_key(s: &str) -> Vec<u8> {
        <Self as Collation>::sort_key(s)
    }

    /// Returns MySQL `WEIGHT_STRING()`-style bytes for this collation.
    pub fn weight_string(s: &str) -> Vec<u8> {
        <Self as Collation>::weight_string(s)
    }

    /// Compares two strings using this collation.
    pub fn compare(left: &str, right: &str) -> Ordering {
        <Self as Collation>::compare(left, right)
    }

    /// Tests equality using this collation.
    pub fn eq(left: &str, right: &str) -> bool {
        <Self as Collation>::eq(left, right)
    }
}

impl Collation for Utf8mb4_0900AiCi {
    const NAME: &'static str = "utf8mb4_0900_ai_ci";

    fn sort_key(s: &str) -> Vec<u8> {
        utf8mb4_0900_ai_ci::sort_key(s)
    }

    fn compare(left: &str, right: &str) -> Ordering {
        utf8mb4_0900_ai_ci::compare(left, right)
    }
}

#[cfg(test)]
mod tests {
    use super::{Utf8mb4Bin, Utf8mb4UnicodeCi};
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
