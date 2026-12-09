//! Implementation of MySQL `utf8mb4_bin` comparison semantics.

use core::cmp::Ordering;

use crate::Collation;

/// MySQL `utf8mb4_bin`.
///
/// Orders by Unicode scalar value. It is a PAD SPACE collation, so trailing
/// U+0020 spaces do not affect equality or ordering.
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4Bin;

impl Collation for Utf8mb4Bin {
    const NAME: &'static str = "utf8mb4_bin";

    fn sort_key(s: &str) -> Vec<u8> {
        Self::weight_string(s.trim_end_matches(' '))
    }

    fn weight_string(s: &str) -> Vec<u8> {
        let mut key = Vec::with_capacity(s.len() * 3);
        for ch in s.chars() {
            key.extend_from_slice(&u32::from(ch).to_be_bytes()[1..]);
        }
        key
    }

    fn compare(left: &str, right: &str) -> Ordering {
        compare_pad_space_weights(&scalar_weights(left), &scalar_weights(right))
    }
}

const PAD_SPACE: u32 = 0x20;

fn scalar_weights(s: &str) -> Vec<u32> {
    s.chars().map(u32::from).collect()
}

fn compare_pad_space_weights(left: &[u32], right: &[u32]) -> Ordering {
    let len = left.len().max(right.len());
    for index in 0..len {
        let left_weight = left.get(index).copied().unwrap_or(PAD_SPACE);
        let right_weight = right.get(index).copied().unwrap_or(PAD_SPACE);
        match left_weight.cmp(&right_weight) {
            Ordering::Equal => {}
            ordering => return ordering,
        }
    }
    Ordering::Equal
}

#[cfg(test)]
mod tests {
    use super::Utf8mb4Bin as C;
    use crate::Collation;
    use core::cmp::Ordering;

    #[test]
    fn encodes_scalar_values_as_three_byte_big_endian_weights() {
        assert_eq!(C::sort_key("A"), vec![0, 0, 0x41]);
        assert_eq!(C::sort_key("🍺"), vec![0x01, 0xf3, 0x7a]);
    }

    #[test]
    fn trims_only_ascii_space_for_pad_space_semantics() {
        assert_eq!(C::sort_key("a "), C::sort_key("a"));
        assert_ne!(C::weight_string("a "), C::weight_string("a"));
        assert_ne!(C::sort_key("a\u{00a0}"), C::sort_key("a"));
    }

    #[test]
    fn compares_with_virtual_pad_spaces() {
        assert_eq!(C::compare("a", "a "), Ordering::Equal);
        assert_eq!(C::compare("a", "a\t"), Ordering::Greater);
        assert_eq!(C::compare("a", "a\u{00a0}"), Ordering::Less);
    }
}
