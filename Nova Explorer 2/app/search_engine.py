from __future__ import annotations

import logging
import os
import threading
import time
from dataclasses import dataclass, field
from typing import Callable, Optional

log = logging.getLogger("nova.engine")

FILE_ATTRIBUTE_HIDDEN = 0x2

BatchCallback = Callable[[list["Item"]], None]
ProgressCallback = Callable[[int, int, int, str], None]
ErrorCallback = Callable[[str, str, str], None]


@dataclass(slots=True)
class Item:
    name: str
    path: str
    is_dir: bool
    size: Optional[int]
    mtime: Optional[float]
    depth: int

    @property
    def extension(self) -> str:
        if self.is_dir:
            return "Folder"
        ext = os.path.splitext(self.name)[1]
        return ext.upper() if ext else "File"


@dataclass
class SearchFilter:
    query: str = ""
    item_type: str = "all"  # all | folders | files
    extensions: Optional[set[str]] = None  # lowercase with leading dot
    min_size: Optional[int] = None
    max_size: Optional[int] = None
    modified_from: Optional[float] = None
    modified_to: Optional[float] = None
    include_hidden: bool = False
    search_path: bool = False
    relative_to: Optional[str] = None


def depth_label(depth: int) -> str:
    """Depth convention: 0 = Root (the search root itself),
    1 = Direct (immediate children of the root), n >= 2 = Level n."""
    if depth == 0:
        return "Root"
    if depth == 1:
        return "Direct"
    return f"Level {depth}"


def format_size(size: Optional[int]) -> str:
    if size is None:
        return "—"
    if size < 1024:
        return f"{size} B"
    value = size
    for unit, divisor in (("KB", 1024), ("MB", 1024 * 1024), ("GB", 1024 * 1024 * 1024), ("TB", 1024**4)):
        value = size / divisor
        if value < 1024:
            precision = 1 if value < 10 else 0
            return f"{value:.{precision}f} {unit}"
    return f"{value:.1f} TB"


def ensure_long_path(path: str) -> str:
    """Prefix paths with the Windows long-path form when needed."""
    long_prefix = "\\?" + "\\"
    unc_prefix = "\\?" + "\\UNC\\"
    if os.name == "nt" and len(path) >= 260 and not path.startswith(long_prefix):
        if path.startswith("\\\\"):
            return unc_prefix + path[2:]
        return long_prefix + path
    return path


def relative_path(item: Item, root: Optional[str]) -> str:
    if not root:
        return item.path
    norm_root = os.path.normcase(root.rstrip("\\/"))
    norm_path = os.path.normcase(item.path)
    if norm_path.startswith(norm_root):
        rel = norm_path[len(norm_root):].lstrip("\\/")
        return rel or item.name
    return item.path


def matches(item: Item, filt: SearchFilter) -> bool:
    if filt.item_type == "folders" and not item.is_dir:
        return False
    if filt.item_type == "files" and item.is_dir:
        return False
    if filt.extensions:
        if item.is_dir:
            return False
        ext = os.path.splitext(item.name)[1].lower()
        if ext not in filt.extensions:
            return False
    if filt.min_size is not None and (item.size is None or item.size < filt.min_size):
        return False
    if filt.max_size is not None and (item.size is None or item.size > filt.max_size):
        return False
    if filt.modified_from is not None and (item.mtime is None or item.mtime < filt.modified_from):
        return False
    if filt.modified_to is not None and (item.mtime is None or item.mtime > filt.modified_to):
        return False
    query = filt.query.lower()
    if query:
        if query in item.name.lower():
            return True
        if filt.search_path:
            if query in relative_path(item, filt.relative_to).lower():
                return True
            if query in item.path.lower():
                return True
        return False
    return True


@dataclass
class ScanStats:
    visited: int = 0
    skipped: int = 0
    errors: int = 0
    matched: int = 0
    indexed: int = 0
    elapsed: float = 0.0
    cancelled: bool = False
    result_limit_hit: bool = False


