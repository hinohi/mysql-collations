//! Implementation of MySQL `utf8mb4_general_ci` comparison semantics.

use core::cmp::Ordering;

use crate::generated::general_ci;
use crate::{Collation, encode_weights, pad_space};

/// MySQL `utf8mb4_general_ci`.
///
/// Each character weighs as one 16-bit value: the uppercase form of its base
/// letter for BMP characters, and U+FFFD for supplementary characters. It is a
/// PAD SPACE collation, so trailing U+0020 spaces do not affect equality or
/// ordering.
///
/// ```
/// use mysql_collations::{Collation, Utf8mb4GeneralCi};
///
/// assert!(Utf8mb4GeneralCi::eq("Ä", "a"));
/// assert!(Utf8mb4GeneralCi::eq("ß", "s"));
/// assert!(!Utf8mb4GeneralCi::eq("ß", "ss"));
/// assert!(Utf8mb4GeneralCi::eq("🍣", "🍺"));
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4GeneralCi;

impl Collation for Utf8mb4GeneralCi {
    const NAME: &'static str = "utf8mb4_general_ci";

    fn sort_key(s: &str) -> Vec<u8> {
        pad_space::trim_trailing(Self::weight_string(s), &SPACE_WEIGHT.to_be_bytes())
    }

    fn weight_string(s: &str) -> Vec<u8> {
        encode_weights(weights(s), s.chars().count() * 2)
    }

    fn compare(left: &str, right: &str) -> Ordering {
        pad_space::compare(weights(left), weights(right), SPACE_WEIGHT)
    }
}

const SPACE_WEIGHT: u16 = 0x0020;
const SUPPLEMENTARY_WEIGHT: u16 = 0xFFFD;

fn weights(s: &str) -> impl Iterator<Item = u16> {
    s.chars().map(weight)
}

fn weight(ch: char) -> u16 {
    match u16::try_from(ch as u32) {
        Ok(codepoint) => {
            codepoint.wrapping_add(general_ci::WEIGHT_DELTAS.get(u32::from(codepoint)))
        }
        Err(_) => SUPPLEMENTARY_WEIGHT,
    }
}

#[cfg(test)]
mod tests {
    use super::Utf8mb4GeneralCi as C;
    use crate::Collation;
    use core::cmp::Ordering;

    #[test]
    fn folds_case_and_accents_per_character() {
        assert_eq!(C::sort_key("a"), C::sort_key("A"));
        assert_eq!(C::sort_key("ä"), C::sort_key("A"));
        assert_eq!(C::sort_key("ß"), C::sort_key("s"));
        assert_ne!(C::sort_key("ß"), C::sort_key("ss"));
        assert_ne!(C::sort_key("ä"), C::sort_key("a\u{0308}"));
    }

    #[test]
    fn keeps_cyrillic_short_i_distinct() {
        assert_eq!(C::sort_key("й"), C::sort_key("Й"));
        assert_ne!(C::sort_key("й"), C::sort_key("и"));
        assert_eq!(C::sort_key("ё"), C::sort_key("е"));
    }

    #[test]
    fn maps_supplementary_characters_to_replacement_weight() {
        assert_eq!(C::weight_string("🍣"), vec![0xFF, 0xFD]);
        assert_eq!(C::sort_key("🍣"), C::sort_key("🍺"));
    }

    #[test]
    fn uses_pad_space_semantics() {
        assert_eq!(C::sort_key("a "), C::sort_key("a"));
        assert_ne!(C::weight_string("a "), C::weight_string("a"));
        assert_eq!(C::compare("a", "a "), Ordering::Equal);
        assert_eq!(C::compare("a", "a\t"), Ordering::Greater);
    }
}
