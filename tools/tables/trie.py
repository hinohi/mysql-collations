"""Pack code point tables into the three-stage trie read by `src/trie.rs`."""

from __future__ import annotations

from typing import TextIO

# These mirror the constants in `src/trie.rs`.
BLOCK_BITS = 4
CHUNK_BITS = 5
RUN_FLAG = 0x8000

BLOCK_LEN = 1 << BLOCK_BITS
CHUNK_LEN = 1 << CHUNK_BITS


class Trie:
    """Maps the code points below `len(values)` to `values`, others to `default`."""

    def __init__(self, values: list[int], default: int) -> None:
        self.default = default
        self.blocks: list[int] = []
        self.stage2: list[int] = []
        self.stage1: list[int] = []

        default_block = (default,) * BLOCK_LEN
        block_ids: dict[tuple[int, ...], int] = {}

        def stage2_entry(block: tuple[int, ...]) -> int:
            first = block[0]
            if first + BLOCK_LEN <= RUN_FLAG and block == tuple(
                range(first, first + BLOCK_LEN)
            ):
                return RUN_FLAG | first
            if block not in block_ids:
                block_ids[block] = len(block_ids)
                self.blocks.extend(block)
            return block_ids[block]

        span = BLOCK_LEN * CHUNK_LEN
        padded = values + [default] * (-len(values) % span)
        chunks = [
            tuple(
                tuple(padded[start : start + BLOCK_LEN])
                for start in range(chunk_start, chunk_start + span, BLOCK_LEN)
            )
            for chunk_start in range(0, len(padded), span)
        ]
        while chunks and all(block == default_block for block in chunks[-1]):
            chunks.pop()

        chunk_ids: dict[tuple[int, ...], int] = {}
        for chunk in chunks:
            entries = tuple(stage2_entry(block) for block in chunk)
            if entries not in chunk_ids:
                chunk_ids[entries] = len(chunk_ids)
                self.stage2.extend(entries)
            self.stage1.append(chunk_ids[entries])

        if len(block_ids) > RUN_FLAG:
            raise ValueError(f"{len(block_ids)} blocks do not fit a stage 2 entry")
        if len(chunk_ids) > 0x100:
            raise ValueError(f"{len(chunk_ids)} chunks do not fit a stage 1 entry")

    def write_literal(self, out: TextIO) -> None:
        out.write("Trie {\n")
        out.write("    stage1: &STAGE1,\n")
        out.write("    stage2: &STAGE2,\n")
        out.write("    blocks: &BLOCKS,\n")
        out.write(f"    default: 0x{self.default:04X},\n")
        out.write("}")

    def write_arrays(self, out: TextIO) -> None:
        write_array(out, "STAGE1", "u8", [str(chunk) for chunk in self.stage1])
        write_array(out, "STAGE2", "u16", [f"0x{entry:04X}" for entry in self.stage2])
        write_array(out, "BLOCKS", "u16", [f"0x{value:04X}" for value in self.blocks])


def write_array(out: TextIO, name: str, element_type: str, items: list[str]) -> None:
    out.write(f"\nstatic {name}: [{element_type}; {len(items)}] = [\n")
    out.writelines(f"    {item},\n" for item in items)
    out.write("];\n")
