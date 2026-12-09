"""Check the Python-facing behavior of the bindings."""

import copy
import functools
import pickle
import sys
import sysconfig
from concurrent.futures import ThreadPoolExecutor

import pytest

from mysql_collations import Collation

NAMES = [
    "utf8mb4_bin",
    "utf8mb4_general_ci",
    "utf8mb4_unicode_ci",
    "utf8mb4_0900_ai_ci",
]


def test_rejects_unknown_collation() -> None:
    with pytest.raises(ValueError, match="unsupported collation: latin1_swedish_ci"):
        Collation("latin1_swedish_ci")


@pytest.mark.parametrize("name", NAMES)
def test_name_and_repr(name: str) -> None:
    collation = Collation(name)
    assert collation.name == name
    assert repr(collation) == f"Collation('{name}')"


def test_equality_and_hash_follow_the_name() -> None:
    assert Collation("utf8mb4_bin") == Collation("utf8mb4_bin")
    assert Collation("utf8mb4_bin") != Collation("utf8mb4_general_ci")
    assert len({Collation(name) for name in NAMES + NAMES}) == len(NAMES)


@pytest.mark.parametrize("name", NAMES)
def test_pickle_and_copy(name: str) -> None:
    collation = Collation(name)
    assert pickle.loads(pickle.dumps(collation)) == collation
    assert copy.deepcopy(collation) == collation


def test_is_immutable() -> None:
    collation = Collation("utf8mb4_bin")
    with pytest.raises(AttributeError):
        collation.name = "utf8mb4_general_ci"  # type: ignore[misc]


def test_rejects_non_str() -> None:
    collation = Collation("utf8mb4_bin")
    with pytest.raises(TypeError):
        collation.sort_key(b"a")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        collation.compare("a", None)  # type: ignore[arg-type]


def test_rejects_lone_surrogates() -> None:
    with pytest.raises(UnicodeEncodeError):
        Collation("utf8mb4_bin").weight_string("\ud800")


def test_pad_space_ordering_needs_compare() -> None:
    collation = Collation("utf8mb4_unicode_ci")
    by_compare = sorted(["a ", "a", "a\t"], key=functools.cmp_to_key(collation.compare))
    assert by_compare == ["a\t", "a ", "a"]
    assert collation.sort_key("a") == collation.sort_key("a ")
    assert collation.sort_key("a") < collation.sort_key("a\t")


def test_no_pad_ordering_follows_sort_key() -> None:
    collation = Collation("utf8mb4_0900_ai_ci")
    words = ["a\t", "a ", "a", "B", "á"]
    assert sorted(words, key=collation.sort_key) == sorted(
        words, key=functools.cmp_to_key(collation.compare)
    )


def test_does_not_cache_utf8_in_str_objects() -> None:
    collation = Collation("utf8mb4_0900_ai_ci")
    text = "".join(["東京都千代田区", str(id(collation))])
    size = sys.getsizeof(text)
    collation.sort_key(text)
    collation.weight_string(text)
    collation.compare(text, text)
    collation.eq(text, text)
    assert sys.getsizeof(text) == size


def test_concurrent_calls_match_sequential_results() -> None:
    collation = Collation("utf8mb4_unicode_ci")
    prefixes = ("Straße ", "ｱｲｳ ", "🍣")
    words = [f"{prefix}{i}" for i in range(2000) for prefix in prefixes]
    expected = [collation.sort_key(word) for word in words]
    with ThreadPoolExecutor(max_workers=8) as pool:
        assert list(pool.map(collation.sort_key, words)) == expected


@pytest.mark.skipif(
    not sysconfig.get_config_var("Py_GIL_DISABLED"),
    reason="needs a free-threaded build",
)
def test_keeps_the_gil_disabled() -> None:
    assert not sys._is_gil_enabled()
