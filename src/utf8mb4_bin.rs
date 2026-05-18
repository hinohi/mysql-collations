//! Implementation of MySQL `utf8mb4_bin` comparison semantics.

/// Returns a comparison key for `utf8mb4_bin`.
///
/// MySQL non-binary string collations use PAD SPACE semantics by default, so
/// trailing U+0020 spaces do not affect equality or ordering. After trimming
/// those trailing spaces, `utf8mb4_bin` orders by Unicode scalar value.
pub fn sort_key(s: &str) -> Vec<u8> {
    let trimmed = s.trim_end_matches(' ');
    let mut key = Vec::with_capacity(trimmed.len() * 4);

    for ch in trimmed.chars() {
        key.extend_from_slice(&(ch as u32).to_be_bytes());
    }

    key
}

#[cfg(test)]
mod tests {
    use super::sort_key;

    #[test]
    fn encodes_scalar_values_big_endian() {
        assert_eq!(sort_key("A"), vec![0, 0, 0, 0x41]);
        assert_eq!(sort_key("🍺"), vec![0, 0x01, 0xf3, 0x7a]);
    }

    #[test]
    fn trims_only_ascii_space_for_pad_space_semantics() {
        assert_eq!(sort_key("a "), sort_key("a"));
        assert_ne!(sort_key("a\u{00a0}"), sort_key("a"));
    }
}
