#!/usr/bin/env python3
"""Generate MySQL collation behavior fixtures."""

from __future__ import annotations

import argparse
import json
import pathlib
import shlex
import subprocess
import sys
from collections.abc import Iterable

from corpus import (
    Case,
    Pair,
    allkeys_sequence_cases,
    allkeys_sequence_pairs,
    expansion_cases,
    expansion_pairs,
    full_char_cases,
    smoke_cases,
    smoke_pairs,
)


COLLATIONS = (
    "utf8mb4_bin",
    "utf8mb4_unicode_ci",
    "utf8mb4_general_ci",
    "utf8mb4_0900_ai_ci",
)


def main() -> int:
    args = parse_args()
    out_dir = pathlib.Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    cases, pairs = load_cases_and_pairs(args.case_set, args.allkeys)

    mysql = mysql_command(args)
    database = sql_identifier(args.database)
    setup_database(mysql, database)
    insert_cases(mysql, database, cases)

    for collation in args.collation:
        write_weights(mysql, database, out_dir, args.mysql_version, collation, cases)
        write_pairs(
            mysql, database, out_dir, args.mysql_version, collation, cases, pairs
        )

    return 0


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--mysql-version",
        required=True,
        help="Fixture version label, such as 5.7 or 8.0",
    )
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", type=int, required=True)
    parser.add_argument("--user", default="root")
    parser.add_argument("--password", default="password")
    parser.add_argument("--database", default="mysql_collations_fixture")
    parser.add_argument("--out-dir", required=True)
    parser.add_argument(
        "--case-set",
        choices=("smoke", "expansions", "uca-sequences", "full-chars"),
        default="smoke",
    )
    parser.add_argument(
        "--allkeys",
        action="append",
        default=[],
        help="Path to a UCA allkeys file for uca-sequences; may be repeated",
    )
    parser.add_argument("--collation", action="append", choices=COLLATIONS, default=[])
    parser.add_argument(
        "--mysql-command",
        help="Full mysql client command. Overrides host, port, user, and password.",
    )
    args = parser.parse_args()
    if not args.collation:
        args.collation = list(COLLATIONS)
    return args


def mysql_command(args: argparse.Namespace) -> list[str]:
    if args.mysql_command:
        return shlex.split(args.mysql_command)

    return [
        "mysql",
        f"--host={args.host}",
        f"--port={args.port}",
        f"--user={args.user}",
        f"--password={args.password}",
        "--default-character-set=utf8mb4",
        "--batch",
        "--raw",
        "--skip-column-names",
    ]


def run_mysql(mysql: list[str], sql: str) -> str:
    completed = subprocess.run(
        mysql,
        input=sql,
        text=True,
        capture_output=True,
        check=False,
    )
    if completed.returncode != 0:
        sys.stderr.write(completed.stderr)
        raise SystemExit(completed.returncode)
    return completed.stdout


def setup_database(mysql: list[str], database: str) -> None:
    run_mysql(
        mysql,
        f"""
        CREATE DATABASE IF NOT EXISTS {database}
          CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
        USE {database};
        DROP TABLE IF EXISTS cases;
        CREATE TABLE cases (
          case_id VARBINARY(64) PRIMARY KEY,
          s VARCHAR(16) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL,
          note VARCHAR(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL
        ) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
        """,
    )


def load_cases_and_pairs(
    case_set: str, allkeys: list[str]
) -> tuple[list[Case], list[Pair]]:
    cases = smoke_cases()
    pairs = smoke_pairs()
    if case_set in {"expansions", "uca-sequences", "full-chars"}:
        cases.extend(expansion_cases())
        pairs.extend(expansion_pairs())
    if case_set == "uca-sequences":
        if not allkeys:
            raise SystemExit("--allkeys is required with --case-set uca-sequences")
        for path in allkeys:
            allkeys_path = pathlib.Path(path)
            cases.extend(allkeys_sequence_cases(allkeys_path))
            pairs.extend(allkeys_sequence_pairs(allkeys_path))
    if case_set == "full-chars":
        seen = {case.id for case in cases}
        for case in full_char_cases():
            if case.id not in seen:
                cases.append(case)
    return deduplicate_cases(cases), pairs


def deduplicate_cases(cases: list[Case]) -> list[Case]:
    deduplicated = []
    seen = set()
    for case in cases:
        if case.id in seen:
            continue
        deduplicated.append(case)
        seen.add(case.id)
    return deduplicated


