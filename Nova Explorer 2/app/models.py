from __future__ import annotations

import datetime
import os
from typing import Optional

from PyQt6.QtCore import QAbstractTableModel, QModelIndex, QSortFilterProxyModel, Qt
from PyQt6.QtGui import QIcon
from PyQt6.QtWidgets import QApplication, QStyle

from app.file_actions import COLUMNS, DEPTH_COL, EXT_COL, MOD_COL, NAME_COL, PATH_COL, SIZE_COL, TYPE_COL
from app.search_engine import Item, SearchFilter, depth_label, format_size, matches, relative_path


class ResultModel(QAbstractTableModel):
    def __init__(self, root: str = "") -> None:
        super().__init__()
        self._items: list[Item] = []
        self._root = root

    def rowCount(self, parent: QModelIndex = QModelIndex()) -> int:
        return len(self._items) if not parent.isValid() else 0

    def columnCount(self, parent: QModelIndex = QModelIndex()) -> int:
        return len(COLUMNS)

    def headerData(self, section: int, orientation: Qt.Orientation, role: int = Qt.ItemDataRole.DisplayRole):
        if role == Qt.ItemDataRole.DisplayRole and orientation == Qt.Orientation.Horizontal:
            return COLUMNS[section]
        return None

    def data(self, index: QModelIndex, role: int = Qt.ItemDataRole.DisplayRole):
        if not index.isValid():
            return None
        item = self._items[index.row()]
        col = index.column()
        if role == Qt.ItemDataRole.DisplayRole:
            if col == NAME_COL:
                return item.name
            if col == TYPE_COL:
                return "Folder" if item.is_dir else "File"
            if col == EXT_COL:
                return item.extension
            if col == SIZE_COL:
                return format_size(item.size)
            if col == MOD_COL:
                if item.mtime is None:
                    return "—"
                import datetime
                return datetime.datetime.fromtimestamp(item.mtime).strftime("%Y-%m-%d %H:%M")
            if col == DEPTH_COL:
                return depth_label(item.depth)
            if col == PATH_COL:
                return relative_path(item, self._root)
            return None
        if role == Qt.ItemDataRole.DecorationRole and col == NAME_COL:
            style = QApplication.style()
            return style.standardIcon(
                QStyle.StandardPixmap.SP_DirIcon if item.is_dir else QStyle.StandardPixmap.SP_FileIcon
            )
        if role == Qt.ItemDataRole.ToolTipRole:
            return item.path
        if role == Qt.ItemDataRole.UserRole:
            return item
        if role == Qt.ItemDataRole.TextAlignmentRole:
            if col in (SIZE_COL, DEPTH_COL):
                return int(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)
        return None

    def add_items(self, items: list[Item]) -> None:
        if not items:
            return
        begin = len(self._items)
        self.beginInsertRows(QModelIndex(), begin, begin + len(items) - 1)
        self._items.extend(items)
        self.endInsertRows()

    def clear(self) -> None:
        self.beginResetModel()
        self._items.clear()
        self.endResetModel()

    def item_at(self, row: int) -> Optional[Item]:
        if 0 <= row < len(self._items):
            return self._items[row]
        return None


class ResultProxy(QSortFilterProxyModel):
    """Re-applies the current SearchFilter over already-collected rows."""

    def __init__(self, filt: Optional[SearchFilter] = None) -> None:
        super().__init__()
        self.setSortRole(Qt.ItemDataRole.DisplayRole)
        self._filt = filt

    def set_filter(self, filt: Optional[SearchFilter]) -> None:
        self._filt = filt
        self.invalidateFilter()

    def filterAcceptsRow(self, source_row: int, source_parent: QModelIndex) -> bool:
        if self._filt is None:
            return True
        model = self.sourceModel()
        index = model.index(source_row, 0, source_parent)
        item = model.data(index, Qt.ItemDataRole.UserRole)
        if item is None:
            return False
        return matches(item, self._filt)
