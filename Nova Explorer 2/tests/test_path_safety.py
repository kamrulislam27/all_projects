from __future__ import annotations

import os

import pytest

from app.search_engine import Item, ensure_long_path, relative_path


LONG_DRIVE_PREFIX = "\\?\\"
UNC_PREFIX = "\\?\\UNC\\"
LONG_DRIVE = "C:\\folder\\" + "x" * 260
LONG_UNC = "\\\\server\\share\\" + "x" * 260


def test_ensure_long_path_short_path_is_unchanged():
    assert ensure_long_path("C:\\short.txt") == "C:\\short.txt"


@pytest.mark.skipif(os.name != "nt", reason="Windows long-path prefixes require Windows")
def test_ensure_long_path_windows_drive():
    assert len(LONG_DRIVE) >= 260
    assert ensure_long_path(LONG_DRIVE) == LONG_DRIVE_PREFIX + LONG_DRIVE


@pytest.mark.skipif(os.name != "nt", reason="Windows long-path prefixes require Windows")
def test_ensure_long_path_windows_unc():
    assert len(LONG_UNC) >= 260
    assert ensure_long_path(LONG_UNC) == UNC_PREFIX + LONG_UNC[2:]


@pytest.mark.skipif(os.name != "nt", reason="Windows long-path prefixes require Windows")
def test_ensure_long_path_already_prefixed_is_unchanged():
    drive = LONG_DRIVE_PREFIX + LONG_DRIVE
    unc = UNC_PREFIX + LONG_UNC[2:]
    assert ensure_long_path(drive) == drive
    assert ensure_long_path(unc) == unc


@pytest.mark.skipif(os.name == "nt", reason="Non-Windows paths should remain unchanged")
def test_ensure_long_path_non_windows_is_unchanged():
    assert ensure_long_path(LONG_DRIVE) == LONG_DRIVE
    assert ensure_long_path(LONG_UNC) == LONG_UNC


def test_relative_path_inside_root(tmp_path):
    root = str(tmp_path)
    item = Item(
        name="file.txt",
        path=os.path.join(root, "dir", "file.txt"),
        is_dir=False,
        size=10,
        mtime=0.0,
        depth=1,
    )
    assert relative_path(item, root) == os.path.join("dir", "file.txt")


def test_relative_path_no_root_returns_full_path():
    item = Item(
        name="file.txt",
        path="C:\\folder\\file.txt",
        is_dir=False,
        size=10,
        mtime=0.0,
        depth=1,
    )
    assert relative_path(item, None) == item.path


def test_relative_path_outside_root_returns_full_path():
    item = Item(
        name="file.txt",
        path="C:\\other\\file.txt",
        is_dir=False,
        size=10,
        mtime=0.0,
        depth=1,
    )
    assert relative_path(item, "C:\\folder") == item.path
