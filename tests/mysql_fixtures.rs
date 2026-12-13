use core::cmp::Ordering;
use std::collections::HashMap;

use mysql_collations::{
    Collation, Utf8mb4_0900AiCi, Utf8mb4Bin, Utf8mb4GeneralCi, Utf8mb4UnicodeCi,
};
use serde::Deserialize;

/// MySQL versions with checked-in fixtures. MySQL 5.7 has no
/// `utf8mb4_0900_ai_ci`.
const MYSQL_VERSIONS: &[&str] = &["5.7", "8.0", "8.4", "9.7"];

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
fn utf8mb4_bin_matches_mysql() {
    assert_fixtures::<Utf8mb4Bin>();
}

#[test]
fn utf8mb4_unicode_ci_matches_mysql() {
    assert_fixtures::<Utf8mb4UnicodeCi>();
}

#[test]
fn utf8mb4_0900_ai_ci_matches_mysql() {
    assert_fixtures::<Utf8mb4_0900AiCi>();
}

#[test]
fn utf8mb4_general_ci_matches_mysql() {
    assert_fixtures::<Utf8mb4GeneralCi>();
}

fn assert_fixtures<C: Collation>() {
    let mut checked = 0;
    for version in MYSQL_VERSIONS {
        if std::path::Path::new(&fixture_path(version, C::NAME, "weights")).exists() {
            assert_weight_string_fixtures::<C>(version);
            assert_pair_fixtures::<C>(version);
            checked += 1;
        }
    }
    assert!(checked > 0, "no fixtures for {}", C::NAME);
}

fn assert_pair_fixtures<C: Collation>(version: &str) {
    let weights_path = fixture_path(version, C::NAME, "weights");
    let pairs_path = fixture_path(version, C::NAME, "pairs");
    let cases = load_weight_fixtures(weights_path)
        .into_iter()
        .map(|fixture| (fixture.case, fixture.text))
        .collect::<HashMap<_, _>>();

    for fixture in load_pair_fixtures(pairs_path) {
        assert_fixture_header::<C>(version, &fixture.mysql_version, &fixture.collation);

        let left = &cases[&fixture.left];
        let right = &cases[&fixture.right];
        let expected_ordering = mysql_cmp_to_ordering(fixture.cmp);

        assert_eq!(
            C::eq(left, right),
            fixture.eq,
            "MySQL {version} {} equality for case {} ({left:?}) and {} ({right:?})",
            C::NAME,
            fixture.left,
            fixture.right
        );
        assert_eq!(
            C::compare(left, right),
            expected_ordering,
            "MySQL {version} {} ordering for case {} ({left:?}) and {} ({right:?})",
            C::NAME,
            fixture.left,
            fixture.right
        );
    }
}

fn assert_weight_string_fixtures<C: Collation>(version: &str) {
    let path = fixture_path(version, C::NAME, "weights");
    for fixture in load_weight_fixtures(path) {
        assert_fixture_header::<C>(version, &fixture.mysql_version, &fixture.collation);
        assert_eq!(
            fixture.text.as_bytes(),
            decode_hex(&fixture.utf8_hex),
            "{} utf8_hex fixture for case {}",
            C::NAME,
            fixture.case
        );

        assert_eq!(
            C::weight_string(&fixture.text),
            decode_hex(&fixture.weight_hex),
            "MySQL {version} {} weight fixture for case {} ({:?})",
            C::NAME,
            fixture.case,
            fixture.text
        );
    }
}

fn load_pair_fixtures(path: String) -> Vec<PairFixture> {
    load_jsonl(path)
}

fn load_weight_fixtures(path: String) -> Vec<WeightFixture> {
    load_jsonl(path)
}

fn load_jsonl<T: for<'de> Deserialize<'de>>(path: String) -> Vec<T> {
    let content = std::fs::read_to_string(&path).expect("fixture file should be readable");
    content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("fixture line should be valid JSON"))
        .collect()
}

fn assert_fixture_header<C: Collation>(version: &str, mysql_version: &str, collation: &str) {
    assert_eq!(mysql_version, version);
    assert_eq!(collation, C::NAME);
}

fn fixture_path(version: &str, collation: &str, kind: &str) -> String {
    format!("fixtures/mysql/{version}/{collation}.{kind}.jsonl")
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
