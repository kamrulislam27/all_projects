from __future__ import annotations

import logging
import os
from typing import Optional

from PyQt6.QtCore import QTimer, Qt
from PyQt6.QtGui import QAction
from PyQt6.QtWidgets import (
    QCheckBox,
    QComboBox,
    QHBoxLayout,
    QLabel,
    QLineEdit,
    QMainWindow,
    QMenu,
    QMessageBox,
    QPushButton,
    QTableView,
    QTreeWidget,
    QTreeWidgetItem,
    QVBoxLayout,
    QWidget,
)

from app.drive_detector import DRIVE_TYPE_NAMES, DriveInfo, detect_drives, drive_exists
from app.file_actions import copy_path_to_clipboard, open_folder_in_explorer, open_item, reveal_in_explorer
from app.index_manager import IndexManager
from app.models import ResultModel, ResultProxy
from app.search_engine import Item, ScanStats, SearchEngine, SearchFilter, format_size
from app.search_worker import SearchWorker
from app.settings import Settings

log = logging.getLogger("nova.window")

SPECIAL_FOLDERS = {"Desktop": "Desktop", "Documents": "Documents", "Downloads": "Downloads"}


class NovaWindow(QMainWindow):
    def __init__(self, settings: Optional[Settings] = None) -> None:
        super().__init__()
        self.setWindowTitle("Nova Explorer")
        self.resize(1280, 760)
        self.settings = settings or Settings()
        self.index = IndexManager() if self.settings.index_enabled else None

        self.drives: list[DriveInfo] = []
        self.roots: list[str] = []
        self.current_root_label = ""
        self._worker: Optional[SearchWorker] = None
        self._errors: list[tuple[str, str, str]] = []

        self.engine = SearchEngine(
            batch_size=self.settings.batch_size,
            max_results=self.settings.max_results,
            follow_links=self.settings.follow_links,
            include_hidden=self.settings.include_hidden,
        )
        self.model = ResultModel()
        self.proxy = ResultProxy()
        self.proxy.setSourceModel(self.model)

        self.debounce = QTimer(self)
        self.debounce.setSingleShot(True)
        self.debounce.timeout.connect(self._auto_search)

        self._build_ui()
        self._refresh_drives()
        self._build_menu()

    # ------------------------------------------------------------------ UI
    def _build_ui(self) -> None:
        central = QWidget()
        self.setCentralWidget(central)
        root_layout = QVBoxLayout(central)
        root_layout.setContentsMargins(0, 0, 0, 0)
        root_layout.setSpacing(0)

        header = QWidget()
        header.setProperty("Panel", True)
        hbar = QHBoxLayout(header)
        hbar.setContentsMargins(14, 10, 14, 10)
        hbar.setSpacing(10)

        logo = QLabel("Nova Explorer")
        logo.setProperty("LabelLogo", True)
        hbar.addWidget(logo)

        self.search_box = QLineEdit()
        self.search_box.setPlaceholderText("Search files and folders…")
        self.search_box.textChanged.connect(self._on_query_changed)
        hbar.addWidget(self.search_box, stretch=1)

        self.type_combo = QComboBox()
        self.type_combo.addItems(["All", "Folders", "Files"])
        self.type_combo.currentTextChanged.connect(self._on_filter_changed)
        hbar.addWidget(self.type_combo)

        self.ext_box = QLineEdit()
        self.ext_box.setPlaceholderText(".txt .pdf .png")
        self.ext_box.setFixedWidth(150)
        self.ext_box.textChanged.connect(self._on_filter_changed)
        hbar.addWidget(self.ext_box)

        self.hidden_check = QCheckBox("Hidden")
        self.hidden_check.toggled.connect(self._on_filter_changed)
        hbar.addWidget(self.hidden_check)

        self.path_check = QCheckBox("Search path")
        self.path_check.toggled.connect(self._on_filter_changed)
        hbar.addWidget(self.path_check)

        self.start_btn = QPushButton("Search")
        self.start_btn.setProperty("type", "accent")
        self.start_btn.clicked.connect(self.start_search)
        hbar.addWidget(self.start_btn)

        self.cancel_btn = QPushButton("Cancel")
        self.cancel_btn.setProperty("type", "danger")
        self.cancel_btn.setEnabled(False)
        self.cancel_btn.clicked.connect(self.cancel_search)
        hbar.addWidget(self.cancel_btn)

        root_layout.addWidget(header)

        body = QWidget()
        body_layout = QHBoxLayout(body)
        body_layout.setContentsMargins(0, 0, 0, 0)
        body_layout.setSpacing(0)

        self.tree = QTreeWidget()
        self.tree.setHeaderHidden(True)
        self.tree.setFixedWidth(240)
        self.tree.itemSelectionChanged.connect(self._on_tree_selection)
        body_layout.addWidget(self.tree)

        results_panel = QWidget()
        r_layout = QVBoxLayout(results_panel)
        r_layout.setContentsMargins(12, 8, 12, 8)
        r_layout.setSpacing(6)

        self.breadcrumb = QLabel("No location selected")
        self.breadcrumb.setProperty("Breadcrumb", True)
        r_layout.addWidget(self.breadcrumb)

        self.view = QTableView()
        self.view.setModel(self.proxy)
        self.view.setSortingEnabled(True)
        self.view.setSelectionBehavior(QTableView.SelectionBehavior.SelectRows)
        self.view.setAlternatingRowColors(True)
        self.view.verticalHeader().setVisible(False)
        self.view.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.view.customContextMenuRequested.connect(self._show_context_menu)
        self.view.doubleClicked.connect(self._on_item_double_clicked)
        self.view.setColumnWidth(0, 220)
        self.view.setColumnWidth(1, 70)
        self.view.setColumnWidth(2, 70)
        self.view.setColumnWidth(3, 90)
        self.view.setColumnWidth(4, 130)
        self.view.setColumnWidth(5, 70)
        r_layout.addWidget(self.view)
        body_layout.addWidget(results_panel, stretch=1)

        root_layout.addWidget(body, stretch=1)

        status_bar = self.statusBar()
        status_bar.setStyleSheet("padding: 6px 10px;")
        self.status_label = QLabel("Ready")
        status_bar.addWidget(self.status_label)
        self.progress_label = QLabel("")
        status_bar.addPermanentWidget(self.progress_label)
        self.error_btn = QPushButton(f"{len(self._errors)} errors")
        self.error_btn.setVisible(False)
        self.error_btn.clicked.connect(self._show_errors)
        status_bar.addPermanentWidget(self.error_btn)

    def _build_menu(self) -> None:
        menu_bar = self.menuBar()
        menu_bar.setVisible(True)

        settings_menu = menu_bar.addMenu("Settings")

        debounce_menu = settings_menu.addMenu("Debounce delay")
        for ms in (150, 300, 600):
            act = QAction(f"{ms} ms", self)
            act.triggered.connect(lambda checked=False, v=ms: self._set_setting("debounce", v))
            debounce_menu.addAction(act)

        batch_menu = settings_menu.addMenu("Result batch size")
        for size in (100, 250, 500):
            act = QAction(f"{size} items", self)
            act.triggered.connect(lambda checked=False, v=size: self._set_setting("batch", v))
            batch_menu.addAction(act)

        nav_menu = settings_menu.addMenu("Folder double-click")
        act_in_app = QAction("Navigate in-app", self)
        act_in_app.triggered.connect(lambda: self._set_setting("nav", "in-app"))
        nav_menu.addAction(act_in_app)
        act_explorer = QAction("Open in Windows Explorer", self)
        act_explorer.triggered.connect(lambda: self._set_setting("nav", "explorer"))
        nav_menu.addAction(act_explorer)

        links_act = QAction("Follow symlinks/junctions", self)
        links_act.setCheckable(True)
        links_act.setChecked(self.settings.follow_links)
        links_act.toggled.connect(lambda checked: self.settings.set("search/follow_links", checked))
        settings_menu.addAction(links_act)

        index_menu = menu_bar.addMenu("Index")
        stats_act = QAction("Index stats", self)
        stats_act.triggered.connect(self._show_index_stats)
        index_menu.addAction(stats_act)
        clear_act = QAction("Clear index", self)
        clear_act.triggered.connect(self._clear_index)
        index_menu.addAction(clear_act)

        tools_menu = menu_bar.addMenu("Tools")
        refresh_act = QAction("Refresh drives", self)
        refresh_act.triggered.connect(self._refresh_drives)
        tools_menu.addAction(refresh_act)

        help_menu = menu_bar.addMenu("Help")
        about_act = QAction("About Nova Explorer", self)
        about_act.triggered.connect(self._about)
        help_menu.addAction(about_act)

    def _set_setting(self, kind: str, value) -> None:
        if kind == "debounce":
            self.settings.debounce_ms = value
        elif kind == "batch":
            self.settings.batch_size = value
        elif kind == "nav":
            self.settings.nav_mode = value

    def _refresh_drives(self) -> None:
        try:
            self.drives = detect_drives()
        except Exception:
            log.exception("drive detection failed")
            self._status_msg("Drive detection failed", error=True)
            return
        self.tree.clear()
        all_item = QTreeWidgetItem(self.tree, ["All Drives"])
        all_item.setData(0, Qt.ItemDataRole.UserRole, "__all__")
        by_category: dict[str, list[DriveInfo]] = {}
        for drive in self.drives:
            by_category.setdefault(drive.category, []).append(drive)
        order = ["fixed", "removable", "network", "optical", "ramdisk", "other"]
        for category in order:
            group = by_category.get(category)
            if not group:
                continue
            group_item = QTreeWidgetItem(self.tree, [DRIVE_TYPE_NAMES[group[0].type_code]])
            group_item.setData(0, Qt.ItemDataRole.UserRole, "__cat:" + category)
            for drive in group:
                drive_item = QTreeWidgetItem(group_item, [drive.display])
                drive_item.setData(0, Qt.ItemDataRole.UserRole, drive.root)
                tip = drive.type_name
                if drive.filesystem:
                    tip += f" · {drive.filesystem}"
                if drive.total_bytes:
                    free = format_size(drive.free_bytes) if drive.free_bytes else "?"
                    tip += f" · {free} free of {format_size(drive.total_bytes)}"
                drive_item.setToolTip(0, tip)
        quick = QTreeWidgetItem(self.tree, ["Quick Access"])
        for name, folder in SPECIAL_FOLDERS.items():
            path = os.path.join(os.path.expanduser("~"), folder)
            if os.path.isdir(path):
                item = QTreeWidgetItem(quick, [name])
                item.setData(0, Qt.ItemDataRole.UserRole, os.path.normpath(path))
        self.tree.expandAll()

    # ------------------------------------------------------------- filtering
    def _current_filter(self) -> SearchFilter:
        extensions: Optional[set[str]] = None
        raw = self.ext_box.text().strip()
        if raw:
            extensions = set()
            for token in raw.replace(",", " ").split():
                token = token.lower().strip()
                if token:
                    extensions.add(token if token.startswith(".") else "." + token)
        return SearchFilter(
            query=self.search_box.text(),
            item_type={"All": "all", "Folders": "folders", "Files": "files"}[self.type_combo.currentText()],
            extensions=extensions,
            include_hidden=self.hidden_check.isChecked(),
            search_path=self.path_check.isChecked(),
            relative_to=self.roots[0] if len(self.roots) == 1 else None,
        )

    def _on_query_changed(self) -> None:
        if self._worker is not None:
            self.proxy.set_filter(self._current_filter())
            return
        self.debounce.stop()
        self.debounce.start(self.settings.debounce_ms)

    def _on_filter_changed(self) -> None:
        if self._worker is not None:
            self.proxy.set_filter(self._current_filter())

    def _auto_search(self) -> None:
        if self._worker is not None:
            return
        if not self.search_box.text().strip() or not self.roots:
            return
        self.start_search()

    # --------------------------------------------------------------- search
    def start_search(self) -> None:
        if self._worker is not None:
            return
        if not self.roots:
            self._status_msg("Select a drive or folder first", warning=True)
            return
        self.model.clear()
        self.proxy.set_filter(None)
        self._errors = []
        self.error_btn.setVisible(False)
        self._status_msg("Scanning…")
        self.start_btn.setEnabled(False)
        self.cancel_btn.setEnabled(True)

        filt = self._current_filter()
        self.engine.include_hidden = filt.include_hidden
        self.engine.follow_links = self.settings.follow_links
        self.engine.batch_size = self.settings.batch_size
        self.engine.max_results = self.settings.max_results

        self._worker = SearchWorker(self.engine, self.roots, filt)
        self._worker.batchReady.connect(self._on_batch)
        self._worker.indexBatch.connect(self._on_index_batch)
        self._worker.progress.connect(self._on_progress)
        self._worker.error.connect(self._on_error)
        self._worker.scanFinished.connect(self._on_finished)
        self._worker.start()

    def cancel_search(self) -> None:
        if self._worker is not None:
            self._worker.cancel()
            self._status_msg("Cancelling…", warning=True)

    def _on_batch(self, items: list) -> None:
        if self._worker is None:
            return
        self.model.add_items(items)
        self._status_msg(f"{self.model.rowCount():,} matches")

    def _on_index_batch(self, items: list) -> None:
        if self.index is None:
            return
        root = self.roots[0] if len(self.roots) == 1 else ";".join(self.roots)
        try:
            self.index.add_batch(items, root)
        except Exception:
            log.exception("index write failed")

    def _on_progress(self, visited: int, skipped: int, errors: int, current: str) -> None:
        self.progress_label.setText(f"{visited:,} dirs · {skipped:,} skipped · {current[:60]}")

    def _on_error(self, kind: str, path: str, message: str) -> None:
        self._errors.append((kind, path, message))
        log.warning("%s: %s (%s)", kind, path, message)
        self.error_btn.setText(f"{len(self._errors)} errors")
        self.error_btn.setVisible(True)

    def _on_finished(self, stats: ScanStats) -> None:
        self._worker = None
        self.start_btn.setEnabled(True)
        self.cancel_btn.setEnabled(False)
        self.progress_label.setText("")
        if stats.cancelled:
            self._status_msg(f"Cancelled after {stats.elapsed:.1f}s")
        elif stats.result_limit_hit:
            self._status_msg(f"Result limit reached ({stats.matched:,})", warning=True)
        else:
            self._status_msg(
                f"Done · {stats.matched:,} matches · {stats.visited:,} dirs · "
                f"{stats.errors} errors · {stats.elapsed:.1f}s"
            )

    def _show_errors(self) -> None:
        lines = "\n".join(f"[{kind}] {path} — {msg}" for kind, path, msg in self._errors[:50])
        QMessageBox.warning(self, "Scan errors", lines or "No errors recorded")

    # ------------------------------------------------------------- selection
    def _on_tree_selection(self) -> None:
        items = self.tree.selectedItems()
        if not items:
            return
        data = items[0].data(0, Qt.ItemDataRole.UserRole)
        if data == "__all__":
            self.roots = [d.root for d in self.drives if drive_exists(d.letter)]
            self.current_root_label = "All Drives"
        elif isinstance(data, str) and data.startswith("__cat:"):
            category = data.split(":", 1)[1]
            self.roots = [d.root for d in self.drives if d.category == category and drive_exists(d.letter)]
            first = next((d for d in self.drives if d.category == category), None)
            self.current_root_label = DRIVE_TYPE_NAMES[first.type_code] if first else category
        elif isinstance(data, str) and os.path.exists(data):
            self.roots = [data]
            self.current_root_label = data
        else:
            return
        self.breadcrumb.setText(self.current_root_label)
        self.model.clear()
        if self.search_box.text().strip():
            self.debounce.stop()
            self.debounce.start(50)

    # ------------------------------------------------------------- actions
    def _item_from_source(self, index) -> Optional[Item]:
        if not index.isValid():
            return None
        return index.data(Qt.ItemDataRole.UserRole)

    def _on_item_double_clicked(self, proxy_index) -> None:
        item = self._item_from_source(self.proxy.mapToSource(proxy_index))
        if item is None:
            return
        if item.is_dir and self.settings.nav_mode == "explorer":
            ok, err = open_folder_in_explorer(item.path)
            if not ok:
                self._status_msg(err, error=True)
            return
        if item.is_dir and self.settings.nav_mode == "in-app":
            self._navigate(item.path)
            return
        ok, err = open_item(item.path)
        if not ok:
            self._status_msg(err, error=True)

    def _show_context_menu(self, pos) -> None:
        proxy_index = self.view.indexAt(pos)
        if not proxy_index.isValid():
            return
        item = self._item_from_source(self.proxy.mapToSource(proxy_index))
        if item is None:
            return
        menu = QMenu(self)
        menu.addAction("Open", lambda: self._do_action(open_item, item.path))
        menu.addAction("Reveal in Explorer", lambda: self._do_action(reveal_in_explorer, item.path))
        if item.is_dir:
            menu.addAction("Open Folder in Explorer", lambda: self._do_action(open_folder_in_explorer, item.path))
            menu.addAction("Navigate Here", lambda: self._navigate(item.path))
        menu.addAction("Copy Path", lambda: copy_path_to_clipboard(item.path))
        menu.exec(self.view.viewport().mapToGlobal(pos))

    def _navigate(self, path: str) -> None:
        self.roots = [path]
        self.current_root_label = path
        self.breadcrumb.setText(path)
        self.model.clear()
        if self.search_box.text().strip():
            self.start_search()
        else:
            self.search_box.setText("*")
            self.start_search()

    def _do_action(self, fn, path: str) -> None:
        ok, err = fn(path)
        if not ok:
            self._status_msg(err, error=True)

    # --------------------------------------------------------------- index
    def _show_index_stats(self) -> None:
        if self.index is None:
            QMessageBox.information(self, "Index", "Indexing is disabled.")
            return
        size = format_size(self.index.db_size_bytes())
        QMessageBox.information(self, "Index", f"{self.index.count():,} indexed entries · {size}\n{self.index.db_path}")

    def _clear_index(self) -> None:
        if self.index is None:
            return
        self.index.clear_all()
        self._status_msg("Index cleared")

    # -------------------------------------------------------------- dialog
    def _about(self) -> None:
        QMessageBox.about(
            self,
            "About Nova Explorer",
            "Nova Explorer — deep file and folder search for Windows.\n\n"
            "Search drives and folders, stream results, cancel scans, "
            "and open or reveal items in Windows Explorer.",
        )

    # ------------------------------------------------------------- status
    def _status_msg(self, text: str, warning: bool = False, error: bool = False) -> None:
        self.status_label.setText(text)
        color = "#F38BA8" if error else "#F9E2AF" if warning else "#A6ADC8"
        self.status_label.setStyleSheet(f"color: {color};")

    def closeEvent(self, event) -> None:  # noqa: N802
        if self._worker is not None:
            self._worker.cancel()
            self._worker.wait(3000)
        if self.index is not None:
            self.index.close()
        super().closeEvent(event)
