"""Time the bindings and measure the memory that importing them takes."""

import functools
import os
import timeit
from pathlib import Path


def rss_kib() -> int:
    """Resident set size from /proc, so this script runs only on Linux."""
    pages = int(Path("/proc/self/statm").read_text().split()[1])
    return pages * os.sysconf("SC_PAGE_SIZE") // 1024


BEFORE_KIB = rss_kib()

import mysql_collations  # noqa: E402

IMPORT_KIB = rss_kib() - BEFORE_KIB

INPUTS = {
    "ascii": ("The quick brown fox jumps over the lazy dog", "The quick brown fox jumps over the lazy cat"),
    "latin": ("Ärger über Öl und Straße in Göteborg", "Ärger über Öl und Straße in Göteborh"),
    "japanese": ("東京都千代田区丸の内一丁目アパート", "東京都千代田区丸の内一丁目アパーチ"),
}
COLLATIONS = (
    mysql_collations.Utf8mb4Bin,
    mysql_collations.Utf8mb4GeneralCi,
    mysql_collations.Utf8mb4UnicodeCi,
    mysql_collations.Utf8mb4_0900AiCi,
)


def per_call_ns(func, *args) -> float:
    timer = timeit.Timer(functools.partial(func, *args))
    loops, _ = timer.autorange()
    return min(timer.repeat(5, loops)) / loops * 1e9


def main() -> None:
    (module,) = Path(mysql_collations.__file__).parent.glob("*.so")
    print(f"extension module: {module.stat().st_size // 1024} KiB on disk")
    print(f"import: +{IMPORT_KIB} KiB RSS")
    print("| collation | input | compare | sort_key |")
    print("|---|---|---|---|")
    for collation in COLLATIONS:
        for label, (left, right) in INPUTS.items():
            cmp_ns = per_call_ns(collation.compare, left, right)
            key_ns = per_call_ns(collation.sort_key, left)
            print(f"| `{collation.NAME}` | {label} | {cmp_ns:.0f} ns | {key_ns:.0f} ns |")

    words = [f"{word}{i}" for i in range(2_500) for word in ("apple", "Äpfel", "りんご", "APPLE")]
    collation = mysql_collations.Utf8mb4UnicodeCi
    key = functools.cmp_to_key(collation.compare)
    sort_ms = min(timeit.repeat(lambda: sorted(words, key=key), number=1, repeat=5)) * 1e3
    print(f"sort 10,000 words by {collation.NAME}: {sort_ms:.1f} ms")


if __name__ == "__main__":
    main()
