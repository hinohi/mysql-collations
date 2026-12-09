//! Implementation of MySQL `utf8mb4_unicode_ci` comparison semantics.

use core::cmp::Ordering;

use crate::generated::uca400;
use crate::{Collation, encode_weights, pad_space};

/// MySQL `utf8mb4_unicode_ci`.
///
/// Uses UCA 4.0.0 primary weights only, ignoring secondary and tertiary
/// weights for accent-insensitive and case-insensitive comparison. It is a PAD
/// SPACE collation, so trailing characters with the space primary weight do
/// not affect equality or ordering.
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4UnicodeCi;

impl Collation for Utf8mb4UnicodeCi {
    const NAME: &'static str = "utf8mb4_unicode_ci";

    fn sort_key(s: &str) -> Vec<u8> {
        pad_space::trim_trailing(Self::weight_string(s), &SPACE_PRIMARY_WEIGHT.to_be_bytes())
    }

    fn weight_string(s: &str) -> Vec<u8> {
        encode_weights(weights(s), s.len() * 2)
    }

    fn compare(left: &str, right: &str) -> Ordering {
        pad_space::compare(weights(left), weights(right), SPACE_PRIMARY_WEIGHT)
    }
}

const SPACE_PRIMARY_WEIGHT: u16 = 0x0209;
const UNKNOWN_PRIMARY_WEIGHT: u16 = 0xFFFD;

fn weights(s: &str) -> impl Iterator<Item = u16> {
    s.chars().flat_map(char_weights)
}

/// Returns the table weights of a BMP character, the implicit weights of an
/// unlisted one, or the unknown weight of a supplementary character.
fn char_weights(ch: char) -> impl Iterator<Item = u16> {
    let (table, implicit) = match u16::try_from(ch as u32) {
        Ok(codepoint) => match uca400::SINGLETONS.get(codepoint) {
            Some(table) => (table, None),
            None => (&[][..], Some(implicit_weights(codepoint))),
        },
        Err(_) => (&[UNKNOWN_PRIMARY_WEIGHT][..], None),
    };
    table.iter().copied().chain(implicit.into_iter().flatten())
}

fn implicit_weights(codepoint: u16) -> [u16; 2] {
    let lead_base = if (0x3400..=0x4DB5).contains(&codepoint) {
        0xFB80
    } else if (0x4E00..=0x9FA5).contains(&codepoint) {
        0xFB40
    } else {
        0xFBC0
    };
    [lead_base + (codepoint >> 15), codepoint | 0x8000]
}

#[cfg(test)]
mod tests {
    use super::Utf8mb4UnicodeCi as C;
    use crate::Collation;
    use core::cmp::Ordering;

    #[test]
    fn ignores_secondary_and_tertiary_weights() {
        assert_eq!(C::sort_key("a"), C::sort_key("A"));
        assert_eq!(C::sort_key("a"), C::sort_key("á"));
        assert_eq!(C::sort_key("ä"), C::sort_key("a\u{0308}"));
    }

    #[test]
    fn supports_expansion_weights() {
        assert_eq!(C::sort_key("ß"), C::sort_key("ss"));
    }

    #[test]
    fn supports_bmp_cjk_implicit_weights() {
        assert_eq!(C::sort_key("水"), vec![0xFB, 0x40, 0xEC, 0x34]);
        assert_eq!(C::sort_key("\u{3400}"), vec![0xFB, 0x80, 0xB4, 0x00]);
        assert_eq!(C::sort_key("\u{E000}"), vec![0xFB, 0xC1, 0xE0, 0x00]);
    }

    #[test]
    fn trims_trailing_collation_spaces_for_pad_space_semantics() {
        assert_eq!(C::sort_key("a "), C::sort_key("a"));
        assert_eq!(C::sort_key("a\u{00a0}"), C::sort_key("a"));
        assert_ne!(C::weight_string("a "), C::weight_string("a"));
        assert_ne!(C::weight_string("a\u{00a0}"), C::weight_string("a"));
        assert_ne!(C::sort_key("a\t"), C::sort_key("a"));
    }

    #[test]
    fn compares_with_virtual_pad_spaces() {
        assert_eq!(C::compare("a", "a "), Ordering::Equal);
        assert_eq!(C::compare("a", "a\u{00a0}"), Ordering::Equal);
        assert_eq!(C::compare("a", "a\t"), Ordering::Greater);
    }

    #[test]
    fn maps_uca400_unknown_characters_to_replacement_weight() {
        assert_eq!(C::sort_key("🍣"), C::sort_key("🍺"));
        assert_ne!(C::sort_key("🍣"), C::sort_key(""));
    }
}
