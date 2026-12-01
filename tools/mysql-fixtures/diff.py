#!/usr/bin/env python3
"""Compare MySQL fixture directories while ignoring version labels."""

from __future__ import annotations

import argparse
import itertools
import json
import pathlib
from typing import Any


IGNORED_KEYS = {"mysql_version"}


def main() -> int:
    args = parse_args()
    left = pathlib.Path(args.left)
    right = pathlib.Path(args.right)
    mismatches = 0

    for left_file in sorted(left.glob("*.jsonl")):
        right_file = right / left_file.name
        if not right_file.exists():
            print(f"missing right fixture: {right_file}")
            mismatches += 1
            continue
        mismatches += compare_jsonl(left_file, right_file, args.limit)

    for right_file in sorted(right.glob("*.jsonl")):
        left_file = left / right_file.name
        if not left_file.exists():
            print(f"missing left fixture: {left_file}")
            mismatches += 1

    if mismatches:
        print(f"{mismatches} fixture mismatch(es)")
        return 1

    print("fixtures match")
    return 0


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("left")
    parser.add_argument("right")
    parser.add_argument("--limit", type=int, default=20)
    return parser.parse_args()


def compare_jsonl(left: pathlib.Path, right: pathlib.Path, limit: int) -> int:
    mismatches = 0
    with (
        left.open(encoding="utf-8") as left_in,
        right.open(encoding="utf-8") as right_in,
    ):
        for line_number, (left_line, right_line) in enumerate(
            itertools.zip_longest(left_in, right_in),
            start=1,
        ):
            if left_line is None:
                print(f"{left.name}:{line_number}: extra right row")
                mismatches += 1
                continue
            if right_line is None:
                print(f"{left.name}:{line_number}: extra left row")
                mismatches += 1
                continue
            left_value = normalize(json.loads(left_line))
            right_value = normalize(json.loads(right_line))
            if left_value == right_value:
                continue
            mismatches += 1
            if mismatches <= limit:
                print(f"{left.name}:{line_number}:")
                print(
                    f"  left:  {json.dumps(left_value, ensure_ascii=False, sort_keys=True)}"
                )
                print(
                    f"  right: {json.dumps(right_value, ensure_ascii=False, sort_keys=True)}"
                )
    return mismatches


def normalize(value: dict[str, Any]) -> dict[str, Any]:
    return {key: item for key, item in value.items() if key not in IGNORED_KEYS}


if __name__ == "__main__":
    raise SystemExit(main())
