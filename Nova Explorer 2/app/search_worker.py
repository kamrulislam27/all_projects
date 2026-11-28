from __future__ import annotations

import logging
import threading

from PyQt6.QtCore import QThread, pyqtSignal

from app.search_engine import Item, ScanStats, SearchEngine, SearchFilter

log = logging.getLogger("nova.worker")


class SearchWorker(QThread):
    """Runs SearchEngine off the UI thread and streams batches via signals."""

    batchReady = pyqtSignal(list)
    indexBatch = pyqtSignal(list)
    progress = pyqtSignal(int, int, int, str)
    error = pyqtSignal(str, str, str)
    scanFinished = pyqtSignal(object)

    def __init__(self, engine: SearchEngine, roots: list[str], filt: SearchFilter) -> None:
        super().__init__()
        self.engine = engine
        self.roots = roots
        self.filt = filt
        self.cancel_event = threading.Event()

    def cancel(self) -> None:
        self.cancel_event.set()

    def run(self) -> None:
        try:
            stats = self.engine.scan(
                self.roots,
                self.filt,
                self.cancel_event,
                on_batch=self.batchReady.emit,
                on_index=self.indexBatch.emit,
                on_progress=self.progress.emit,
                on_error=self.error.emit,
            )
            self.scanFinished.emit(stats)
        except Exception:
            log.exception("search worker crashed")
            self.error.emit("fatal", "", "Search worker crashed")
            self.scanFinished.emit(ScanStats(cancelled=True))
