//! Implementation of MySQL `utf8mb4_general_ci` comparison semantics.

use core::cmp::Ordering;

use crate::Collation;
use crate::generated::general_ci;

/// MySQL `utf8mb4_general_ci`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4GeneralCi;

impl Collation for Utf8mb4GeneralCi {
    const NAME: &'static str = "utf8mb4_general_ci";

    fn sort_key(s: &str) -> Vec<u8> {
        sort_key(s)
    }

    fn weight_string(s: &str) -> Vec<u8> {
        weight_string(s)
    }

    fn compare(left: &str, right: &str) -> Ordering {
        compare(left, right)
    }
}

const SPACE_WEIGHT: u16 = 0x0020;
const SUPPLEMENTARY_WEIGHT: u16 = 0xFFFD;

/// Returns a comparison key for `utf8mb4_general_ci`.
///
/// Each character weighs as one 16-bit value: the uppercase form of its base
/// letter for BMP characters, and U+FFFD for supplementary characters.
/// Trailing U+0020 weights are trimmed for PAD SPACE semantics.
fn sort_key(s: &str) -> Vec<u8> {
    let mut weights = weights(s);
    while weights.last() == Some(&SPACE_WEIGHT) {
        weights.pop();
    }
    encode_weights(&weights)
}

/// Returns MySQL `WEIGHT_STRING()`-style bytes for `utf8mb4_general_ci`.
fn weight_string(s: &str) -> Vec<u8> {
    encode_weights(&weights(s))
}

/// Compares two strings using `utf8mb4_general_ci`.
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
    use super::{compare, sort_key, weight_string};
    use core::cmp::Ordering;

    #[test]
    fn folds_case_and_accents_per_character() {
        assert_eq!(sort_key("a"), sort_key("A"));
        assert_eq!(sort_key("ä"), sort_key("A"));
        assert_eq!(sort_key("ß"), sort_key("s"));
        assert_ne!(sort_key("ß"), sort_key("ss"));
        assert_ne!(sort_key("ä"), sort_key("a\u{0308}"));
    }

    #[test]
    fn keeps_cyrillic_short_i_distinct() {
        assert_eq!(sort_key("й"), sort_key("Й"));
        assert_ne!(sort_key("й"), sort_key("и"));
        assert_eq!(sort_key("ё"), sort_key("е"));
    }

    #[test]
    fn maps_supplementary_characters_to_replacement_weight() {
        assert_eq!(weight_string("🍣"), vec![0xFF, 0xFD]);
        assert_eq!(sort_key("🍣"), sort_key("🍺"));
    }

    #[test]
    fn uses_pad_space_semantics() {
        assert_eq!(sort_key("a "), sort_key("a"));
        assert_ne!(weight_string("a "), weight_string("a"));
        assert_eq!(compare("a", "a "), Ordering::Equal);
        assert_eq!(compare("a", "a\t"), Ordering::Greater);
    }
}
