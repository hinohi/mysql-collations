//! Implementation of MySQL `utf8mb4_0900_ai_ci` comparison semantics.

use core::cmp::Ordering;

use crate::generated::uca900;
use crate::uca::ComputedWeights;
use crate::{Collation, encode_weights};

/// MySQL `utf8mb4_0900_ai_ci`.
///
/// Uses UCA 9.0.0 DUCET primary weights per code point without DUCET
/// contractions. It is a NO PAD collation, so trailing spaces are significant
/// and the sort key equals the `WEIGHT_STRING()` bytes.
///
/// ```
/// use mysql_collations::{Collation, Utf8mb4_0900AiCi};
///
/// assert!(Utf8mb4_0900AiCi::eq("ß", "ss"));
/// assert!(!Utf8mb4_0900AiCi::eq("🍣", "🍺"));
/// assert!(!Utf8mb4_0900AiCi::eq("abc", "abc "));
/// assert_eq!(Utf8mb4_0900AiCi::sort_key("a"), Utf8mb4_0900AiCi::weight_string("a"));
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4_0900AiCi;

impl Collation for Utf8mb4_0900AiCi {
    const NAME: &'static str = "utf8mb4_0900_ai_ci";

    fn sort_key(s: &str) -> Vec<u8> {
        encode_weights(weights(s), s.len() * 2)
    }

    fn compare(left: &str, right: &str) -> Ordering {
        weights(left).cmp(weights(right))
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

fn weights(s: &str) -> impl Iterator<Item = u16> {
    uca900::TABLE.weights(s, computed_weights)
}

/// Returns the weights of a code point without table weights: those of the
/// conjoining jamo of a Hangul syllable, or implicit weights.
fn computed_weights(codepoint: u32) -> ComputedWeights {
    if (HANGUL_SYLLABLE_FIRST..=HANGUL_SYLLABLE_LAST).contains(&codepoint) {
        return hangul_weights(codepoint - HANGUL_SYLLABLE_FIRST);
    }
    if (TANGUT_FIRST..=TANGUT_LAST).contains(&codepoint) {
        let trail = ((codepoint - TANGUT_FIRST) | 0x8000) as u16;
        return [0xFB00, trail, 0];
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
        0,
    ]
}

/// Returns the weights of the conjoining jamo that a Hangul syllable
/// decomposes into. Each of those jamo has a single weight.
fn hangul_weights(syllable_index: u32) -> ComputedWeights {
    let l = syllable_index / (HANGUL_V_COUNT * HANGUL_T_COUNT);
    let v = (syllable_index % (HANGUL_V_COUNT * HANGUL_T_COUNT)) / HANGUL_T_COUNT;
    let t = syllable_index % HANGUL_T_COUNT;
    let trail = match t {
        0 => 0,
        t => uca900::TABLE.single_weight(HANGUL_T_BASE + t),
    };
    [
        uca900::TABLE.single_weight(HANGUL_L_BASE + l),
        uca900::TABLE.single_weight(HANGUL_V_BASE + v),
        trail,
    ]
}

fn is_core_han(codepoint: u32) -> bool {
    (0x4E00..=0x9FD5).contains(&codepoint) || CORE_HAN_COMPATIBILITY.contains(&codepoint)
}

#[cfg(test)]
mod tests {
    use super::Utf8mb4_0900AiCi as C;
    use crate::Collation;
    use core::cmp::Ordering;

    #[test]
    fn ignores_accents_and_case() {
        assert_eq!(C::sort_key("a"), C::sort_key("A"));
        assert_eq!(C::sort_key("a"), C::sort_key("á"));
        assert_eq!(C::sort_key("ä"), C::sort_key("a\u{0308}"));
        assert_eq!(C::sort_key("ß"), C::sort_key("ss"));
    }

    #[test]
    fn uses_no_pad_semantics() {
        assert_ne!(C::sort_key("a "), C::sort_key("a"));
        assert_eq!(C::compare("a", "a "), Ordering::Less);
    }

    #[test]
    fn decomposes_hangul_syllables() {
        assert_eq!(C::sort_key("가"), C::sort_key("\u{1100}\u{1161}"));
        assert_eq!(C::sort_key("각"), C::sort_key("\u{1100}\u{1161}\u{11A8}"));
    }

    #[test]
    fn weighs_every_hangul_syllable_as_its_jamo() {
        for index in 0..=0xD7AF - 0xAC00 {
            let syllable = char::from_u32(0xAC00 + index).unwrap();
            let mut jamo = String::new();
            jamo.push(char::from_u32(0x1100 + index / (21 * 28)).unwrap());
            jamo.push(char::from_u32(0x1161 + index % (21 * 28) / 28).unwrap());
            if index % 28 != 0 {
                jamo.push(char::from_u32(0x11A7 + index % 28).unwrap());
            }
            assert_eq!(
                C::weight_string(&syllable.to_string()),
                C::weight_string(&jamo)
            );
        }
    }

    #[test]
    fn does_not_apply_ducet_contractions() {
        assert_eq!(C::weight_string("l\u{00B7}"), vec![0x1D, 0x77, 0x02, 0x8B]);
    }

    #[test]
    fn uses_implicit_weights() {
        assert_eq!(C::weight_string("水"), vec![0xFB, 0x40, 0xEC, 0x34]);
        assert_eq!(C::weight_string("\u{20000}"), vec![0xFB, 0x84, 0x80, 0x00]);
        assert_eq!(C::weight_string("\u{17000}"), vec![0xFB, 0x00, 0x80, 0x00]);
        assert_eq!(C::weight_string("\u{10FFFF}"), vec![0xFB, 0xE1, 0xFF, 0xFF]);
    }

    #[test]
    fn weights_emoji() {
        assert_ne!(C::sort_key("🍣"), C::sort_key("🍺"));
    }
}