def insert_cases(mysql: list[str], database: str, cases: Iterable[Case]) -> None:
    batch = []
    for case in cases:
        batch.append(
            "("
            f"{sql_string(case.id)},"
            f"CONVERT(UNHEX('{case.text.encode('utf-8').hex().upper()}') USING utf8mb4),"
            f"{sql_string(case.note)}"
            ")"
        )
        if len(batch) == 1000:
            insert_case_batch(mysql, database, batch)
            batch = []

    if batch:
        insert_case_batch(mysql, database, batch)


def insert_case_batch(mysql: list[str], database: str, values: list[str]) -> None:
    sql = f"USE {database};\nINSERT INTO cases (case_id, s, note) VALUES\n"
    sql += ",\n".join(values)
    sql += ";\n"
    run_mysql(mysql, sql)


def write_weights(
    mysql: list[str],
    database: str,
    out_dir: pathlib.Path,
    mysql_version: str,
    collation: str,
    cases: list[Case],
) -> None:
    sql = f"""
        USE {database};
        SELECT
          CAST(case_id AS CHAR),
          HEX(s),
          HEX(WEIGHT_STRING(s COLLATE {collation})),
          note
        FROM cases
        ORDER BY case_id;
        """
    rows = parse_tsv(run_mysql(mysql, sql))
    path = out_dir / f"{collation}.weights.jsonl"
    known_text = {case.id: case.text for case in cases}

    with path.open("w", encoding="utf-8") as out:
        for case_id, utf8_hex, weight_hex, note in rows:
            write_json_line(
                out,
                {
                    "mysql_version": mysql_version,
                    "collation": collation,
                    "case": case_id,
                    "text": known_text[case_id],
                    "utf8_hex": utf8_hex,
                    "weight_hex": weight_hex,
                    "note": note,
                },
            )


def write_pairs(
    mysql: list[str],
    database: str,
    out_dir: pathlib.Path,
    mysql_version: str,
    collation: str,
    cases: list[Case],
    pairs: list[Pair],
) -> None:
    known = {case.id for case in cases}
    selected = [pair for pair in pairs if pair.left in known and pair.right in known]
    values = []
    for index, pair in enumerate(selected):
        values.append(
            "("
            f"{index},"
            f"{sql_string(pair.left)},"
            f"{sql_string(pair.right)},"
            f"{sql_string(pair.note)}"
            ")"
        )

    sql = f"""
        USE {database};
        DROP TEMPORARY TABLE IF EXISTS pairs;
        CREATE TEMPORARY TABLE pairs (
          pair_order INT PRIMARY KEY,
          left_id VARBINARY(64) NOT NULL,
          right_id VARBINARY(64) NOT NULL,
          note VARCHAR(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL
        ) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
        INSERT INTO pairs (pair_order, left_id, right_id, note) VALUES
        """
    sql += ",\n".join(values)
    sql += f""";
        SELECT
          CAST(p.left_id AS CHAR),
          CAST(p.right_id AS CHAR),
          CASE WHEN l.s COLLATE {collation} = r.s COLLATE {collation} THEN 1 ELSE 0 END,
          STRCMP(l.s COLLATE {collation}, r.s COLLATE {collation}),
          p.note
        FROM pairs p
        JOIN cases l ON l.case_id = p.left_id
        JOIN cases r ON r.case_id = p.right_id
        ORDER BY p.pair_order;
        """

    rows = parse_tsv(run_mysql(mysql, sql))
    path = out_dir / f"{collation}.pairs.jsonl"

    with path.open("w", encoding="utf-8") as out:
        for left, right, eq, cmp_value, note in rows:
            write_json_line(
                out,
                {
                    "mysql_version": mysql_version,
                    "collation": collation,
                    "left": left,
                    "right": right,
                    "eq": eq == "1",
                    "cmp": int(cmp_value),
                    "note": note,
                },
            )


def parse_tsv(output: str) -> list[list[str]]:
    rows = []
    for line in output.splitlines():
        if line:
            rows.append(line.split("\t"))
    return rows


def sql_string(value: str) -> str:
    return "'" + value.replace("\\", "\\\\").replace("'", "''") + "'"


def sql_identifier(value: str) -> str:
    if not value.replace("_", "").isalnum():
        raise ValueError(f"unsupported SQL identifier: {value!r}")
    return f"`{value}`"


def write_json_line(out, value: dict) -> None:
    out.write(json.dumps(value, ensure_ascii=False, sort_keys=True))
    out.write("\n")


if __name__ == "__main__":
    raise SystemExit(main())
