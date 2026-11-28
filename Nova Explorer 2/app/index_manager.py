from __future__ import annotations

import logging
import os
import sqlite3
import threading
import time
from typing import Optional

from app.search_engine import Item
from app.settings import data_dir

log = logging.getLogger("nova.index")


class IndexManager:
    """Persistent SQLite index of scanned entries (WAL mode, batched writes)."""

    SCHEMA = """
    CREATE TABLE IF NOT EXISTS entries (
        path TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        is_dir INTEGER NOT NULL,
        size INTEGER,
        mtime REAL,
        root TEXT,
        depth INTEGER
    );
    CREATE INDEX IF NOT EXISTS idx_entries_name ON entries(name);
    """

    def __init__(self, db_path: Optional[str] = None) -> None:
        self.db_path = db_path or os.path.join(data_dir(), "index.db")
        os.makedirs(os.path.dirname(self.db_path), exist_ok=True)
        self._conn = sqlite3.connect(self.db_path, check_same_thread=False)
        self._conn.execute("PRAGMA journal_mode=WAL;")
        self._conn.executescript(self.SCHEMA)
        self._conn.commit()
        self._lock = threading.Lock()

    def add_batch(self, items: list[Item], root: str) -> int:
        rows = [
            (item.path, item.name, int(item.is_dir), item.size, item.mtime, root, item.depth)
            for item in items
        ]
        with self._lock:
            self._conn.executemany(
                "INSERT OR REPLACE INTO entries (path, name, is_dir, size, mtime, root, depth) "
                "VALUES (?, ?, ?, ?, ?, ?, ?)",
                rows,
            )
            self._conn.commit()
        return len(rows)

    def search(self, query: str, root: Optional[str] = None, limit: int = 500) -> list[tuple]:
        sql = "SELECT path, name, is_dir, size, mtime, root, depth FROM entries WHERE lower(name) LIKE ?"
        params: list = [f"%{query.lower()}%"]
        if root:
            sql += " AND root = ?"
            params.append(root)
        sql += " ORDER BY is_dir DESC, mtime DESC LIMIT ?"
        params.append(limit)
        with self._lock:
            cur = self._conn.execute(sql, params)
            return cur.fetchall()

    def clear_root(self, root: str) -> None:
        with self._lock:
            self._conn.execute("DELETE FROM entries WHERE root = ?", (root,))
            self._conn.commit()

    def clear_all(self) -> None:
        with self._lock:
            self._conn.execute("DELETE FROM entries")
            self._conn.execute("VACUUM")
            self._conn.commit()

    def count(self) -> int:
        with self._lock:
            return self._conn.execute("SELECT COUNT(*) FROM entries").fetchone()[0]

    def db_size_bytes(self) -> int:
        try:
            return os.path.getsize(self.db_path)
        except OSError:
            return 0

    def vacuum(self) -> None:
        with self._lock:
            self._conn.execute("VACUUM")
            self._conn.commit()

    def close(self) -> None:
        with self._lock:
            self._conn.close()
