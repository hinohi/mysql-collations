//! Comparison helpers for PAD SPACE collations, which compare strings as if the
//! shorter one were padded with spaces.

use core::cmp::Ordering;

/// Compares two weight sequences, padding the shorter one with `space`.
pub(crate) fn compare<W: Ord + Copy>(
    left: impl IntoIterator<Item = W>,
    right: impl IntoIterator<Item = W>,
    space: W,
) -> Ordering {
    let mut left = left.into_iter();
    let mut right = right.into_iter();
    loop {
        let ordering = match (left.next(), right.next()) {
            (None, None) => return Ordering::Equal,
            (left_weight, right_weight) => left_weight
                .unwrap_or(space)
                .cmp(&right_weight.unwrap_or(space)),
        };
        if ordering.is_ne() {
            return ordering;
        }
    }
}

/// Removes trailing encoded `space` weights from a key made of weights that
/// are each `space.len()` bytes long, leaving no spare capacity.
pub(crate) fn trim_trailing(mut key: Vec<u8>, space: &[u8]) -> Vec<u8> {
    let mut len = key.len();
    while key[..len].ends_with(space) {
        len -= space.len();
    }
    key.truncate(len);
    key.shrink_to_fit();
    key
}

#[cfg(test)]
mod tests {
    use super::{compare, trim_trailing};
    use core::cmp::Ordering;

    const SPACE: u16 = 5;

    #[test]
    fn pads_the_shorter_sequence_with_space() {
        assert_eq!(compare([1], [1, SPACE, SPACE], SPACE), Ordering::Equal);
        assert_eq!(compare([1], [1, 4], SPACE), Ordering::Greater);
        assert_eq!(compare([1], [1, 6], SPACE), Ordering::Less);
        assert_eq!(compare([1, SPACE, 4], [1], SPACE), Ordering::Less);
    }

    #[test]
    fn trims_only_whole_trailing_space_weights() {
        assert_eq!(trim_trailing(vec![0, 1, 0, 5, 0, 5], &[0, 5]), vec![0, 1]);
        assert_eq!(trim_trailing(vec![0, 5, 0, 1], &[0, 5]), vec![0, 5, 0, 1]);
    }
}
