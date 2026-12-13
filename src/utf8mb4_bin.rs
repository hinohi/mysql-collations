//! Implementation of MySQL `utf8mb4_bin` comparison semantics.

use core::cmp::Ordering;

use crate::{Collation, pad_space};

/// MySQL `utf8mb4_bin`.
///
/// Orders by Unicode scalar value. It is a PAD SPACE collation, so trailing
/// U+0020 spaces do not affect equality or ordering.
///
/// ```
/// use core::cmp::Ordering;
/// use mysql_collations::{Collation, Utf8mb4Bin};
///
/// assert_eq!(Utf8mb4Bin::compare("A", "a"), Ordering::Less);
/// assert!(Utf8mb4Bin::eq("abc", "abc  "));
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8mb4Bin;

impl Collation for Utf8mb4Bin {
    const NAME: &'static str = "utf8mb4_bin";

    fn sort_key(s: &str) -> Vec<u8> {
        Self::weight_string(s.trim_end_matches(' '))
    }

    fn weight_string(s: &str) -> Vec<u8> {
        let mut key = Vec::with_capacity(s.chars().count() * 3);
        for ch in s.chars() {
            key.extend_from_slice(&u32::from(ch).to_be_bytes()[1..]);
        }
        key
    }

    fn compare(left: &str, right: &str) -> Ordering {
        pad_space::compare(left.chars(), right.chars(), ' ')
    }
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
