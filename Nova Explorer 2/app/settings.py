from __future__ import annotations

import os
import threading

from PyQt6.QtCore import QSettings


class Settings:
    """Persisted application settings backed by QSettings."""

    def __init__(self) -> None:
        self._settings = QSettings("Nova", "NovaExplorer")
        self._lock = threading.Lock()

    def get(self, key: str, default):
        with self._lock:
            value = self._settings.value(key, default)
        if isinstance(default, bool):
            return str(value).lower() == "true"
        if isinstance(default, int):
            try:
                return int(value)
            except (TypeError, ValueError):
                return default
        return value

    def set(self, key: str, value) -> None:
        with self._lock:
            self._settings.setValue(key, value)
            self._settings.sync()

    @property
    def debounce_ms(self) -> int:
        return max(150, min(1500, self.get("search/debounce_ms", 300)))

    @debounce_ms.setter
    def debounce_ms(self, value: int) -> None:
        self.set("search/debounce_ms", value)

    @property
    def batch_size(self) -> int:
        return max(50, min(1000, self.get("search/batch_size", 250)))

    @batch_size.setter
    def batch_size(self, value: int) -> None:
        self.set("search/batch_size", value)

    @property
    def max_results(self) -> int:
        return self.get("search/max_results", 100000)

    @max_results.setter
    def max_results(self, value: int) -> None:
        self.set("search/max_results", value)

    @property
    def include_hidden(self) -> bool:
        return self.get("search/include_hidden", False)

    @include_hidden.setter
    def include_hidden(self, value: bool) -> None:
        self.set("search/include_hidden", bool(value))

    @property
    def follow_links(self) -> bool:
        return self.get("search/follow_links", False)

    @follow_links.setter
    def follow_links(self, value: bool) -> None:
        self.set("search/follow_links", bool(value))

    @property
    def index_enabled(self) -> bool:
        return self.get("index/enabled", True)

    @index_enabled.setter
    def index_enabled(self, value: bool) -> None:
        self.set("index/enabled", bool(value))

    @property
    def nav_mode(self) -> str:
        """Folder double-click behaviour: 'in-app' or 'explorer'."""
        return self.get("ui/nav_mode", "in-app")

    @nav_mode.setter
    def nav_mode(self, value: str) -> None:
        self.set("ui/nav_mode", value)

    @property
    def db_path(self) -> str:
        base = os.environ.get("LOCALAPPDATA") or os.path.expanduser("~")
        return os.path.join(base, "NovaExplorer", "index.db")


def data_dir() -> str:
    base = os.environ.get("LOCALAPPDATA") or os.path.expanduser("~")
    return os.path.join(base, "NovaExplorer")
