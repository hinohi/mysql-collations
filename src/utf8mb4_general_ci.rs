//! Implementation of MySQL `utf8mb4_general_ci` comparison semantics.

use core::cmp::Ordering;

use crate::Collation;
use crate::generated::general_ci;

/// MySQL `utf8mb4_general_ci`.
///
/// Each character weighs as one 16-bit value: the uppercase form of its base
/// letter for BMP characters, and U+FFFD for supplementary characters. It is a
/// PAD SPACE collation, so trailing U+0020 spaces do not affect equality or
/// ordering.
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4GeneralCi;

impl Collation for Utf8mb4GeneralCi {
    const NAME: &'static str = "utf8mb4_general_ci";

    fn sort_key(s: &str) -> Vec<u8> {
        let mut weights = weights(s);
        while weights.last() == Some(&SPACE_WEIGHT) {
            weights.pop();
        }
        encode_weights(&weights)
    }

    fn weight_string(s: &str) -> Vec<u8> {
        encode_weights(&weights(s))
    }

    fn compare(left: &str, right: &str) -> Ordering {
        let left = weights(left);
        let right = weights(right);
        let len = left.len().max(right.len());
        for index in 0..len {
            let left_weight = left.get(index).copied().unwrap_or(SPACE_WEIGHT);
            let right_weight = right.get(index).copied().unwrap_or(SPACE_WEIGHT);
            match left_weight.cmp(&right_weight) {
                Ordering::Equal => {}
                ordering => return ordering,
            }
        }
        Ordering::Equal
    }
}

const SPACE_WEIGHT: u16 = 0x0020;
const SUPPLEMENTARY_WEIGHT: u16 = 0xFFFD;

fn weights(s: &str) -> Vec<u16> {
    s.chars().map(weight).collect()
}

fn weight(ch: char) -> u16 {
    let Ok(codepoint) = u16::try_from(ch as u32) else {
        return SUPPLEMENTARY_WEIGHT;
    };
    match general_ci::WEIGHTS.binary_search_by_key(&codepoint, |(candidate, _)| *candidate) {
        Ok(index) => general_ci::WEIGHTS[index].1,
        Err(_) => codepoint,
    }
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
