//! Implementation of MySQL `utf8mb4_unicode_ci` comparison semantics.

use core::cmp::Ordering;

use crate::generated::uca400;

pub const NAME: &str = "utf8mb4_unicode_ci";

const SPACE_PRIMARY_WEIGHT: u16 = 0x0209;
const UNKNOWN_PRIMARY_WEIGHT: u16 = 0xFFFD;

/// Returns a comparison key for `utf8mb4_unicode_ci`.
///
/// MySQL `utf8mb4_unicode_ci` is based on UCA 4.0.0 primary weights. Secondary
/// and tertiary weights are intentionally ignored for accent-insensitive and
/// case-insensitive comparison. Trailing U+0020 spaces are trimmed for PAD
/// SPACE semantics.
pub fn sort_key(s: &str) -> Vec<u8> {
    encode_weights(&weights(s))
}

/// Compares two strings using `utf8mb4_unicode_ci`.
pub fn compare(left: &str, right: &str) -> Ordering {
    compare_pad_space_weights(&weights(left), &weights(right))
}

fn weights(s: &str) -> Vec<u16> {
    let chars: Vec<char> = s.chars().collect();
    let mut weights = Vec::with_capacity(chars.len());
    let mut index = 0;

    while index < chars.len() {
        if let Some((matched_len, matched_weights)) = match_sequence(&chars[index..]) {
            weights.extend_from_slice(matched_weights);
            index += matched_len;
            continue;
        }

        if let Some(single_weights) = lookup_single(chars[index]) {
            weights.extend_from_slice(single_weights);
        } else {
            append_implicit_or_unknown_weight(&mut weights, chars[index]);
        }
        index += 1;
    }

    trim_pad_space_weights(&mut weights);
    weights
}

fn lookup_single(ch: char) -> Option<&'static [u16]> {
    let codepoint = ch as u32;
    uca400::SINGLETONS
        .binary_search_by_key(&codepoint, |(candidate, _)| *candidate)
        .ok()
        .map(|index| uca400::SINGLETONS[index].1)
}

fn match_sequence(chars: &[char]) -> Option<(usize, &'static [u16])> {
    for (codepoints, weights) in uca400::SEQUENCES {
        if chars.len() < codepoints.len() {
            continue;
        }

        let matches = codepoints
            .iter()
            .copied()
            .zip(chars.iter().copied())
            .all(|(expected, actual)| expected == actual as u32);

        if matches {
            return Some((codepoints.len(), weights));
        }
    }

    None
}

fn append_implicit_or_unknown_weight(weights: &mut Vec<u16>, ch: char) {
    let codepoint = ch as u32;
    if is_bmp_cjk_implicit(codepoint) {
        weights.push(0xFB40);
        weights.push((codepoint + 0x8000) as u16);
    } else {
        weights.push(UNKNOWN_PRIMARY_WEIGHT);
    }
}

fn is_bmp_cjk_implicit(codepoint: u32) -> bool {
    (0x3400..=0x4DB5).contains(&codepoint) || (0x4E00..=0x9FA5).contains(&codepoint)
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
    use super::{compare, sort_key};
    use core::cmp::Ordering;

    #[test]
    fn ignores_secondary_and_tertiary_weights() {
        assert_eq!(sort_key("a"), sort_key("A"));
        assert_eq!(sort_key("a"), sort_key("á"));
        assert_eq!(sort_key("ä"), sort_key("a\u{0308}"));
    }

    #[test]
    fn supports_expansion_weights() {
        assert_eq!(sort_key("ß"), sort_key("ss"));
    }

    #[test]
    fn supports_bmp_cjk_implicit_weights() {
        assert_eq!(sort_key("水"), vec![0xFB, 0x40, 0xEC, 0x34]);
    }

    #[test]
    fn trims_trailing_collation_spaces_for_pad_space_semantics() {
        assert_eq!(sort_key("a "), sort_key("a"));
        assert_eq!(sort_key("a\u{00a0}"), sort_key("a"));
        assert_ne!(sort_key("a\t"), sort_key("a"));
    }

    #[test]
    fn compares_with_virtual_pad_spaces() {
        assert_eq!(compare("a", "a "), Ordering::Equal);
        assert_eq!(compare("a", "a\u{00a0}"), Ordering::Equal);
        assert_eq!(compare("a", "a\t"), Ordering::Greater);
    }

    #[test]
    fn maps_uca400_unknown_characters_to_replacement_weight() {
        assert_eq!(sort_key("🍣"), sort_key("🍺"));
        assert_ne!(sort_key("🍣"), sort_key(""));
    }
}
