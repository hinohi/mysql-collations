use mysql_collations::{Collation, Utf8mb4Bin, Utf8mb4UnicodeCi};
use serde::Deserialize;

const MYSQL_VERSIONS: &[&str] = &["5.7", "8.0"];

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
fn full_utf8mb4_unicode_ci_weights_match_mysql() {
    let root = std::env::var("MYSQL_COLLATIONS_FULL_FIXTURE_ROOT")
        .expect("MYSQL_COLLATIONS_FULL_FIXTURE_ROOT must point to full fixture root");

    for mysql_version in MYSQL_VERSIONS {
        let path = format!("{root}/{mysql_version}/utf8mb4_unicode_ci.weights.jsonl");
        assert_weight_fixture_file::<Utf8mb4UnicodeCi>(mysql_version, &path);
    }
}

#[test]
#[ignore = "requires full fixtures generated outside the repository"]
fn full_utf8mb4_bin_weights_match_mysql() {
    let root = std::env::var("MYSQL_COLLATIONS_FULL_BIN_FIXTURE_ROOT")
        .expect("MYSQL_COLLATIONS_FULL_BIN_FIXTURE_ROOT must point to full fixture root");

    for mysql_version in MYSQL_VERSIONS {
        let path = format!("{root}/{mysql_version}/utf8mb4_bin.weights.jsonl");
        assert_weight_fixture_file::<Utf8mb4Bin>(mysql_version, &path);
    }
}

fn assert_weight_fixture_file<C: Collation>(mysql_version: &str, path: &str) {
    let content = std::fs::read_to_string(path).expect("fixture file should be readable");
    for (line_index, line) in content.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }

        let fixture: WeightFixture =
            serde_json::from_str(line).expect("fixture line should be valid JSON");
        assert_eq!(fixture.mysql_version, mysql_version);
        assert_eq!(fixture.collation, C::NAME);
        assert_eq!(
            fixture.text.as_bytes(),
            decode_hex(&fixture.utf8_hex),
            "{} utf8_hex fixture for line {} case {}",
            C::NAME,
            line_index + 1,
            fixture.case
        );

        if is_pad_space_weight_case::<C>(&fixture) {
            continue;
        }

        assert_eq!(
            C::sort_key(&fixture.text),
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

fn is_pad_space_weight_case<C: Collation>(fixture: &WeightFixture) -> bool {
    match C::NAME {
        "utf8mb4_bin" => fixture.text.ends_with(' '),
        "utf8mb4_unicode_ci" => fixture.weight_hex.ends_with("0209"),
        _ => false,
    }
}
