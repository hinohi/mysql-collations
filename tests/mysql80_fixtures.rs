use core::cmp::Ordering;
use std::collections::HashMap;

use mysql_collations::{Collation, Utf8mb4Bin, Utf8mb4UnicodeCi};
use serde::Deserialize;

const MYSQL80: &str = "8.0";

#[derive(Debug, Deserialize)]
struct PairFixture {
    cmp: i8,
    collation: String,
    eq: bool,
    left: String,
    mysql_version: String,
    right: String,
}

#[derive(Debug, Deserialize)]
struct WeightFixture {
    case: String,
    collation: String,
    mysql_version: String,
    text: String,
    utf8_hex: String,
    weight_hex: String,
}

#[test]
fn utf8mb4_bin_matches_mysql80_pair_fixtures() {
    assert_pair_fixtures::<Utf8mb4Bin>(
        "fixtures/mysql/8.0/utf8mb4_bin.weights.jsonl",
        "fixtures/mysql/8.0/utf8mb4_bin.pairs.jsonl",
    );
}

#[test]
fn utf8mb4_unicode_ci_matches_mysql80_pair_fixtures() {
    assert_pair_fixtures::<Utf8mb4UnicodeCi>(
        "fixtures/mysql/8.0/utf8mb4_unicode_ci.weights.jsonl",
        "fixtures/mysql/8.0/utf8mb4_unicode_ci.pairs.jsonl",
    );
}

#[test]
fn utf8mb4_bin_finite_sort_keys_match_mysql80_weights_except_pad_space_cases() {
    assert_weight_fixtures::<Utf8mb4Bin>("fixtures/mysql/8.0/utf8mb4_bin.weights.jsonl");
}

#[test]
fn utf8mb4_unicode_ci_finite_sort_keys_match_mysql80_weights_except_pad_space_cases() {
    assert_weight_fixtures::<Utf8mb4UnicodeCi>(
        "fixtures/mysql/8.0/utf8mb4_unicode_ci.weights.jsonl",
    );
}

fn assert_pair_fixtures<C: Collation>(weights_path: &str, pairs_path: &str) {
    let cases = load_weight_fixtures(weights_path)
        .into_iter()
        .map(|fixture| (fixture.case, fixture.text))
        .collect::<HashMap<_, _>>();

    for fixture in load_pair_fixtures(pairs_path) {
        assert_fixture_header::<C>(&fixture.mysql_version, &fixture.collation);

        let left = &cases[&fixture.left];
        let right = &cases[&fixture.right];
        let expected_ordering = mysql_cmp_to_ordering(fixture.cmp);

        assert_eq!(
            C::eq(left, right),
            fixture.eq,
            "{} equality for case {} ({left:?}) and {} ({right:?})",
            C::NAME,
            fixture.left,
            fixture.right
        );
        assert_eq!(
            C::compare(left, right),
            expected_ordering,
            "{} ordering for case {} ({left:?}) and {} ({right:?})",
            C::NAME,
            fixture.left,
            fixture.right
        );
    }
}

fn assert_weight_fixtures<C: Collation>(path: &str) {
    for fixture in load_weight_fixtures(path) {
        assert_fixture_header::<C>(&fixture.mysql_version, &fixture.collation);
        assert_eq!(
            fixture.text.as_bytes(),
            decode_hex(&fixture.utf8_hex),
            "{} utf8_hex fixture for case {}",
            C::NAME,
            fixture.case
        );

        if is_pad_space_weight_case::<C>(&fixture) {
            continue;
        }

        assert_eq!(
            C::sort_key(&fixture.text),
            decode_hex(&fixture.weight_hex),
            "{} weight fixture for case {} ({:?})",
            C::NAME,
            fixture.case,
            fixture.text
        );
    }
}

fn load_pair_fixtures(path: &str) -> Vec<PairFixture> {
    load_jsonl(path)
}

fn load_weight_fixtures(path: &str) -> Vec<WeightFixture> {
    load_jsonl(path)
}

fn load_jsonl<T: for<'de> Deserialize<'de>>(path: &str) -> Vec<T> {
    let content = std::fs::read_to_string(path).expect("fixture file should be readable");
    content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("fixture line should be valid JSON"))
        .collect()
}

fn assert_fixture_header<C: Collation>(mysql_version: &str, collation: &str) {
    assert_eq!(mysql_version, MYSQL80);
    assert_eq!(collation, C::NAME);
}

fn mysql_cmp_to_ordering(value: i8) -> Ordering {
    value.cmp(&0)
}

fn decode_hex(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0, "hex strings must have even length");
    hex.as_bytes()
        .chunks(2)
        .map(|chunk| {
            let high = hex_digit(chunk[0]);
            let low = hex_digit(chunk[1]);
            (high << 4) | low
        })
        .collect()
}

fn hex_digit(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        b'A'..=b'F' => byte - b'A' + 10,
        _ => panic!("invalid hex digit: {byte}"),
    }
}

fn is_pad_space_weight_case<C: Collation>(fixture: &WeightFixture) -> bool {
    match C::NAME {
        "utf8mb4_bin" => fixture.text.ends_with(' '),
        "utf8mb4_unicode_ci" => fixture.text.ends_with(' ') || fixture.text.ends_with('\u{00a0}'),
        _ => false,
    }
}
