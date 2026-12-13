#!/usr/bin/env python3
"""Generate the Rust weight tables in `src/generated` from Unicode data files."""

from __future__ import annotations

import argparse
import pathlib
import re
import subprocess
from collections.abc import Iterator

from trie import Trie, write_array

UCA400_URL = "https://www.unicode.org/Public/UCA/4.0.0/allkeys-4.0.0.txt"
UCA900_URL = "https://www.unicode.org/Public/UCA/9.0.0/allkeys.txt"
UNICODE_DATA_URL = "https://www.unicode.org/Public/3.0-Update/UnicodeData-3.0.0.txt"
UNICODE_NOTICE = (
    "// Derived from Unicode data files, Copyright © 1991-2023 Unicode, Inc.,\n"
    "// under the Unicode License v3 (see LICENSE-UNICODE)."
)

# MySQL handles at most this many collation elements per code point.
MAX_COLLATION_ELEMENTS = 8

COLLATION_ELEMENT_RE = re.compile(r"\[[.*]([0-9A-F]{4})(?:\.[0-9A-F]{4}){2,3}\]")

# These mirror the constants in `src/uca.rs`.
EXPANSION_FIRST = 0x6000
EXPANSION_OFFSETS = 5120
IMPLICIT = 0xFFFF

# utf8mb4_unicode_ci weighs every supplementary character as this.
UCA400_SUPPLEMENTARY_WEIGHT = 0xFFFD

# utf8mb4_general_ci follows canonical decompositions only in Latin, Greek and
# Cyrillic.
GENERAL_CI_DECOMPOSED_RANGES = ((0x0000, 0x04FF), (0x1E00, 0x1FFF))

# utf8mb4_general_ci weights that do not follow from UnicodeData.
GENERAL_CI_OVERRIDES = {
    0x00DF: 0x0053,  # LATIN SMALL LETTER SHARP S sorts as S.
    0x0419: 0x0419,  # CYRILLIC CAPITAL LETTER SHORT I is not decomposed.
    0x0439: 0x0419,  # CYRILLIC SMALL LETTER SHORT I is not decomposed.
}


def main() -> int:
    args = parse_args()
    out_dir = pathlib.Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    uca400 = uca400_weights(pathlib.Path(args.uca400))
    write_uca_table(
        out_dir / "uca400.rs",
        UCA400_URL,
        [uca400.get(codepoint) for codepoint in range(0x10000)],
        default=[UCA400_SUPPLEMENTARY_WEIGHT],
    )

    uca900 = uca900_weights(pathlib.Path(args.uca900))
    write_uca_table(
        out_dir / "uca900.rs",
        UCA900_URL,
        [uca900.get(codepoint) for codepoint in range(max(uca900) + 1)],
        default=None,
    )

    write_general_ci_table(
        out_dir / "general_ci.rs",
        general_ci_weights(pathlib.Path(args.unicode_data)),
    )
    return 0


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--uca400", required=True, help="UCA 4.0.0 allkeys file")
    parser.add_argument("--uca900", required=True, help="UCA 9.0.0 allkeys file")
    parser.add_argument(
        "--unicode-data", required=True, help="Unicode 3.0.0 UnicodeData file"
    )
    parser.add_argument("--out-dir", required=True)
    return parser.parse_args()


def allkeys_singletons(path: pathlib.Path) -> Iterator[tuple[int, list[int]]]:
    """Yields each single code point entry with the primary weight of every
    collation element.

    MySQL applies no contractions, so multi-code-point entries are skipped.
    """
    for line in path.read_text(encoding="utf-8").splitlines():
        body = line.split("#", 1)[0].strip()
        if not body or body.startswith("@"):
            continue

        codepoints_part, elements_part = body.split(";", 1)
        codepoints = codepoints_part.split()
        if len(codepoints) != 1:
            continue
        yield (
            int(codepoints[0], 16),
            [
                int(match.group(1), 16)
                for match in COLLATION_ELEMENT_RE.finditer(elements_part)
            ],
        )


def uca400_weights(path: pathlib.Path) -> dict[int, list[int]]:
    """Returns the nonzero primary weights of BMP code points.

    A code point with more than `MAX_COLLATION_ELEMENTS` of them is left out,
    because MySQL gives it its implicit weight instead.
    """
    table = {}
    for codepoint, primaries in allkeys_singletons(path):
        weights = [primary for primary in primaries if primary != 0]
        if codepoint <= 0xFFFF and len(weights) <= MAX_COLLATION_ELEMENTS:
            table[codepoint] = weights
    return table


def uca900_weights(path: pathlib.Path) -> dict[int, list[int]]:
    """Returns the nonzero primary weights among the first
    `MAX_COLLATION_ELEMENTS` collation elements of each code point."""
    return {
        codepoint: [
            primary for primary in primaries[:MAX_COLLATION_ELEMENTS] if primary != 0
        ]
        for codepoint, primaries in allkeys_singletons(path)
    }


