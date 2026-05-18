"""Input corpus for MySQL collation fixtures."""

from __future__ import annotations

import pathlib
import re
from dataclasses import dataclass
from typing import Iterable

COLLATION_ELEMENT_RE = re.compile(
    r"\[[.*]([0-9A-F]{4})\.[0-9A-F]{4}\.[0-9A-F]{4}\.[0-9A-F]{4}\]"
)


@dataclass(frozen=True)
class Case:
    id: str
    text: str
    note: str


@dataclass(frozen=True)
class Pair:
    left: str
    right: str
    note: str


SMOKE_CASES: tuple[Case, ...] = (
    Case("empty", "", "empty string"),
    Case("space", " ", "single ASCII space"),
    Case("two-spaces", "  ", "two ASCII spaces"),
    Case("latin-a", "a", "lowercase latin"),
    Case("latin-a-space", "a ", "PAD SPACE check"),
    Case("latin-a-tab", "a\t", "tab is not PAD SPACE"),
    Case("latin-a-nbsp", "a\u00a0", "no-break space"),
    Case("latin-cap-a", "A", "uppercase latin"),
    Case("latin-ss", "ss", "expansion target"),
    Case("latin-sharp-s", "\u00df", "sharp s expansion"),
    Case("latin-a-diaeresis", "\u00e4", "accented lowercase latin"),
    Case("latin-a-combining-diaeresis", "a\u0308", "decomposed accent"),
    Case("latin-ae", "ae", "expansion target"),
    Case("latin-ae-ligature", "\u00e6", "latin ae ligature"),
    Case("hiragana-a", "\u3042", "hiragana"),
    Case("katakana-a", "\u30a2", "katakana"),
    Case("halfwidth-katakana-a", "\uff71", "halfwidth katakana"),
    Case("cjk-water", "\u6c34", "CJK"),
    Case("cjk-ext-a-first", "\u3400", "CJK Extension A first assigned in UCA 4.0"),
    Case("cjk-ext-a-last", "\u4db5", "CJK Extension A last assigned in UCA 4.0"),
    Case("cjk-ext-a-after", "\u4db6", "CJK Extension A after UCA 4.0 range"),
    Case("cjk-unified-first", "\u4e00", "CJK Unified first assigned in UCA 4.0"),
    Case("cjk-unified-last", "\u9fa5", "CJK Unified last assigned in UCA 4.0"),
    Case("cjk-unified-after", "\u9fa6", "CJK Unified after UCA 4.0 range"),
    Case("cjk-ext-b-first", "\U00020000", "CJK Extension B first"),
    Case("cjk-ext-b-last", "\U0002a6d6", "CJK Extension B last in Unicode 4.0"),
    Case("cjk-ext-b-after", "\U0002a6d7", "CJK Extension B after Unicode 4.0 range"),
    Case("private-use-bmp-first", "\ue000", "BMP private use first"),
    Case("private-use-bmp-last", "\uf8ff", "BMP private use last"),
    Case("private-use-plane15-first", "\U000f0000", "Plane 15 private use first"),
    Case("noncharacter-last", "\U0010ffff", "Unicode scalar noncharacter"),
    Case("sushi", "\U0001f363", "emoji with no UCA 4.0 weight"),
    Case("beer", "\U0001f37a", "emoji with no UCA 4.0 weight"),
)

SMOKE_PAIRS: tuple[Pair, ...] = (
    Pair("empty", "space", "PAD SPACE empty vs space"),
    Pair("latin-a", "latin-a-space", "PAD SPACE trailing space"),
    Pair("latin-a", "latin-a-tab", "tab differs"),
    Pair("latin-a", "latin-a-nbsp", "NBSP trailing behavior"),
    Pair("latin-a", "latin-cap-a", "case sensitivity"),
    Pair("latin-sharp-s", "latin-ss", "sharp s expansion"),
    Pair(
        "latin-a-diaeresis",
        "latin-a-combining-diaeresis",
        "normalization-like behavior",
    ),
    Pair("latin-ae-ligature", "latin-ae", "ligature expansion"),
    Pair("sushi", "beer", "undefined emoji weight behavior"),
    Pair("hiragana-a", "katakana-a", "kana behavior"),
    Pair("katakana-a", "halfwidth-katakana-a", "width behavior"),
    Pair("cjk-ext-a-last", "cjk-ext-a-after", "CJK Extension A boundary"),
    Pair("cjk-unified-last", "cjk-unified-after", "CJK Unified boundary"),
    Pair("cjk-ext-b-first", "cjk-ext-b-last", "CJK Extension B range"),
    Pair("private-use-bmp-first", "private-use-bmp-last", "BMP private use range"),
    Pair("sushi", "private-use-bmp-first", "undefined emoji vs private use"),
)

