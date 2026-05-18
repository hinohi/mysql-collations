"""Input corpus for MySQL collation fixtures."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Iterable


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
    Case("latin-a-nbsp", "a\u00a0", "no-break space is not ASCII space"),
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
    Case("sushi", "\U0001f363", "emoji with no UCA 4.0 weight"),
    Case("beer", "\U0001f37a", "emoji with no UCA 4.0 weight"),
)

SMOKE_PAIRS: tuple[Pair, ...] = (
    Pair("empty", "space", "PAD SPACE empty vs space"),
    Pair("latin-a", "latin-a-space", "PAD SPACE trailing space"),
    Pair("latin-a", "latin-a-tab", "tab differs"),
    Pair("latin-a", "latin-a-nbsp", "NBSP differs"),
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
)


def smoke_cases() -> list[Case]:
    return list(SMOKE_CASES)


def smoke_pairs() -> list[Pair]:
    return list(SMOKE_PAIRS)


def full_char_cases() -> Iterable[Case]:
    for codepoint in range(0x110000):
        if 0xD800 <= codepoint <= 0xDFFF:
            continue
        text = chr(codepoint)
        yield Case(f"u-{codepoint:06x}", text, f"U+{codepoint:04X}")