class SearchEngine:
    """Iterative filesystem traversal with cancellation, link policy and error resilience."""

    def __init__(
        self,
        batch_size: int = 250,
        index_batch_size: int = 1000,
        follow_links: bool = False,
        include_hidden: bool = False,
        max_results: int = 100000,
    ) -> None:
        self.batch_size = batch_size
        self.index_batch_size = index_batch_size
        self.follow_links = follow_links
        self.include_hidden = include_hidden
        self.max_results = max_results

    def scan(
        self,
        roots: list[str],
        filt: SearchFilter,
        cancel: threading.Event,
        on_batch: Optional[BatchCallback] = None,
        on_index: Optional[BatchCallback] = None,
        on_progress: Optional[ProgressCallback] = None,
        on_error: Optional[ErrorCallback] = None,
    ) -> ScanStats:
        stats = ScanStats()
        start = time.perf_counter()
        pending: list[Item] = []
        index_pending: list[Item] = []
        visited_realpaths: set[str] = set()

        def flush_batch() -> None:
            if pending and on_batch:
                on_batch(pending.copy())
            pending.clear()

        def flush_index() -> None:
            if index_pending and on_index:
                on_index(index_pending.copy())
            index_pending.clear()

        def report_error(kind: str, path: str, message: str) -> None:
            stats.errors += 1
            if on_error:
                on_error(kind, path, message)

        stack: list[tuple[str, int]] = [(ensure_long_path(root), 0) for root in roots]
        for root in roots:
            visited_realpaths.add(os.path.realpath(root))

        while stack:
            if cancel.is_set():
                stats.cancelled = True
                break
            dir_path, depth = stack.pop()
            stats.visited += 1
            if on_progress:
                on_progress(stats.visited, stats.skipped, stats.errors, dir_path.replace("\\\\?\\", ""))
            try:
                it = os.scandir(dir_path)
            except FileNotFoundError:
                stats.skipped += 1
                report_error("missing", dir_path, "Directory or drive no longer exists")
                continue
            except PermissionError:
                stats.skipped += 1
                report_error("permission", dir_path, "Access denied")
                continue
            except OSError as exc:
                stats.skipped += 1
                report_error("os-error", dir_path, str(exc))
                continue

            with it:
                try:
                    for entry in it:
                        if cancel.is_set():
                            stats.cancelled = True
                            break
                        try:
                            is_dir = entry.is_dir(follow_symlinks=False)
                            is_link = entry.is_symlink()
                            st = entry.stat(follow_symlinks=False)
                        except OSError:
                            stats.skipped += 1
                            report_error("entry-error", entry.path, "Cannot inspect entry")
                            continue

                        hidden = getattr(st, "st_file_attributes", 0) & FILE_ATTRIBUTE_HIDDEN
                        if hidden and not (self.include_hidden or filt.include_hidden):
                            continue
                        if is_link and not self.follow_links:
                            continue
                        if is_dir and self.follow_links:
                            real = os.path.realpath(entry.path)
                            if real in visited_realpaths:
                                log.warning("cycle skipped: %s", entry.path)
                                continue
                            visited_realpaths.add(real)

                        size: Optional[int] = None
                        mtime: Optional[float] = st.st_mtime
                        if not is_dir:
                            size = st.st_size

                        item = Item(
                            name=entry.name,
                            path=entry.path.replace("\\\\?\\", ""),
                            is_dir=is_dir,
                            size=size,
                            mtime=mtime,
                            depth=depth + 1,
                        )
                        index_pending.append(item)
                        if len(index_pending) >= self.index_batch_size:
                            if cancel.is_set():
                                break
                            flush_index()

                        if stats.matched < self.max_results and matches(item, filt):
                            stats.matched += 1
                            pending.append(item)
                            if len(pending) >= self.batch_size:
                                flush_batch()
                        if stats.matched >= self.max_results:
                            stats.result_limit_hit = True

                        if is_dir:
                            stack.append((ensure_long_path(entry.path), depth + 1))
                except OSError as exc:
                    stats.skipped += 1
                    report_error("iterate-error", dir_path, str(exc))

        flush_batch()
        flush_index()
        stats.elapsed = time.perf_counter() - start
        return stats
