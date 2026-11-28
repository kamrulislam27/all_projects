import os
import ctypes
import stat
import threading

import pytest

from app.index_manager import IndexManager
from app.search_engine import Item, SearchEngine, SearchFilter, depth_label, format_size, matches


def scan_collect(engine: SearchEngine, roots: list[str], filt: SearchFilter, cancel: threading.Event | None = None):
    cancel = cancel or threading.Event()
    results: list[Item] = []
    indexed: list[Item] = []
    errors: list[tuple[str, str, str]] = []
    stats = engine.scan(
        roots,
        filt,
        cancel,
        on_batch=lambda batch: results.extend(batch),
        on_index=lambda batch: indexed.extend(batch),
        on_error=lambda kind, path, message: errors.append((kind, path, message)),
    )
    return results, indexed, errors, stats


def test_depth_label():
    assert depth_label(0) == "Root"
    assert depth_label(1) == "Direct"
    assert depth_label(2) == "Level 2"
    assert depth_label(7) == "Level 7"


def test_format_size():
    assert format_size(None) == "—"
    assert format_size(0) == "0 B"
    assert format_size(512) == "512 B"
    assert format_size(1023) == "1023 B"
    assert format_size(1024) == "1.0 KB"
    assert format_size(2048) == "2.0 KB"
    assert format_size(1024 * 1024) == "1.0 MB"
    assert format_size(1024 * 1024 * 1024) == "1.0 GB"
    assert format_size(1024 ** 4) == "1.0 TB"


def test_item_extension():
    file_item = Item(name="report.pdf", path="report.pdf", is_dir=False, size=1, mtime=0.0, depth=1)
    folder_item = Item(name="reports", path="reports", is_dir=True, size=None, mtime=0.0, depth=1)
    dotless_item = Item(name="README", path="README", is_dir=False, size=1, mtime=0.0, depth=1)
    assert file_item.extension == ".PDF"
    assert folder_item.extension == "Folder"
    assert dotless_item.extension == "File"


def test_matches_filters(tmp_path):
    txt = Item(name="file.txt", path=str(tmp_path / "file.txt"), is_dir=False, size=100, mtime=10.0, depth=1)
    pdf = Item(name="file.pdf", path=str(tmp_path / "file.pdf"), is_dir=False, size=1000, mtime=20.0, depth=1)
    folder = Item(name="reports", path=str(tmp_path / "reports"), is_dir=True, size=None, mtime=30.0, depth=1)

    assert matches(txt, SearchFilter(query="file"))
    assert not matches(folder, SearchFilter(query="file"))
    assert matches(folder, SearchFilter(query="reports", item_type="folders"))
    assert not matches(txt, SearchFilter(item_type="folders"))
    assert matches(pdf, SearchFilter(item_type="files"))
    assert matches(txt, SearchFilter(query="file", extensions={".txt"}))
    assert not matches(pdf, SearchFilter(query="file", extensions={".txt"}))
    assert not matches(txt, SearchFilter(query="file", min_size=200))
    assert matches(txt, SearchFilter(query="file", max_size=200))
    assert matches(txt, SearchFilter(query="file", modified_from=1.0, modified_to=15.0))
    assert not matches(pdf, SearchFilter(query="file", modified_from=1.0, modified_to=15.0))


def test_query_search_path(tmp_path):
    item = Item(name="note.txt", path=str(tmp_path / "secret_dir" / "note.txt"), is_dir=False, size=1, mtime=0.0, depth=2)
    assert not matches(item, SearchFilter(query="secret"))
    assert matches(item, SearchFilter(query="secret", search_path=True, relative_to=str(tmp_path)))


def test_scan_query_and_filters(tmp_path):
    root = tmp_path / "root"
    root.mkdir()
    (root / "file.txt").write_text("one")
    (root / "file.pdf").write_text("two")
    sub = root / "sub"
    sub.mkdir()
    (sub / "note.md").write_text("three")

    engine = SearchEngine(batch_size=2)

    results, _, _, stats = scan_collect(engine, [str(root)], SearchFilter(query="file"))
    assert sorted(item.name for item in results) == ["file.pdf", "file.txt"]
    assert all(item.depth == 1 for item in results)
    assert stats.matched == 2

    folder_results, _, _, folder_stats = scan_collect(engine, [str(root)], SearchFilter(query="sub", item_type="folders"))
    assert folder_results[0].name == "sub"
    assert folder_results[0].is_dir
    assert folder_stats.matched == 1

    ext_results, _, _, ext_stats = scan_collect(engine, [str(root)], SearchFilter(query="file", extensions={".txt"}))
    assert [item.name for item in ext_results] == ["file.txt"]
    assert ext_stats.matched == 1


