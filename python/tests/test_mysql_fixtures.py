"""Check the bindings against the behavior recorded from MySQL 8.4."""

import json
from pathlib import Path

import pytest

from mysql_collations import (
    Utf8mb4_0900AiCi,
    Utf8mb4Bin,
    Utf8mb4GeneralCi,
    Utf8mb4UnicodeCi,
)

FIXTURES = Path(__file__).resolve().parents[2] / "fixtures" / "mysql" / "8.4"
COLLATIONS = {
    cls.NAME: cls
    for cls in (Utf8mb4Bin, Utf8mb4GeneralCi, Utf8mb4UnicodeCi, Utf8mb4_0900AiCi)
}


def load(name: str, kind: str) -> list[dict]:
    lines = (FIXTURES / f"{name}.{kind}.jsonl").read_text(encoding="utf-8").splitlines()
    rows = [json.loads(line) for line in lines if line.strip()]
    assert rows
    for row in rows:
        assert row["mysql_version"] == "8.4"
        assert row["collation"] == name
    return rows


@pytest.mark.parametrize("name", COLLATIONS)
def test_weight_string_matches_mysql(name: str) -> None:
    collation = COLLATIONS[name]
    for case in load(name, "weights"):
        text = case["text"]
        assert text.encode() == bytes.fromhex(case["utf8_hex"]), case["case"]
        expected = bytes.fromhex(case["weight_hex"])
        assert collation.weight_string(text) == expected, case["case"]


@pytest.mark.parametrize("name", COLLATIONS)
def test_compare_eq_and_sort_key_match_mysql(name: str) -> None:
    collation = COLLATIONS[name]
    texts = {case["case"]: case["text"] for case in load(name, "weights")}
    for pair in load(name, "pairs"):
        left, right = texts[pair["left"]], texts[pair["right"]]
        expected = (pair["cmp"] > 0) - (pair["cmp"] < 0)
        assert collation.compare(left, right) == expected, pair
        assert collation.eq(left, right) is pair["eq"], pair
        same_key = collation.sort_key(left) == collation.sort_key(right)
        assert same_key is pair["eq"], pair
