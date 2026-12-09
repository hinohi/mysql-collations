//! Implementation of MySQL `utf8mb4_unicode_ci` comparison semantics.

use core::cmp::Ordering;

use crate::Collation;
use crate::generated::uca400;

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
        let mut weights = weights(s);
        trim_pad_space_weights(&mut weights);
        encode_weights(&weights)
    }

    fn weight_string(s: &str) -> Vec<u8> {
        encode_weights(&weights(s))
    }

    fn compare(left: &str, right: &str) -> Ordering {
        compare_pad_space_weights(&weights(left), &weights(right))
    }
}

const SPACE_PRIMARY_WEIGHT: u16 = 0x0209;
const UNKNOWN_PRIMARY_WEIGHT: u16 = 0xFFFD;

fn weights(s: &str) -> Vec<u16> {
    let chars: Vec<char> = s.chars().collect();
    let mut weights = Vec::with_capacity(chars.len());
    let mut index = 0;

    while index < chars.len() {
        if let Some(single_weights) = lookup_single(chars[index]) {
            weights.extend_from_slice(single_weights);
        } else {
            append_implicit_or_unknown_weight(&mut weights, chars[index]);
        }
        index += 1;
    }

    weights
}

fn lookup_single(ch: char) -> Option<&'static [u16]> {
    let codepoint = ch as u32;
    uca400::SINGLETONS
        .binary_search_by_key(&codepoint, |(candidate, _)| *candidate)
        .ok()
        .map(|index| uca400::SINGLETONS[index].1)
}

fn append_implicit_or_unknown_weight(weights: &mut Vec<u16>, ch: char) {
    let codepoint = ch as u32;
    if let Some((lead, trail)) = implicit_bmp_weight(codepoint) {
        weights.push(lead);
        weights.push(trail);
    } else {
        weights.push(UNKNOWN_PRIMARY_WEIGHT);
    }
}

fn implicit_bmp_weight(codepoint: u32) -> Option<(u16, u16)> {
    if codepoint > 0xFFFF {
        return None;
    }

    let (lead_base, trail) = if (0x3400..=0x4DB5).contains(&codepoint) {
        (0xFB80, implicit_trail(codepoint))
    } else if (0x4E00..=0x9FA5).contains(&codepoint) {
        (0xFB40, implicit_trail(codepoint))
    } else {
        (0xFBC0, implicit_trail(codepoint))
    };

    Some((lead_base + ((codepoint >> 15) as u16), trail))
}

fn implicit_trail(codepoint: u32) -> u16 {
    if codepoint < 0x8000 {
        (codepoint as u16).wrapping_add(0x8000)
    } else {
        codepoint as u16
    }
}

fn trim_pad_space_weights(weights: &mut Vec<u16>) {
    while weights.last() == Some(&SPACE_PRIMARY_WEIGHT) {
        weights.pop();
    }
}

fn compare_pad_space_weights(left: &[u16], right: &[u16]) -> Ordering {
    let len = left.len().max(right.len());
    for index in 0..len {
        let left_weight = left.get(index).copied().unwrap_or(SPACE_PRIMARY_WEIGHT);
        let right_weight = right.get(index).copied().unwrap_or(SPACE_PRIMARY_WEIGHT);
        match left_weight.cmp(&right_weight) {
            Ordering::Equal => {}
            ordering => return ordering,
        }
    }
    Ordering::Equal
}

fn encode_weights(weights: &[u16]) -> Vec<u8> {
    let mut key = Vec::with_capacity(weights.len() * 2);
    for weight in weights {
        key.extend_from_slice(&weight.to_be_bytes());
    }
    key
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