def test_scan_recursive_depth(tmp_path):
    root = tmp_path / "root"
    root.mkdir()
    (root / "file.txt").write_text("direct")
    (root / "sub").mkdir()
    (root / "sub" / "deep.txt").write_text("nested")

    results, _, _, stats = scan_collect(SearchEngine(), [str(root)], SearchFilter(query=""))
    assert stats.visited == 2
    assert any(item.name == "file.txt" and item.depth == 1 for item in results)
    assert any(item.name == "deep.txt" and item.depth == 2 for item in results)


def test_batch_callback_batches(tmp_path):
    root = tmp_path / "root"
    root.mkdir()
    for i in range(5):
        (root / f"file{i}.txt").write_text(str(i))

    batches: list[int] = []
    engine = SearchEngine(batch_size=2)
    stats = engine.scan(
        [str(root)],
        SearchFilter(query="file"),
        threading.Event(),
        on_batch=lambda batch: batches.append(len(batch)),
    )
    assert batches == [2, 2, 1]
    assert stats.matched == 5


def test_index_callback_batches(tmp_path):
    root = tmp_path / "root"
    root.mkdir()
    for i in range(5):
        (root / f"file{i}.txt").write_text(str(i))

    db_path = tmp_path / "index.db"
    manager = IndexManager(str(db_path))
    index_batches: list[int] = []

    def on_index(batch: list[Item]) -> None:
        index_batches.append(len(batch))
        manager.add_batch(batch, str(root))

    engine = SearchEngine(index_batch_size=2)
    stats = engine.scan(
        [str(root)],
        SearchFilter(query="file"),
        threading.Event(),
        on_index=on_index,
    )

    assert index_batches == [2, 2, 1]
    assert stats.indexed == 0
    assert manager.count() == 5
    assert len(manager.search("file", str(root))) == 5
    manager.close()


def test_immediate_cancel(tmp_path):
    root = tmp_path / "root"
    root.mkdir()
    (root / "file.txt").write_text("x")

    cancel = threading.Event()
    cancel.set()
    results, _, _, stats = scan_collect(SearchEngine(batch_size=1), [str(root)], SearchFilter(query="file"), cancel)
    assert stats.cancelled
    assert stats.visited == 0
    assert results == []


def test_mid_scan_cancel(tmp_path):
    root = tmp_path / "root"
    root.mkdir()
    for i in range(3):
        (root / f"file{i}.txt").write_text(str(i))

    cancel = threading.Event()
    results: list[Item] = []

    def on_batch(batch: list[Item]) -> None:
        results.extend(batch)
        cancel.set()

    engine = SearchEngine(batch_size=1)
    stats = engine.scan(
        [str(root)],
        SearchFilter(query="file"),
        cancel,
        on_batch=on_batch,
    )

    assert stats.cancelled
    assert len(results) == 1


def test_missing_directory_error(tmp_path):
    missing = str(tmp_path / "missing")
    results, indexed, errors, stats = scan_collect(SearchEngine(), [missing], SearchFilter(query="x"))
    assert results == []
    assert indexed == []
    assert stats.errors == 1
    assert stats.skipped == 1
    assert errors[0][0] == "missing"


def test_result_limit(tmp_path):
    root = tmp_path / "root"
    root.mkdir()
    for i in range(10):
        (root / f"file{i}.txt").write_text(str(i))

    results, indexed, _, stats = scan_collect(
        SearchEngine(max_results=3, batch_size=100),
        [str(root)],
        SearchFilter(query="file"),
    )

    assert len(results) == 3
    assert stats.matched == 3
    assert stats.result_limit_hit
    assert len(indexed) == 10


@pytest.mark.skipif(os.name != "nt" or not hasattr(ctypes, "windll"), reason="Windows hidden attribute is required")
def test_hidden_files(tmp_path):
    root = tmp_path / "root"
    root.mkdir()
    visible = root / "visible.txt"
    hidden = root / "hidden.txt"
    visible.write_text("visible")
    hidden.write_text("hidden")

    if ctypes.windll.kernel32.SetFileAttributesW(str(hidden), stat.FILE_ATTRIBUTE_HIDDEN) == 0:
        pytest.skip("Could not set hidden attribute")

    normal_results, _, _, _ = scan_collect(SearchEngine(), [str(root)], SearchFilter(query="txt"))
    assert [item.name for item in normal_results] == ["visible.txt"]

    hidden_results, _, _, _ = scan_collect(SearchEngine(include_hidden=True), [str(root)], SearchFilter(query="txt"))
    assert set(item.name for item in hidden_results) == {"visible.txt", "hidden.txt"}


def test_symlink_skipped_when_follow_links_false(tmp_path):
    root = tmp_path / "root"
    root.mkdir()
    outside = tmp_path / "outside.txt"
    outside.write_text("outside")

    try:
        os.symlink(str(outside), str(root / "link.txt"))
    except OSError:
        pytest.skip("Symlink creation is not permitted")

    results, _, _, stats = scan_collect(SearchEngine(follow_links=False), [str(root)], SearchFilter(query=""))
    assert results == []
