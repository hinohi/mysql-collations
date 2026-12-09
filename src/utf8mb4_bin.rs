//! Implementation of MySQL `utf8mb4_bin` comparison semantics.

use core::cmp::Ordering;

use crate::Collation;

/// MySQL `utf8mb4_bin`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4Bin;

impl Collation for Utf8mb4Bin {
    const NAME: &'static str = "utf8mb4_bin";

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

const PAD_SPACE: u32 = 0x20;

/// Returns a comparison key for `utf8mb4_bin`.
///
/// MySQL non-binary string collations use PAD SPACE semantics by default, so
/// trailing U+0020 spaces do not affect equality or ordering. After trimming
/// those trailing spaces, `utf8mb4_bin` orders by Unicode scalar value.
fn sort_key(s: &str) -> Vec<u8> {
    let trimmed = s.trim_end_matches(' ');
    weight_string(trimmed)
}

/// Returns MySQL `WEIGHT_STRING()`-style bytes for `utf8mb4_bin`.
fn weight_string(s: &str) -> Vec<u8> {
    let mut key = Vec::with_capacity(s.len() * 3);

    for ch in s.chars() {
        append_weight(&mut key, ch as u32);
    }

    key
}

fn append_weight(key: &mut Vec<u8>, weight: u32) {
    let bytes = weight.to_be_bytes();
    key.extend_from_slice(&bytes[1..]);
}

/// Compares two strings using `utf8mb4_bin`.
fn compare(left: &str, right: &str) -> Ordering {
    let left_weights = scalar_weights(left);
    let right_weights = scalar_weights(right);
    compare_pad_space_weights(&left_weights, &right_weights)
}

fn scalar_weights(s: &str) -> Vec<u32> {
    let mut weights: Vec<u32> = s.chars().map(|ch| ch as u32).collect();
    trim_pad_space_weights(&mut weights);
    weights
}

fn trim_pad_space_weights(weights: &mut Vec<u32>) {
    while weights.last() == Some(&PAD_SPACE) {
        weights.pop();
    }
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
    use super::{compare, sort_key, weight_string};
    use core::cmp::Ordering;

    #[test]
    fn encodes_scalar_values_as_three_byte_big_endian_weights() {
        assert_eq!(sort_key("A"), vec![0, 0, 0x41]);
        assert_eq!(sort_key("🍺"), vec![0x01, 0xf3, 0x7a]);
    }

    #[test]
    fn trims_only_ascii_space_for_pad_space_semantics() {
        assert_eq!(sort_key("a "), sort_key("a"));
        assert_ne!(weight_string("a "), weight_string("a"));
        assert_ne!(sort_key("a\u{00a0}"), sort_key("a"));
    }

    #[test]
    fn compares_with_virtual_pad_spaces() {
        assert_eq!(compare("a", "a "), Ordering::Equal);
        assert_eq!(compare("a", "a\t"), Ordering::Greater);
        assert_eq!(compare("a", "a\u{00a0}"), Ordering::Less);
    }
}
