use core::cmp::Ordering;

use mysql_collations::{Collation, Utf8mb4Bin, Utf8mb4UnicodeCi};

#[test]
fn utf8mb4_bin_matches_mysql80_smoke_pairs() {
    assert_mysql_pairs::<Utf8mb4Bin>(&[
        ("", " ", true, Ordering::Equal),
        ("a", "a ", true, Ordering::Equal),
        ("a", "a\t", false, Ordering::Greater),
        ("a", "a\u{00a0}", false, Ordering::Less),
        ("a", "A", false, Ordering::Greater),
        ("ß", "ss", false, Ordering::Greater),
        ("ä", "a\u{0308}", false, Ordering::Greater),
        ("æ", "ae", false, Ordering::Greater),
        ("🍣", "🍺", false, Ordering::Less),
        ("あ", "ア", false, Ordering::Less),
        ("ア", "ｱ", false, Ordering::Less),
    ]);
}

#[test]
fn utf8mb4_unicode_ci_matches_mysql80_smoke_pairs() {
    assert_mysql_pairs::<Utf8mb4UnicodeCi>(&[
        ("", " ", true, Ordering::Equal),
        ("a", "a ", true, Ordering::Equal),
        ("a", "a\t", false, Ordering::Greater),
        ("a", "a\u{00a0}", true, Ordering::Equal),
        ("a", "A", true, Ordering::Equal),
        ("ß", "ss", true, Ordering::Equal),
        ("ä", "a\u{0308}", true, Ordering::Equal),
        ("æ", "ae", false, Ordering::Greater),
        ("🍣", "🍺", true, Ordering::Equal),
        ("あ", "ア", true, Ordering::Equal),
        ("ア", "ｱ", true, Ordering::Equal),
    ]);
}

fn assert_mysql_pairs<C: Collation>(cases: &[(&str, &str, bool, Ordering)]) {
    for (left, right, expected_eq, expected_ordering) in cases {
        assert_eq!(
            C::eq(left, right),
            *expected_eq,
            "{} equality for {left:?} and {right:?}",
            C::NAME
        );
        assert_eq!(
            C::compare(left, right),
            *expected_ordering,
            "{} ordering for {left:?} and {right:?}",
            C::NAME
        );
    }
}
