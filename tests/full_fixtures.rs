use mysql_collations::{
    Collation, Utf8mb4_0900AiCi, Utf8mb4Bin, Utf8mb4GeneralCi, Utf8mb4UnicodeCi,
};
use serde::Deserialize;

const MYSQL_VERSION: &str = "8.4";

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
#[ignore = "requires full fixtures generated outside the repository"]
fn full_utf8mb4_bin_weights_match_mysql() {
    assert_weight_fixture_file::<Utf8mb4Bin>();
}

#[test]
#[ignore = "requires full fixtures generated outside the repository"]
fn full_utf8mb4_unicode_ci_weights_match_mysql() {
    assert_weight_fixture_file::<Utf8mb4UnicodeCi>();
}

#[test]
#[ignore = "requires full fixtures generated outside the repository"]
fn full_utf8mb4_0900_ai_ci_weights_match_mysql() {
    assert_weight_fixture_file::<Utf8mb4_0900AiCi>();
}

#[test]
#[ignore = "requires full fixtures generated outside the repository"]
fn full_utf8mb4_general_ci_weights_match_mysql() {
    assert_weight_fixture_file::<Utf8mb4GeneralCi>();
}

fn assert_weight_fixture_file<C: Collation>() {
    let root = std::env::var("MYSQL_COLLATIONS_FULL_FIXTURE_ROOT")
        .expect("MYSQL_COLLATIONS_FULL_FIXTURE_ROOT must point to the full fixture directory");
    let path = format!("{root}/{}.weights.jsonl", C::NAME);
    let content = std::fs::read_to_string(&path).expect("fixture file should be readable");
    for (line_index, line) in content.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }

        let fixture: WeightFixture =
            serde_json::from_str(line).expect("fixture line should be valid JSON");
        assert_eq!(fixture.mysql_version, MYSQL_VERSION);
        assert_eq!(fixture.collation, C::NAME);
        assert_eq!(
            fixture.text.as_bytes(),
            decode_hex(&fixture.utf8_hex),
            "{} utf8_hex fixture for line {} case {}",
            C::NAME,
            line_index + 1,
            fixture.case
        );

        assert_eq!(
            C::weight_string(&fixture.text),
            decode_hex(&fixture.weight_hex),
            "{} weight fixture for line {} case {} ({:?})",
            C::NAME,
            line_index + 1,
            fixture.case,
            fixture.text
        );
    }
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