class Expansions:
    """Weight sequences stored back to back, sharing storage where one occurs
    inside another."""

    def __init__(self, sequences: set[tuple[int, ...]]) -> None:
        self.weights: list[int] = []
        self.offsets: dict[tuple[int, ...], int] = {}
        for sequence in sorted(sequences, key=lambda item: (-len(item), item)):
            offset = self.find(sequence)
            if offset is None:
                offset = len(self.weights)
                self.weights.extend(sequence)
            self.offsets[sequence] = offset
        if len(self.weights) > EXPANSION_OFFSETS:
            raise ValueError(f"{len(self.weights)} expansion weights do not fit")

    def find(self, sequence: tuple[int, ...]) -> int | None:
        for offset in range(len(self.weights) - len(sequence) + 1):
            if tuple(self.weights[offset : offset + len(sequence)]) == sequence:
                return offset
        return None


def is_inline(weights: list[int]) -> bool:
    return len(weights) == 0 or (len(weights) == 1 and weights[0] < EXPANSION_FIRST)


def write_uca_table(
    path: pathlib.Path,
    source_url: str,
    table: list[list[int] | None],
    default: list[int] | None,
) -> None:
    """Writes a `WeightTable` of the weights of the code points below
    `len(table)`, and of `default` for the others.

    `None` stands for the implicit weights of a code point.
    """
    expansions = Expansions(
        {
            tuple(weights)
            for weights in [*table, default]
            if weights is not None and not is_inline(weights)
        }
    )

    def encode(weights: list[int] | None) -> int:
        if weights is None:
            return IMPLICIT
        if not weights:
            return 0
        if is_inline(weights):
            return weights[0]
        if not 0 < len(weights) <= MAX_COLLATION_ELEMENTS:
            raise ValueError(f"cannot encode {len(weights)} weights")
        value = (
            EXPANSION_FIRST
            + (len(weights) - 1) * EXPANSION_OFFSETS
            + expansions.offsets[tuple(weights)]
        )
        if value >= IMPLICIT:
            raise ValueError(f"expansion value 0x{value:X} is reserved")
        return value

    if any(weight == 0 for weights in table if weights for weight in weights):
        raise ValueError("a zero weight cannot be stored")

    trie = Trie([encode(weights) for weights in table], encode(default))
    with path.open("w", encoding="utf-8", newline="\n") as out:
        out.write("// @generated by tools/tables/generate.py\n")
        out.write(f"// Source: {source_url}\n")
        out.write(f"{UNICODE_NOTICE}\n\n")
        out.write("use crate::trie::Trie;\n")
        out.write("use crate::uca::WeightTable;\n\n")
        out.write("pub(crate) static TABLE: WeightTable = WeightTable {\n")
        out.write("    trie: ")
        trie.write_literal(out)
        out.write(",\n")
        out.write("    expansions: &EXPANSIONS,\n")
        out.write("};\n")
        trie.write_arrays(out)
        write_array(
            out,
            "EXPANSIONS",
            "u16",
            [f"0x{weight:04X}" for weight in expansions.weights],
        )
    rustfmt(path)


def general_ci_weights(path: pathlib.Path) -> list[int]:
    """Returns the weight of every BMP code point."""
    records = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        fields = line.split(";")
        records[int(fields[0], 16)] = fields

    weights = []
    for codepoint in range(0x10000):
        weight = GENERAL_CI_OVERRIDES.get(codepoint)
        if weight is None:
            if any(
                first <= codepoint <= last
                for first, last in GENERAL_CI_DECOMPOSED_RANGES
            ):
                weight = uppercase(records, base_letter(records, codepoint))
            else:
                weight = uppercase(records, codepoint)
        weights.append(weight)
    return weights


def base_letter(records: dict[int, list[str]], codepoint: int) -> int:
    """Follows canonical `letter + nonspacing mark` decompositions."""
    record = records.get(codepoint)
    if record is None or not record[5] or record[5].startswith("<"):
        return codepoint

    parts = [int(item, 16) for item in record[5].split()]
    if len(parts) != 2:
        return codepoint
    base, mark = parts
    if records[mark][2] != "Mn" or not records[base][2].startswith("L"):
        return codepoint
    return base_letter(records, base)


def uppercase(records: dict[int, list[str]], codepoint: int) -> int:
    record = records.get(codepoint)
    if record is None or not record[12]:
        return codepoint
    return int(record[12], 16)


def write_general_ci_table(path: pathlib.Path, weights: list[int]) -> None:
    trie = Trie(
        [
            (weight - codepoint) & 0xFFFF
            for codepoint, weight in enumerate(weights)
        ],
        default=0,
    )
    with path.open("w", encoding="utf-8", newline="\n") as out:
        out.write("// @generated by tools/tables/generate.py\n")
        out.write(f"// Source: {UNICODE_DATA_URL}\n")
        out.write(f"{UNICODE_NOTICE}\n\n")
        out.write("use crate::trie::Trie;\n\n")
        out.write(
            "/// The weight of each BMP code point minus the code point, modulo 2^16.\n"
        )
        out.write("pub(crate) static WEIGHT_DELTAS: Trie = ")
        trie.write_literal(out)
        out.write(";\n")
        trie.write_arrays(out)
    rustfmt(path)


def rustfmt(path: pathlib.Path) -> None:
    subprocess.run(["rustfmt", "--edition", "2024", str(path)], check=True)


if __name__ == "__main__":
    raise SystemExit(main())
