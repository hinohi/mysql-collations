//! MySQL `utf8mb4` collations for Rust strings.
//!
//! This crate compares, sorts and keys Rust strings exactly as MySQL does under
//! a given collation, so that code moved out of MySQL (into Rust, SQLite or an
//! in-memory index) keeps the same equality and ordering. Each collation is a
//! zero-sized type implementing [`Collation`]; nothing needs to be allocated or
//! initialized.
//!
//! # Collations
//!
//! | Type | MySQL collation | Pad attribute | Weights |
//! |---|---|---|---|
//! | [`Utf8mb4Bin`] | `utf8mb4_bin` | PAD SPACE | Unicode scalar value |
//! | [`Utf8mb4GeneralCi`] | `utf8mb4_general_ci` | PAD SPACE | UnicodeData 3.0.0 uppercase of the base letter |
//! | [`Utf8mb4UnicodeCi`] | `utf8mb4_unicode_ci` | PAD SPACE | UCA 4.0.0 primary weights |
//! | [`Utf8mb4_0900AiCi`] | `utf8mb4_0900_ai_ci` | NO PAD | UCA 9.0.0 primary weights |
//!
//! Behavior is checked against MySQL 5.7, 8.0, 8.4 and 9.7, which all agree
//! (5.7 has no `utf8mb4_0900_ai_ci`). Later MySQL versions are supported for as
//! long as they keep the same behavior.
//!
//! # Usage
//!
//! ```
//! use core::cmp::Ordering;
//! use mysql_collations::{Collation, Utf8mb4UnicodeCi};
//!
//! // Case and accent insensitive, with expansions such as ß = ss.
//! assert!(Utf8mb4UnicodeCi::eq("Straße", "STRASSE"));
//! assert_eq!(Utf8mb4UnicodeCi::compare("a", "B"), Ordering::Less);
//!
//! // Sort like `ORDER BY name COLLATE utf8mb4_unicode_ci`.
//! let mut names = vec!["b", "A", "a\t", "a "];
//! names.sort_by(|a, b| Utf8mb4UnicodeCi::compare(a, b));
//! assert_eq!(names, ["a\t", "A", "a ", "b"]);
//!
//! // The bytes of MySQL `WEIGHT_STRING()`.
//! assert_eq!(Utf8mb4UnicodeCi::weight_string("ß"), [0x0f, 0xea, 0x0f, 0xea]);
//! ```
//!
//! Code that works with any collation takes it as a type parameter:
//!
//! ```
//! use mysql_collations::{Collation, Utf8mb4_0900AiCi, Utf8mb4GeneralCi};
//!
//! fn dedup<C: Collation>(items: &[&str]) -> usize {
//!     let keys: std::collections::HashSet<_> = items.iter().map(|s| C::sort_key(s)).collect();
//!     keys.len()
//! }
//!
//! assert_eq!(dedup::<Utf8mb4GeneralCi>(&["a", "A", "a "]), 1);
//! assert_eq!(dedup::<Utf8mb4_0900AiCi>(&["a", "A", "a "]), 2);
//! ```
//!
//! # Ordering, keys and `WEIGHT_STRING()`
//!
//! - [`Collation::compare`] and [`Collation::eq`] follow MySQL comparison,
//!   including PAD SPACE semantics, and never allocate.
//! - [`Collation::sort_key`] returns bytes that are equal for two strings
//!   exactly when they compare equal, so it serves as a hash or dedup key. Its
//!   byte order matches the collation order only for NO PAD collations. A PAD
//!   SPACE collation compares as if the shorter string were padded with
//!   spaces, which a finite key cannot express: MySQL sorts `"a\t"` before
//!   `"a"`, yet its key is larger. Sort with [`Collation::compare`].
//! - [`Collation::weight_string`] returns MySQL `WEIGHT_STRING()` bytes, which
//!   keep trailing spaces.
//!
//! # Input
//!
//! Input is `&str`, which matches valid `utf8mb4` text. Characters outside the
//! Basic Multilingual Plane weigh as U+FFFD in `utf8mb4_general_ci` and
//! `utf8mb4_unicode_ci`, as in MySQL.
//!
//! # Provenance
//!
//! MySQL serves only as a test oracle. Weight tables are generated from the
//! official Unicode data files, and no MySQL source code or tables are copied.

use core::cmp::Ordering;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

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
    /// collation-space weights.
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
