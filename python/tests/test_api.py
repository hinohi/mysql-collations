"""Check the Python-facing behavior of the bindings."""

import functools
import pickle
import sys
import sysconfig
from concurrent.futures import ThreadPoolExecutor

import pytest

import mysql_collations
from mysql_collations import (
    Utf8mb4_0900AiCi,
    Utf8mb4Bin,
    Utf8mb4GeneralCi,
    Utf8mb4UnicodeCi,
)

CLASSES = [
    (Utf8mb4Bin, "utf8mb4_bin"),
    (Utf8mb4GeneralCi, "utf8mb4_general_ci"),
    (Utf8mb4UnicodeCi, "utf8mb4_unicode_ci"),
    (Utf8mb4_0900AiCi, "utf8mb4_0900_ai_ci"),
]


@pytest.mark.parametrize(("cls", "name"), CLASSES)
def test_name(cls: type, name: str) -> None:
    assert cls.NAME == name
    assert getattr(mysql_collations, cls.__name__) is cls


@pytest.mark.parametrize(("cls", "name"), CLASSES)
def test_cannot_instantiate(cls: type, name: str) -> None:
    with pytest.raises(TypeError):
        cls()


@pytest.mark.parametrize(("cls", "name"), CLASSES)
def test_pickles_by_reference(cls: type, name: str) -> None:
    assert pickle.loads(pickle.dumps(cls)) is cls


def test_name_is_immutable() -> None:
    with pytest.raises(TypeError):
        Utf8mb4Bin.NAME = "utf8mb4_general_ci"  # type: ignore[misc]


def test_rejects_non_str() -> None:
    with pytest.raises(TypeError):
        Utf8mb4Bin.sort_key(b"a")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        Utf8mb4Bin.compare("a", None)  # type: ignore[arg-type]


def test_rejects_lone_surrogates() -> None:
    with pytest.raises(UnicodeEncodeError):
        Utf8mb4Bin.weight_string("\ud800")


def test_pad_space_ordering_needs_compare() -> None:
    ci = Utf8mb4UnicodeCi
    by_compare = sorted(["a ", "a", "a\t"], key=functools.cmp_to_key(ci.compare))
    assert by_compare == ["a\t", "a ", "a"]
    assert ci.sort_key("a") == ci.sort_key("a ")
    assert ci.sort_key("a") < ci.sort_key("a\t")


def test_no_pad_ordering_follows_sort_key() -> None:
    ci = Utf8mb4_0900AiCi
    words = ["a\t", "a ", "a", "B", "á"]
    assert sorted(words, key=ci.sort_key) == sorted(
        words, key=functools.cmp_to_key(ci.compare)
    )


def test_does_not_cache_utf8_in_str_objects() -> None:
    ci = Utf8mb4_0900AiCi
    text = "".join(["東京都千代田区", str(id(ci))])
    size = sys.getsizeof(text)
    ci.sort_key(text)
    ci.weight_string(text)
    ci.compare(text, text)
    ci.eq(text, text)
    assert sys.getsizeof(text) == size


def test_concurrent_calls_match_sequential_results() -> None:
    ci = Utf8mb4UnicodeCi
    prefixes = ("Straße ", "ｱｲｳ ", "🍣")
    words = [f"{prefix}{i}" for i in range(2000) for prefix in prefixes]
    expected = [ci.sort_key(word) for word in words]
    with ThreadPoolExecutor(max_workers=8) as pool:
        assert list(pool.map(ci.sort_key, words)) == expected


@pytest.mark.skipif(
    not sysconfig.get_config_var("Py_GIL_DISABLED"),
    reason="needs a free-threaded build",
)
def test_keeps_the_gil_disabled() -> None:
    assert not sys._is_gil_enabled()