EXPANSION_CASES: tuple[Case, ...] = (
    Case("latin-ff", "ff", "expansion target"),
    Case("latin-fi", "fi", "expansion target"),
    Case("latin-fl", "fl", "expansion target"),
    Case("latin-ij", "ij", "expansion target"),
    Case("latin-oe", "oe", "expansion target"),
    Case("latin-dz", "dz", "expansion target"),
    Case("latin-ff-ligature", "\ufb00", "latin ff ligature"),
    Case("latin-fi-ligature", "\ufb01", "latin fi ligature"),
    Case("latin-fl-ligature", "\ufb02", "latin fl ligature"),
    Case("latin-ij-ligature", "\u0133", "latin ij ligature"),
    Case("latin-oe-ligature", "\u0153", "latin oe ligature"),
    Case("latin-dz-caron", "\u01c6", "latin dz with caron"),
)

EXPANSION_PAIRS: tuple[Pair, ...] = (
    Pair("latin-ff-ligature", "latin-ff", "ff ligature expansion"),
    Pair("latin-fi-ligature", "latin-fi", "fi ligature expansion"),
    Pair("latin-fl-ligature", "latin-fl", "fl ligature expansion"),
    Pair("latin-ij-ligature", "latin-ij", "ij ligature expansion"),
    Pair("latin-oe-ligature", "latin-oe", "oe ligature expansion"),
    Pair("latin-dz-caron", "latin-dz", "dz caron expansion"),
)


def smoke_cases() -> list[Case]:
    return list(SMOKE_CASES)


def smoke_pairs() -> list[Pair]:
    return list(SMOKE_PAIRS)


def expansion_cases() -> list[Case]:
    return list(EXPANSION_CASES)


def expansion_pairs() -> list[Pair]:
    return list(EXPANSION_PAIRS)


def full_char_cases() -> Iterable[Case]:
    for codepoint in range(0x110000):
        if 0xD800 <= codepoint <= 0xDFFF:
            continue
        text = chr(codepoint)
        yield Case(f"u-{codepoint:06x}", text, f"U+{codepoint:04X}")


def allkeys_sequence_cases(path: pathlib.Path) -> list[Case]:
    parsed = parse_allkeys(path)
    cases: list[Case] = []
    seen: set[str] = set()

    for entry in parsed:
        if len(entry.codepoints) <= 1:
            continue
        case = Case(
            allkeys_case_id("seq", entry.codepoints),
            text_from_codepoints(entry.codepoints),
            "UCA 4.0.0 contraction sequence",
        )
        cases.append(case)
        seen.add(case.id)

    sequence_weights = {
        entry.primary_weights for entry in parsed if len(entry.codepoints) > 1
    }
    for entry in parsed:
        if len(entry.codepoints) != 1 or entry.primary_weights not in sequence_weights:
            continue
        case = Case(
            allkeys_case_id("singleton", entry.codepoints),
            text_from_codepoints(entry.codepoints),
            "UCA 4.0.0 singleton matching a contraction sequence",
        )
        if case.id not in seen:
            cases.append(case)
            seen.add(case.id)

    return cases


def allkeys_sequence_pairs(path: pathlib.Path) -> list[Pair]:
    parsed = parse_allkeys(path)
    singleton_by_weights = {
        entry.primary_weights: entry
        for entry in parsed
        if len(entry.codepoints) == 1 and entry.primary_weights
    }

    pairs: list[Pair] = []
    for entry in parsed:
        if len(entry.codepoints) <= 1:
            continue
        singleton = singleton_by_weights.get(entry.primary_weights)
        if singleton is None:
            continue
        pairs.append(
            Pair(
                allkeys_case_id("seq", entry.codepoints),
                allkeys_case_id("singleton", singleton.codepoints),
                "UCA contraction sequence vs matching singleton",
            )
        )
    return pairs


@dataclass(frozen=True)
class AllkeysEntry:
    codepoints: tuple[int, ...]
    primary_weights: tuple[int, ...]


def parse_allkeys(path: pathlib.Path) -> list[AllkeysEntry]:
    entries = []
    for line in path.read_text(encoding="utf-8").splitlines():
        body = line.split("#", 1)[0].strip()
        if not body or body.startswith("@"):
            continue
        codepoints_part, elements_part = body.split(";", 1)
        codepoints = tuple(int(item, 16) for item in codepoints_part.split())
        primary_weights = tuple(
            int(match.group(1), 16)
            for match in COLLATION_ELEMENT_RE.finditer(elements_part)
            if int(match.group(1), 16) != 0
        )
        entries.append(AllkeysEntry(codepoints, primary_weights))
    return entries


def allkeys_case_id(prefix: str, codepoints: tuple[int, ...]) -> str:
    codepoints_part = "-".join(f"{codepoint:06x}" for codepoint in codepoints)
    return f"uca-{prefix}-{codepoints_part}"


def text_from_codepoints(codepoints: tuple[int, ...]) -> str:
    return "".join(chr(codepoint) for codepoint in codepoints)
