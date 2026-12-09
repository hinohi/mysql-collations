//! Implementation of MySQL `utf8mb4_0900_ai_ci` comparison semantics.

use core::cmp::Ordering;

use crate::Collation;
use crate::generated::uca900;

/// MySQL `utf8mb4_0900_ai_ci`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4_0900AiCi;

impl Collation for Utf8mb4_0900AiCi {
    const NAME: &'static str = "utf8mb4_0900_ai_ci";

    fn sort_key(s: &str) -> Vec<u8> {
        sort_key(s)
    }

    fn compare(left: &str, right: &str) -> Ordering {
        compare(left, right)
    }
}

const HANGUL_SYLLABLE_FIRST: u32 = 0xAC00;
/// MySQL decomposes the whole U+AC00..U+D7AF block, including the unassigned
/// tail after U+D7A3.
const HANGUL_SYLLABLE_LAST: u32 = 0xD7AF;
const HANGUL_L_BASE: u32 = 0x1100;
const HANGUL_V_BASE: u32 = 0x1161;
const HANGUL_T_BASE: u32 = 0x11A7;
const HANGUL_V_COUNT: u32 = 21;
const HANGUL_T_COUNT: u32 = 28;

const TANGUT_FIRST: u32 = 0x17000;
const TANGUT_LAST: u32 = 0x18AFF;

/// Unicode 9.0 Unified_Ideograph code points in the CJK Compatibility
/// Ideographs block.
const CORE_HAN_COMPATIBILITY: &[u32] = &[
    0xFA0E, 0xFA0F, 0xFA11, 0xFA13, 0xFA14, 0xFA1F, 0xFA21, 0xFA23, 0xFA24, 0xFA27, 0xFA28, 0xFA29,
];

/// Unicode 9.0 CJK Unified Ideographs extension ranges.
const HAN_EXTENSIONS: &[(u32, u32)] = &[
    (0x3400, 0x4DB5),
    (0x20000, 0x2A6D6),
    (0x2A700, 0x2B734),
    (0x2B740, 0x2B81D),
    (0x2B820, 0x2CEA1),
];

/// Returns a comparison key for `utf8mb4_0900_ai_ci`.
///
/// MySQL `utf8mb4_0900_ai_ci` uses UCA 9.0.0 DUCET primary weights per code
/// point without DUCET contractions. It is a NO PAD collation, so trailing
/// spaces are significant and the key equals [`weight_string`].
fn sort_key(s: &str) -> Vec<u8> {
    weight_string(s)
}

/// Returns MySQL `WEIGHT_STRING()`-style bytes for `utf8mb4_0900_ai_ci`.
fn weight_string(s: &str) -> Vec<u8> {
    let mut key = Vec::with_capacity(s.len() * 2);
    for weight in weights(s) {
        key.extend_from_slice(&weight.to_be_bytes());
    }
    key
}

/// Compares two strings using `utf8mb4_0900_ai_ci`.
fn compare(left: &str, right: &str) -> Ordering {
    weights(left).cmp(&weights(right))
}

fn weights(s: &str) -> Vec<u16> {
    let mut weights = Vec::with_capacity(s.len());
    for ch in s.chars() {
        let codepoint = ch as u32;
        if (HANGUL_SYLLABLE_FIRST..=HANGUL_SYLLABLE_LAST).contains(&codepoint) {
            append_hangul_weights(&mut weights, codepoint);
        } else {
            append_codepoint_weights(&mut weights, codepoint);
        }
    }
    weights
}

fn append_hangul_weights(weights: &mut Vec<u16>, codepoint: u32) {
    let index = codepoint - HANGUL_SYLLABLE_FIRST;
    let l = HANGUL_L_BASE + index / (HANGUL_V_COUNT * HANGUL_T_COUNT);
    let v = HANGUL_V_BASE + (index % (HANGUL_V_COUNT * HANGUL_T_COUNT)) / HANGUL_T_COUNT;
    let t = HANGUL_T_BASE + index % HANGUL_T_COUNT;

    append_codepoint_weights(weights, l);
    append_codepoint_weights(weights, v);
    if t != HANGUL_T_BASE {
        append_codepoint_weights(weights, t);
    }
}

fn append_codepoint_weights(weights: &mut Vec<u16>, codepoint: u32) {
    match uca900::SINGLETONS.binary_search_by_key(&codepoint, |(candidate, _)| *candidate) {
        Ok(index) => weights.extend_from_slice(uca900::SINGLETONS[index].1),
        Err(_) => weights.extend_from_slice(&implicit_weights(codepoint)),
    }
}

fn implicit_weights(codepoint: u32) -> [u16; 2] {
    if (TANGUT_FIRST..=TANGUT_LAST).contains(&codepoint) {
        return [0xFB00, ((codepoint - TANGUT_FIRST) | 0x8000) as u16];
    }

    let base = if is_core_han(codepoint) {
        0xFB40
    } else if HAN_EXTENSIONS
        .iter()
        .any(|(first, last)| (*first..=*last).contains(&codepoint))
    {
        0xFB80
    } else {
        0xFBC0
    };

    [
        base + (codepoint >> 15) as u16,
        ((codepoint & 0x7FFF) | 0x8000) as u16,
    ]
}

fn is_core_han(codepoint: u32) -> bool {
    (0x4E00..=0x9FD5).contains(&codepoint) || CORE_HAN_COMPATIBILITY.contains(&codepoint)
}

#[cfg(test)]
mod tests {
    use super::{compare, sort_key, weight_string};
    use core::cmp::Ordering;

    #[test]
    fn ignores_accents_and_case() {
        assert_eq!(sort_key("a"), sort_key("A"));
        assert_eq!(sort_key("a"), sort_key("á"));
        assert_eq!(sort_key("ä"), sort_key("a\u{0308}"));
        assert_eq!(sort_key("ß"), sort_key("ss"));
    }

    #[test]
    fn uses_no_pad_semantics() {
        assert_ne!(sort_key("a "), sort_key("a"));
        assert_eq!(compare("a", "a "), Ordering::Less);
    }

    #[test]
    fn decomposes_hangul_syllables() {
        assert_eq!(sort_key("가"), sort_key("\u{1100}\u{1161}"));
        assert_eq!(sort_key("각"), sort_key("\u{1100}\u{1161}\u{11A8}"));
    }

    #[test]
    fn does_not_apply_ducet_contractions() {
        assert_eq!(weight_string("l\u{00B7}"), vec![0x1D, 0x77, 0x02, 0x8B]);
    }

    #[test]
    fn uses_implicit_weights() {
        assert_eq!(weight_string("水"), vec![0xFB, 0x40, 0xEC, 0x34]);
        assert_eq!(weight_string("\u{20000}"), vec![0xFB, 0x84, 0x80, 0x00]);
        assert_eq!(weight_string("\u{17000}"), vec![0xFB, 0x00, 0x80, 0x00]);
        assert_eq!(weight_string("\u{10FFFF}"), vec![0xFB, 0xE1, 0xFF, 0xFF]);
    }

    #[test]
    fn weights_emoji() {
        assert_ne!(sort_key("🍣"), sort_key("🍺"));
    }
}
