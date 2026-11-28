"""
Nova Explorer - modern dark file explorer & deep search utility (Windows, PyQt6)

Run          : python nova_explorer.py   (first launch builds a saved index of all drives in the background)
Build assets : python nova_explorer.py --make-assets      (creates app.ico + app.manifest)
Build exe    : see the PyInstaller command at the bottom of this file
"""
from __future__ import annotations

import ctypes
import html
import os
import pickle
import re
import shutil
import struct
import subprocess
import sys
import time
from array import array
from collections import deque
from ctypes import wintypes
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path

from PyQt6.QtCore import (QAbstractTableModel, QBuffer, QByteArray, QIODevice, QModelIndex,
                          QPointF, QRectF, QSize, QStandardPaths, Qt, QThread, QTimer,
                          pyqtSignal)
from PyQt6.QtGui import (QBrush, QColor, QFont, QGuiApplication, QIcon, QKeySequence,
                         QLinearGradient, QPainter, QPainterPath, QPen, QPixmap, QShortcut)
from PyQt6.QtWidgets import (QAbstractItemView, QApplication, QButtonGroup, QFrame, QHBoxLayout,
                             QHeaderView, QLabel, QLineEdit, QListWidget, QListWidgetItem,
                             QMainWindow, QMenu, QProgressBar, QPushButton, QSizePolicy,
                             QSplitter, QStatusBar, QStyledItemDelegate, QTableView,
                             QToolButton, QVBoxLayout, QWidget)

# --------------------------------------------------------------------------- theme
BG, ACCENT, TEXT, MUTED = "#1E1E2E", "#7287FD", "#CDD6F4", "#A6ADC8"
IS_WIN = sys.platform == "win32"

# row layout: (name, type, depth, size, mtime, path, kind)
K_FILE, K_DIR, K_DRIVE, K_USB = 0, 1, 2, 3
MAX_RESULTS = 300_000

# --------------------------------------------------------------------------- Windows drive API
DRIVE_REMOVABLE, DRIVE_FIXED, DRIVE_REMOTE, DRIVE_CDROM, DRIVE_RAMDISK = 2, 3, 4, 5, 6
USB_BUS_TYPES = {7, 12, 13}  # USB, SD, MMC

if IS_WIN:
    k32 = ctypes.windll.kernel32
    k32.SetErrorMode(0x0001)  # SEM_FAILCRITICALERRORS: no "insert disk" popups
    k32.GetLogicalDrives.restype = wintypes.DWORD
    k32.GetDriveTypeW.argtypes = [wintypes.LPCWSTR]
    k32.GetDriveTypeW.restype = wintypes.UINT
    k32.GetVolumeInformationW.argtypes = [wintypes.LPCWSTR, wintypes.LPWSTR, wintypes.DWORD,
                                          ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p,
                                          wintypes.LPWSTR, wintypes.DWORD]
    k32.GetVolumeInformationW.restype = wintypes.BOOL
    k32.CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, ctypes.c_void_p,
                                wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]
    k32.CreateFileW.restype = wintypes.HANDLE
    k32.DeviceIoControl.argtypes = [wintypes.HANDLE, wintypes.DWORD, ctypes.c_void_p, wintypes.DWORD,
                                    ctypes.c_void_p, wintypes.DWORD,
                                    ctypes.POINTER(wintypes.DWORD), ctypes.c_void_p]
    k32.DeviceIoControl.restype = wintypes.BOOL
    k32.CloseHandle.argtypes = [wintypes.HANDLE]
    _INVALID_HANDLE = ctypes.c_void_p(-1).value


def drive_mask() -> int:
    return int(k32.GetLogicalDrives()) if IS_WIN else 0


def bus_type(letter: str) -> int:
    """Storage bus type of a volume (7 == USB). Lets us flag USB hard drives that report DRIVE_FIXED."""
    if not IS_WIN:
        return -1
    h = k32.CreateFileW(f"\\\\.\\{letter}:", 0, 3, None, 3, 0, None)
    if h is None or h == _INVALID_HANDLE:
        return -1
    try:
        query = ctypes.create_string_buffer(struct.pack("<IIB3x", 0, 0, 0), 12)  # StorageDeviceProperty
        out = ctypes.create_string_buffer(512)
        ret = wintypes.DWORD(0)
        ok = k32.DeviceIoControl(h, 0x2D1400, query, 12, out, 512, ctypes.byref(ret), None)
        return struct.unpack_from("<I", out.raw, 28)[0] if ok and ret.value >= 32 else -1
    finally:
        k32.CloseHandle(h)


@dataclass
class Drive:
    root: str
    label: str
    dtype: int
    usb: bool
    total: int
    free: int
    serial: int = 0

    @property
    def display(self) -> str:
        return f"{self.label} ({self.root.rstrip(chr(92) + '/') or self.root})"


def list_drives(bus_cache: dict) -> list[Drive]:
    if not IS_WIN:
        try:
            total, _, free = shutil.disk_usage("/")
        except OSError:
            total = free = 0
        return [Drive("/", "File System", DRIVE_FIXED, False, total, free)]
    drives, mask = [], drive_mask()
    for i in range(26):
        if not (mask >> i) & 1:
            continue
        letter, root = chr(65 + i), f"{chr(65 + i)}:\\"
        dtype = k32.GetDriveTypeW(root)
        if dtype in (DRIVE_FIXED, DRIVE_REMOVABLE, DRIVE_RAMDISK):
            buf = ctypes.create_unicode_buffer(261)
            serial = wintypes.DWORD(0)
            if not k32.GetVolumeInformationW(root, buf, 261, ctypes.byref(serial), None, None, None, 0):
                continue  # card reader without media / not ready
            try:
                total, _, free = shutil.disk_usage(root)
            except OSError:
                continue
            if dtype == DRIVE_FIXED and letter not in bus_cache:
                bus_cache[letter] = bus_type(letter)
            usb = dtype == DRIVE_REMOVABLE or bus_cache.get(letter, -1) in USB_BUS_TYPES
            drives.append(Drive(root, buf.value or ("USB Drive" if usb else "Local Disk"),
                                dtype, usb, total, free, serial.value))
        elif dtype == DRIVE_REMOTE:
            drives.append(Drive(root, "Network Drive", dtype, False, 0, 0))
        # DRIVE_CDROM skipped on purpose: avoids spin-up stalls
    return drives


# --------------------------------------------------------------------------- formatting helpers
def human_size(n: int) -> str:
    if n < 0:
        return ""
    if n < 1024:
        return f"{n} B"
    n = float(n)
    for unit in ("KB", "MB", "GB"):
        n /= 1024
        if n < 1024:
            return f"{n:.1f} {unit}"
    return f"{n / 1024:.2f} TB"


def fmt_time(ts: float) -> str:
    if not ts:
        return ""
    try:
        return datetime.fromtimestamp(ts).strftime("%Y-%m-%d  %H:%M")
    except (OSError, OverflowError, ValueError):
        return ""


def level_text(d: int) -> str:
    return "—" if d <= 0 else "Direct" if d == 1 else f"Level {d}"


def open_path(path: str) -> None:
    if IS_WIN:
        os.startfile(path)  # type: ignore[attr-defined]
    else:
        subprocess.Popen(["xdg-open", path])


def reveal_in_explorer(path: str) -> None:
    path = os.path.normpath(path)
    if not IS_WIN:
        subprocess.Popen(["xdg-open", os.path.dirname(path) or path])
    elif os.path.dirname(path) == path:  # drive root
        os.startfile(path)  # type: ignore[attr-defined]
    else:
        subprocess.Popen(f'explorer /select,"{path}"')


# --------------------------------------------------------------------------- icons (painted, no assets)
def _pm(draw, size: int = 64) -> QPixmap:
    pm = QPixmap(size, size)
    pm.fill(Qt.GlobalColor.transparent)
    p = QPainter(pm)
    p.setRenderHint(QPainter.RenderHint.Antialiasing)
    p.scale(size / 64, size / 64)
    p.setPen(Qt.PenStyle.NoPen)
    draw(p)
    p.end()
    return pm


def _poly(p: QPainter, pts) -> None:
    path = QPainterPath(QPointF(*pts[0]))
    for pt in pts[1:]:
        path.lineTo(*pt)
    path.closeSubpath()
    p.drawPath(path)


def d_folder(c):
    def draw(p):
        base = QColor(c)
        p.setBrush(base.darker(130))
        p.drawRoundedRect(QRectF(6, 11, 24, 14), 4, 4)
        g = QLinearGradient(0, 18, 0, 54)
        g.setColorAt(0, base.lighter(120))
        g.setColorAt(1, base)
        p.setBrush(QBrush(g))
        p.drawRoundedRect(QRectF(6, 18, 52, 36), 6, 6)
    return draw


def d_file(c):
    def draw(p):
        p.setBrush(QColor(c))
        _poly(p, [(14, 6), (38, 6), (52, 20), (52, 56), (14, 56)])
        p.setBrush(QColor(255, 255, 255, 110))
        _poly(p, [(38, 6), (38, 20), (52, 20)])
        p.setBrush(QColor(255, 255, 255, 200))
        for y, w in ((30, 24), (38, 24), (46, 15)):
            p.drawRoundedRect(QRectF(21, y, w, 3.6), 1.8, 1.8)
    return draw


def d_drive(p):
    p.setBrush(QColor("#8E9AB8"))
    p.drawRoundedRect(QRectF(5, 20, 54, 26), 7, 7)
    p.setBrush(QColor("#5B6078"))
    p.drawRoundedRect(QRectF(12, 29, 24, 7), 3, 3)
    p.setBrush(QColor("#A6E3A1"))
    p.drawEllipse(QRectF(44, 29, 7, 7))


def d_usb(p):
    p.setBrush(QColor("#CDD6F4"))
    p.drawRoundedRect(QRectF(23, 4, 18, 18), 3, 3)
    p.setBrush(QColor("#45475A"))
    p.drawRect(QRectF(27, 8, 4, 6))
    p.drawRect(QRectF(34, 8, 4, 6))
    p.setBrush(QColor(ACCENT))
    p.drawRoundedRect(QRectF(15, 20, 34, 40), 8, 8)
    p.setBrush(QColor(255, 255, 255, 220))
    p.drawEllipse(QRectF(27, 34, 10, 10))


def d_desktop(p):
    p.setBrush(QColor("#89B4FA"))
    p.drawRoundedRect(QRectF(5, 10, 54, 36), 6, 6)
    p.setBrush(QColor("#1E1E2E"))
    p.drawRoundedRect(QRectF(9, 14, 46, 28), 3, 3)
    p.setBrush(QColor("#89B4FA"))
    p.drawRect(QRectF(28, 46, 8, 7))
    p.drawRoundedRect(QRectF(18, 52, 28, 5), 2, 2)


def d_download(p):
    d_folder("#74C7EC")(p)
    p.setBrush(QColor(255, 255, 255, 235))
    p.drawRect(QRectF(29, 26, 6, 13))
    _poly(p, [(22, 38), (42, 38), (32, 49)])


def d_pictures(p):
    p.setBrush(QColor("#F38BA8"))
    p.drawRoundedRect(QRectF(5, 10, 54, 44), 7, 7)
    p.setBrush(QColor(255, 255, 255, 230))
    p.drawEllipse(QRectF(40, 17, 9, 9))
    p.setBrush(QColor(255, 255, 255, 190))
    _poly(p, [(10, 50), (25, 28), (36, 42), (42, 35), (54, 50)])


def d_search(p):
    p.setPen(QPen(QColor(MUTED), 6, Qt.PenStyle.SolidLine, Qt.PenCapStyle.RoundCap))
    p.setBrush(Qt.BrushStyle.NoBrush)
    p.drawEllipse(QRectF(10, 10, 31, 31))
    p.drawLine(36, 36, 54, 54)


def d_app(p):
    g = QLinearGradient(0, 0, 64, 64)
    g.setColorAt(0, QColor("#8FA0FF"))
    g.setColorAt(1, QColor("#5B6CF0"))
    p.setBrush(QBrush(g))
    p.drawRoundedRect(QRectF(2, 2, 60, 60), 15, 15)
    p.setBrush(QColor(255, 255, 255, 235))
    p.drawRoundedRect(QRectF(11, 15, 18, 10), 3, 3)
    p.drawRoundedRect(QRectF(11, 21, 42, 28), 5, 5)
    p.setPen(QPen(QColor(BG), 4.5, Qt.PenStyle.SolidLine, Qt.PenCapStyle.RoundCap))
    p.setBrush(Qt.BrushStyle.NoBrush)
    p.drawEllipse(QRectF(28, 29, 12, 12))
    p.drawLine(38, 39, 46, 47)


CATS = {
    "image": ("#F38BA8", "png jpg jpeg gif bmp webp svg ico tif tiff heic raw psd"),
    "video": ("#FAB387", "mp4 mkv avi mov wmv flv webm m4v mpg mpeg"),
    "audio": ("#CBA6F7", "mp3 wav flac aac ogg m4a wma opus"),
    "archive": ("#F9E2AF", "zip rar 7z tar gz bz2 xz iso cab"),
    "code": ("#A6E3A1", "py js ts jsx tsx java c cpp h hpp cs go rs php rb html htm css json xml yml "
                         "yaml sh bat ps1 sql md ini cfg toml kt swift dart vue"),
    "doc": ("#89B4FA", "doc docx pdf txt rtf odt ppt pptx log epub"),
    "sheet": ("#94E2D5", "xls xlsx csv ods tsv"),
    "exe": ("#EBA0AC", "exe msi dll sys apk com scr lnk"),
}
EXT_CAT = {e: k for k, (_, es) in CATS.items() for e in es.split()}
_ICONS: dict[str, QIcon] = {}


def icon(key: str) -> QIcon:
    ic = _ICONS.get(key)
    if ic is None:
        if key.startswith("file:"):
            draw = d_file(CATS.get(key[5:], ("#7F849C",))[0])
        else:
            draw = {"folder": d_folder("#F6C65B"), "drive": d_drive, "usb": d_usb,
                    "desktop": d_desktop, "download": d_download, "documents": d_file("#89B4FA"),
                    "pictures": d_pictures, "search": d_search}[key]
        ic = _ICONS[key] = QIcon(_pm(draw))
    return ic


def row_icon(r: tuple) -> QIcon:
    k = r[6]
    if k == K_DIR:
        return icon("folder")
    if k == K_DRIVE:
        return icon("drive")
    if k == K_USB:
        return icon("usb")
    ext = os.path.splitext(r[0])[1][1:].lower()
    return icon("file:" + EXT_CAT.get(ext, "generic"))


def app_icon() -> QIcon:
    return QIcon(_pm(d_app, 256))


# --------------------------------------------------------------------------- scanning worker
def make_row(e: os.DirEntry, depth: int, is_dir: bool) -> tuple:
    try:
        st = e.stat(follow_symlinks=False)
        size, mt = st.st_size, st.st_mtime
    except OSError:
        size, mt = 0, 0.0
    if is_dir:
        return (e.name, "Folder", depth, -1, mt, e.path, K_DIR)
    ext = os.path.splitext(e.name)[1]
    return (e.name, f"{ext[1:].upper()} file" if len(ext) > 1 else "File", depth, size, mt, e.path, K_FILE)


def can_descend(e: os.DirEntry) -> bool:
    """Never follow symlinks / junctions (avoids loops like 'Application Data')."""
    try:
        if e.is_symlink():
            return False
        if IS_WIN:
            st = e.stat(follow_symlinks=False)
            if st.st_file_attributes & 0x400 and getattr(st, "st_reparse_tag", 0) in (0xA0000003, 0xA000000C):
                return False
        return True
    except OSError:
        return False


def drive_key(path: str) -> str:
    """Index key of the drive a path lives on ('C:\\' on Windows)."""
    if IS_WIN:
        d = os.path.splitdrive(path)[0]
        return d.upper() + "\\" if d else path
    return "/"


class ScanWorker(QThread):
    """Folder listing (live) or search (uses the saved index; live scan only for unindexed drives)."""
    batch = pyqtSignal(int, list)               # gen, rows
    progress = pyqtSignal(int, int, str)        # gen, scanned, current dir
    done = pyqtSignal(int, int, int, float, str)  # gen, scanned, matched, seconds, state

    def __init__(self, gen, roots, query, filt, browse, index=None, pending=()):
        super().__init__()
        self.gen, self.roots, self.filt, self.browse = gen, roots, filt, browse
        self.index, self.pending = index or {}, set(pending)
        self.terms = [t for t in query.lower().split() if t]
        self.scanned = self.matched = 0
        self.buf: list = []
        self.last_emit = self.last_prog = time.perf_counter()

    def _accept(self, is_dir: bool) -> bool:
        return self.filt == 0 or (self.filt == 1 and is_dir) or (self.filt == 2 and not is_dir)

    def _tick(self) -> None:
        now = time.perf_counter()
        if self.buf and (len(self.buf) >= 400 or now - self.last_emit > 0.08):
            self.batch.emit(self.gen, self.buf)
            self.buf, self.last_emit = [], now

    def run(self) -> None:
        t0 = time.perf_counter()
        state, partial = "ok", False
        try:
            if self.browse:
                state = self._browse(self.roots[0])
            else:
                for root in self.roots:
                    key = drive_key(root)
                    if key in self.index:
                        state = self._search_index(self.index[key], root)
                    elif key in self.pending:
                        partial = True          # that drive's index is still being built
                    else:
                        state = self._search_live(root)  # e.g. network drives
                    if state != "ok":
                        break
        except Exception:  # never let a worker die silently mid-scan
            pass
        if self.buf:
            self.batch.emit(self.gen, self.buf)
        if state == "ok" and partial:
            state = "partial"
        self.done.emit(self.gen, self.scanned, self.matched, time.perf_counter() - t0, state)

    def _browse(self, folder: str) -> str:
        rows, state = [], "ok"
        try:
            with os.scandir(folder) as it:
                for e in it:
                    if self.isInterruptionRequested():
                        state = "stopped"
                        break
                    self.scanned += 1
                    try:
                        is_dir = e.is_dir(follow_symlinks=False) or (e.is_symlink() and e.is_dir())
                    except OSError:
                        is_dir = False
                    if self._accept(is_dir):
                        rows.append(make_row(e, 1, is_dir))
        except OSError:
            pass
        rows.sort(key=lambda r: (r[6] == K_FILE, r[0].lower()))
        self.matched = len(rows)
        for i in range(0, len(rows), 2000):
            self.batch.emit(self.gen, rows[i:i + 2000])
        return state

    def _search_index(self, data: dict, root: str) -> str:
        paths, sizes, mtimes, dirs = data["paths"], data["sizes"], data["mtimes"], data["dirs"]
        terms, filt, sep = self.terms, self.filt, os.sep
        prefix = root if root.endswith(sep) else root + sep
        start, plow = len(prefix), prefix.lower()
        whole = len(prefix) <= 3  # whole-drive scope: every entry is inside it
        base = self.scanned
        for i, p in enumerate(paths):
            if not i & 8191:
                if self.isInterruptionRequested():
                    self.scanned = base + i
                    return "stopped"
                self._tick()
                self.progress.emit(self.gen, base + i, root)
            isd = dirs[i]
            if (filt == 1 and not isd) or (filt == 2 and isd):
                continue
            if whole:
                rel = p[start:].lower()
            else:
                low = p.lower()
                if not low.startswith(plow):
                    continue
                rel = low[start:]
            if all(t in rel for t in terms):
                name = p[p.rfind(sep) + 1:]
                depth = rel.count(sep) + 1
                if isd:
                    self.buf.append((name, "Folder", depth, -1, mtimes[i], p, K_DIR))
                else:
                    ext = os.path.splitext(name)[1]
                    self.buf.append((name, f"{ext[1:].upper()} file" if len(ext) > 1 else "File",
                                     depth, sizes[i], mtimes[i], p, K_FILE))
                self.matched += 1
                if self.matched >= MAX_RESULTS:
                    return "limit"
        self.scanned = base + len(paths)
        return "ok"

    def _search_live(self, root: str) -> str:
        terms = self.terms
        queue = deque([(root, 1, "")])  # breadth-first: shallow hits appear first
        while queue:
            d, depth, rel = queue.popleft()
            if self.isInterruptionRequested():
                return "stopped"
            try:
                it = os.scandir(d)
            except OSError:  # permissions, vanished dirs, etc. -> keep going
                continue
            with it:
                try:
                    for e in it:
                        self.scanned += 1
                        try:
                            is_dir = e.is_dir(follow_symlinks=False)
                        except OSError:
                            is_dir = False
                        low = rel + e.name.lower()
                        if self._accept(is_dir) and all(t in low for t in terms):
                            self.buf.append(make_row(e, depth, is_dir))
                            self.matched += 1
                        if is_dir and can_descend(e):
                            queue.append((e.path, depth + 1, low + os.sep))
                        if not self.scanned & 127:
                            if self.isInterruptionRequested():
                                return "stopped"
                            self._tick()
                            now = time.perf_counter()
                            if now - self.last_prog > 0.12:
                                self.progress.emit(self.gen, self.scanned, d)
                                self.last_prog = now
                            if self.matched >= MAX_RESULTS:
                                return "limit"
                except OSError:
                    pass
        return "ok"


# --------------------------------------------------------------------------- persistent index
INDEX_DIR = Path(os.environ.get("LOCALAPPDATA") or Path.home()) / "NovaExplorer"
INDEX_MAX_AGE = 6 * 3600  # fixed drives are silently re-scanned in the background after this


def _index_file(key: str) -> Path:
    return INDEX_DIR / f"index_{re.sub(r'[^A-Za-z0-9]', '_', key)}.pkl"


def load_index(key: str, serial: int):
    try:
        with open(_index_file(key), "rb") as f:
            data = pickle.load(f)
        if data.get("ver") == 1 and data.get("serial") == serial:
            return data
    except Exception:
        pass
    return None


def save_index(key: str, data: dict) -> None:
    try:
        INDEX_DIR.mkdir(parents=True, exist_ok=True)
        tmp = _index_file(key).with_suffix(".tmp")
        with open(tmp, "wb") as f:
            pickle.dump(data, f, protocol=pickle.HIGHEST_PROTOCOL)
        os.replace(tmp, _index_file(key))
    except OSError:
        pass


class IndexWorker(QThread):
    """Loads the saved index of each drive (instant), then re-scans it only if missing/stale."""
    ready = pyqtSignal(str, object, bool)   # drive key, index data, loaded_from_cache
    progress = pyqtSignal(str, int, str)    # drive key, items so far, current dir

    def __init__(self, drives: list, force: bool):
        super().__init__()
        self.drives, self.force = drives, force

    def run(self) -> None:
        for d in self.drives:
            if self.isInterruptionRequested():
                return
            fresh = False
            if not self.force:
                data = load_index(d.root, d.serial)
                if data:
                    self.ready.emit(d.root, data, True)
                    # USB sticks change often -> always refresh them; fixed drives only when stale
                    fresh = (not d.usb) and time.time() - data["built"] < INDEX_MAX_AGE
            if fresh:
                continue
            data = self._scan(d)
            if data is None:
                return  # interrupted (app closing)
            save_index(d.root, data)
            self.ready.emit(d.root, data, False)

    def _scan(self, d):
        paths: list[str] = []
        sizes, mtimes, dirs = array("q"), array("d"), bytearray()
        queue, last, n = deque([d.root]), time.perf_counter(), 0
        while queue:
            cur = queue.popleft()
            try:
                it = os.scandir(cur)
            except OSError:
                continue
            with it:
                try:
                    for e in it:
                        try:
                            is_dir = e.is_dir(follow_symlinks=False)
                        except OSError:
                            is_dir = False
                        try:
                            st = e.stat(follow_symlinks=False)
                            size, mt = (-1 if is_dir else st.st_size), st.st_mtime
                        except OSError:
                            size, mt = -1, 0.0
                        paths.append(e.path)
                        sizes.append(size)
                        mtimes.append(mt)
                        dirs.append(1 if is_dir else 0)
                        if is_dir and can_descend(e):
                            queue.append(e.path)
                        n += 1
                        if not n & 255:
                            if self.isInterruptionRequested():
                                return None
                            now = time.perf_counter()
                            if now - last > 0.2:
                                self.progress.emit(d.root, n, cur)
                                last = now
                except OSError:
                    pass
        return {"ver": 1, "built": time.time(), "serial": d.serial,
                "paths": paths, "sizes": sizes, "mtimes": mtimes, "dirs": dirs}


# --------------------------------------------------------------------------- table model
class ResultsModel(QAbstractTableModel):
    HEAD = ("Name", "Type", "Level", "Size", "Last Modified", "Full Path")
    KEYS = (lambda r: r[0].lower(), lambda r: r[1].lower(), lambda r: r[2],
            lambda r: r[3], lambda r: r[4], lambda r: r[5].lower())

    def __init__(self, parent=None):
        super().__init__(parent)
        self.rows: list[tuple] = []
        self._sort = (-1, Qt.SortOrder.AscendingOrder)

    def rowCount(self, parent=QModelIndex()):
        return 0 if parent.isValid() else len(self.rows)

    def columnCount(self, parent=QModelIndex()):
        return len(self.HEAD)

    def headerData(self, section, orientation, role=Qt.ItemDataRole.DisplayRole):
        if role == Qt.ItemDataRole.DisplayRole and orientation == Qt.Orientation.Horizontal:
            return self.HEAD[section]
        return None

    def data(self, index, role=Qt.ItemDataRole.DisplayRole):
        if not index.isValid():
            return None
        r, c = self.rows[index.row()], index.column()
        if role == Qt.ItemDataRole.DisplayRole:
            return (r[0], r[1], level_text(r[2]), human_size(r[3]), fmt_time(r[4]), r[5])[c]
        if role == Qt.ItemDataRole.DecorationRole and c == 0:
            return row_icon(r)
        if role == Qt.ItemDataRole.TextAlignmentRole and c == 3:
            return (Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter).value
        if role == Qt.ItemDataRole.ToolTipRole and c in (0, 5):
            return r[5]
        return None

    def add_rows(self, new: list) -> None:
        if new:
            n = len(self.rows)
            self.beginInsertRows(QModelIndex(), n, n + len(new) - 1)
            self.rows.extend(new)
            self.endInsertRows()

    def clear(self) -> None:
        self.beginResetModel()
        self.rows = []
        self.endResetModel()

    def sort(self, column, order=Qt.SortOrder.AscendingOrder):
        self._sort = (column, order)
        if column < 0 or not self.rows:
            return
        self.layoutAboutToBeChanged.emit()
        self.rows.sort(key=self.KEYS[column], reverse=order == Qt.SortOrder.DescendingOrder)
        self.layoutChanged.emit()

    def resort(self) -> None:
        if self._sort[0] >= 0:
            self.sort(*self._sort)


class DriveDelegate(QStyledItemDelegate):
    """Draws a slim usage bar under drive entries in the sidebar."""

    def paint(self, painter, option, index):
        super().paint(painter, option, index)
        frac = index.data(Qt.ItemDataRole.UserRole + 1)
        if frac is None:
            return
        painter.save()
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        painter.setPen(Qt.PenStyle.NoPen)
        r = QRectF(option.rect.left() + 48, option.rect.bottom() - 13, option.rect.width() - 70, 5)
        painter.setBrush(QColor(255, 255, 255, 40))
        painter.drawRoundedRect(r, 2.5, 2.5)
        painter.setBrush(QColor("#F38BA8" if frac > 0.9 else ACCENT))
        painter.drawRoundedRect(QRectF(r.left(), r.top(), max(r.width() * frac, 5), r.height()), 2.5, 2.5)
        painter.restore()


# --------------------------------------------------------------------------- stylesheet
QSS = f"""
* {{ font-family: 'Segoe UI', 'Inter', sans-serif; font-size: 10pt; color: {TEXT}; }}
QMainWindow, #root {{ background: {BG}; }}
#glass {{ background: rgba(255,255,255,5%); border: 1px solid rgba(255,255,255,9%); border-radius: 14px; }}
QLineEdit {{ background: rgba(0,0,0,28%); border: 1px solid rgba(255,255,255,10%); border-radius: 10px;
            padding: 7px 12px; selection-background-color: {ACCENT}; }}
QLineEdit:focus {{ border: 1px solid {ACCENT}; }}
QPushButton {{ background: rgba(255,255,255,7%); border: 1px solid rgba(255,255,255,10%);
              border-radius: 10px; padding: 8px 14px; }}
QPushButton:hover {{ background: rgba(255,255,255,13%); }}
QPushButton:pressed {{ background: rgba(255,255,255,4%); }}
QPushButton#primary {{ background: {ACCENT}; border: none; color: #11111B; font-weight: 600; }}
QPushButton#primary:hover {{ background: #8A9BFF; }}
QPushButton#danger {{ background: rgba(243,139,168,18%); border: 1px solid #F38BA8; color: #F38BA8; font-weight: 600; }}
QPushButton#danger:hover {{ background: rgba(243,139,168,30%); }}
#seg {{ background: rgba(0,0,0,28%); border-radius: 11px; }}
QPushButton#segBtn {{ background: transparent; border: none; padding: 6px 12px; color: {MUTED}; border-radius: 8px; }}
QPushButton#segBtn:hover:!checked {{ background: rgba(255,255,255,8%); }}
QPushButton#segBtn:checked {{ background: {ACCENT}; color: #11111B; font-weight: 600; }}
#badge {{ border-radius: 9px; padding: 4px 10px; background: rgba(255,255,255,7%); color: {MUTED}; }}
#badge[state="busy"] {{ background: rgba(114,135,253,25%); color: #B4BEFE; }}
#badge[state="ok"] {{ background: rgba(166,227,161,14%); color: #A6E3A1; }}
#badge[state="warn"] {{ background: rgba(249,226,175,14%); color: #F9E2AF; }}
QListWidget#sidebar {{ background: transparent; border: none; outline: 0; }}
QListWidget#sidebar::item {{ padding: 4px 6px; border-radius: 10px; margin: 1px 6px; }}
QListWidget#sidebar::item:hover {{ background: rgba(255,255,255,6%); }}
QListWidget#sidebar::item:selected {{ background: rgba(114,135,253,22%); color: white; }}
QTableView {{ background: transparent; alternate-background-color: rgba(255,255,255,2%); border: none; outline: 0;
             selection-background-color: rgba(114,135,253,30%); selection-color: white; }}
QTableView::item {{ padding: 0 8px; border: none; }}
QHeaderView::section {{ background: transparent; color: {MUTED}; border: none;
                       border-bottom: 1px solid rgba(255,255,255,10%); padding: 8px; font-weight: 600; }}
QHeaderView::section:hover {{ color: white; }}
QScrollBar:vertical {{ background: transparent; width: 11px; margin: 2px; }}
QScrollBar:horizontal {{ background: transparent; height: 11px; margin: 2px; }}
QScrollBar::handle:vertical, QScrollBar::handle:horizontal {{ background: rgba(255,255,255,18%); border-radius: 4px; min-height: 30px; min-width: 30px; }}
QScrollBar::handle:vertical:hover, QScrollBar::handle:horizontal:hover {{ background: rgba(255,255,255,32%); }}
QScrollBar::add-line, QScrollBar::sub-line {{ height: 0; width: 0; }}
QScrollBar::add-page, QScrollBar::sub-page {{ background: none; }}
QToolButton#nav {{ background: rgba(255,255,255,7%); border-radius: 9px; padding: 3px 11px; font-size: 12pt; }}
QToolButton#nav:hover {{ background: rgba(255,255,255,14%); }}
QMenu {{ background: #2A2B3D; border: 1px solid rgba(255,255,255,12%); border-radius: 10px; padding: 6px; }}
QMenu::item {{ padding: 7px 26px 7px 14px; border-radius: 6px; }}
QMenu::item:selected {{ background: rgba(114,135,253,35%); }}
QMenu::separator {{ height: 1px; background: rgba(255,255,255,10%); margin: 5px 8px; }}
QStatusBar {{ background: #181825; }}
QStatusBar::item {{ border: none; }}
QStatusBar QLabel {{ color: {MUTED}; padding: 0 8px; }}
QProgressBar {{ background: rgba(255,255,255,8%); border: none; border-radius: 3px; }}
QProgressBar::chunk {{ background: {ACCENT}; border-radius: 3px; }}
QSplitter::handle {{ background: transparent; }}
QToolTip {{ background: #2A2B3D; color: {TEXT}; border: 1px solid rgba(255,255,255,15%); padding: 4px 8px; }}
"""


# --------------------------------------------------------------------------- main window
class MainWindow(QMainWindow):
    def __init__(self):
        super().__init__()
        self.setWindowTitle("Nova Explorer")
        self.setWindowIcon(app_icon())
        self.resize(1320, 820)
        self.setMinimumSize(980, 600)

        self.current_path: str | None = None
        self.mode = "pc"            # pc | browse | search
        self.query = ""
        self.history: list[str | None] = []
        self.worker: ScanWorker | None = None
        self.gen = 0
        self._retired: list[ScanWorker] = []
        self._everywhere = False
        self._bus_cache: dict = {}
        self.drives: list[Drive] = []
        self._mask = -1
        self.index: dict[str, dict] = {}      # drive key -> saved index
        self.pending: set[str] = set()         # drives whose first index is still being built
        self.indexer: IndexWorker | None = None
        self._busy = False
        self._partial = False

        self._build_ui()
        self._debounce = QTimer(self)
        self._debounce.setSingleShot(True)
        self._debounce.setInterval(350)
        self._debounce.timeout.connect(lambda: self.run_search())
        self.search.textChanged.connect(lambda _: self._debounce.start())
        self.search.returnPressed.connect(self._search_now)

        self.refresh_drives(force=True)
        self.navigate(None, push=False)

        self._poll = QTimer(self)  # live USB plug/unplug detection
        self._poll.setInterval(2500)
        self._poll.timeout.connect(self.poll_drives)
        self._poll.start()

    # ---- UI construction
    def _build_ui(self) -> None:
        root = QWidget(objectName="root")
        root.setAttribute(Qt.WidgetAttribute.WA_StyledBackground, True)
        self.setCentralWidget(root)
        lay = QVBoxLayout(root)
        lay.setContentsMargins(14, 14, 14, 10)
        lay.setSpacing(12)

        # header
        hdr = QFrame(objectName="glass")
        h = QHBoxLayout(hdr)
        h.setContentsMargins(14, 10, 14, 10)
        h.setSpacing(10)
        self.search = QLineEdit()
        self.search.setPlaceholderText("Search files and folders…   (Ctrl+F)")
        self.search.setClearButtonEnabled(True)
        self.search.setMinimumHeight(38)
        self.search.addAction(icon("search"), QLineEdit.ActionPosition.LeadingPosition)
        h.addWidget(self.search, 1)

        seg = QFrame(objectName="seg")
        sl = QHBoxLayout(seg)
        sl.setContentsMargins(3, 3, 3, 3)
        sl.setSpacing(2)
        self.filter_group = QButtonGroup(self)
        for i, t in enumerate(("All", "Folders Only", "Files Only")):
            b = QPushButton(t, objectName="segBtn")
            b.setCheckable(True)
            b.setChecked(i == 0)
            self.filter_group.addButton(b, i)
            sl.addWidget(b)
        self.filter_group.idClicked.connect(lambda _: self.refresh_current())
        h.addWidget(seg)

        self.btn_every = QPushButton("Search Everywhere", objectName="primary")
        self.btn_every.clicked.connect(self._search_everywhere)
        self.btn_stop = QPushButton("■  Stop", objectName="danger")
        self.btn_stop.clicked.connect(self.stop_search)
        self.btn_stop.hide()
        self.btn_refresh = QPushButton("⟳  Drives")
        self.btn_refresh.setToolTip("Re-scan mounted drives (F5 refreshes the current view)")
        self.btn_refresh.clicked.connect(lambda: self.refresh_drives(force=True))
        self.btn_reindex = QPushButton("↻  Re-index")
        self.btn_reindex.setToolTip("Rebuild the saved search index now (it also refreshes itself every few hours)")
        self.btn_reindex.clicked.connect(self.reindex_all)
        self.badge_state = QLabel("Idle", objectName="badge")
        self.badge_count = QLabel("0 items indexed", objectName="badge")
        for w in (self.btn_every, self.btn_stop, self.btn_refresh, self.btn_reindex, self.badge_state, self.badge_count):
            h.addWidget(w)
        self.set_badge(self.badge_state, "Idle", "ok")
        self.update_count_badge()
        lay.addWidget(hdr)

        # body
        split = QSplitter()
        split.setHandleWidth(10)
        side = QFrame(objectName="glass")
        sv = QVBoxLayout(side)
        sv.setContentsMargins(4, 8, 4, 8)
        self.sidebar = QListWidget(objectName="sidebar")
        self.sidebar.setIconSize(QSize(26, 26))
        self.sidebar.setItemDelegate(DriveDelegate(self.sidebar))
        self.sidebar.setVerticalScrollMode(QAbstractItemView.ScrollMode.ScrollPerPixel)
        self.sidebar.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        self.sidebar.itemClicked.connect(self.on_sidebar_click)
        sv.addWidget(self.sidebar)
        side.setMinimumWidth(250)
        side.setMaximumWidth(380)

        main = QFrame(objectName="glass")
        mv = QVBoxLayout(main)
        mv.setContentsMargins(14, 12, 14, 8)
        mv.setSpacing(8)
        nav = QHBoxLayout()
        nav.setSpacing(6)
        for txt, tip, fn in (("‹", "Back (Alt+Left)", self.go_back), ("↑", "Up (Alt+Up)", self.go_up),
                             ("⌂", "This PC", lambda: self.navigate(None))):
            b = QToolButton(objectName="nav")
            b.setText(txt)
            b.setToolTip(tip)
            b.clicked.connect(fn)
            nav.addWidget(b)
        self.crumbs = QLabel()
        self.crumbs.setTextFormat(Qt.TextFormat.RichText)
        self.crumbs.setSizePolicy(QSizePolicy.Policy.Ignored, QSizePolicy.Policy.Preferred)
        self.crumbs.linkActivated.connect(lambda href: self.navigate(None if href == "pc:" else href))
        nav.addWidget(self.crumbs, 1)
        mv.addLayout(nav)

        self.model = ResultsModel(self)
        self.table = QTableView()
        t = self.table
        t.setModel(self.model)
        t.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        t.setSelectionMode(QAbstractItemView.SelectionMode.ExtendedSelection)
        t.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        t.setHorizontalScrollMode(QAbstractItemView.ScrollMode.ScrollPerPixel)
        t.setVerticalScrollMode(QAbstractItemView.ScrollMode.ScrollPerPixel)
        t.setShowGrid(False)
        t.setAlternatingRowColors(True)
        t.setWordWrap(False)
        t.setTextElideMode(Qt.TextElideMode.ElideMiddle)
        t.setIconSize(QSize(22, 22))
        t.setSortingEnabled(True)
        t.horizontalHeader().setSortIndicator(-1, Qt.SortOrder.AscendingOrder)
        t.horizontalHeader().setHighlightSections(False)
        t.horizontalHeader().setStretchLastSection(True)
        t.horizontalHeader().setSectionResizeMode(QHeaderView.ResizeMode.Interactive)
        t.verticalHeader().setVisible(False)
        t.verticalHeader().setDefaultSectionSize(34)
        for i, w in enumerate((340, 110, 90, 100, 160)):
            t.setColumnWidth(i, w)
        t.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        t.customContextMenuRequested.connect(self.show_menu)
        t.doubleClicked.connect(lambda idx: self.open_row(self.model.rows[idx.row()]))
        mv.addWidget(t, 1)

        split.addWidget(side)
        split.addWidget(main)
        split.setStretchFactor(1, 1)
        split.setSizes([290, 1000])
        lay.addWidget(split, 1)

        # status bar
        sb = QStatusBar()
        sb.setSizeGripEnabled(False)
        self.setStatusBar(sb)
        self.lbl_count = QLabel("0 items matched")
        self.lbl_path = QLabel("")
        self.lbl_path.setSizePolicy(QSizePolicy.Policy.Ignored, QSizePolicy.Policy.Preferred)
        self.lbl_prog = QLabel("")
        self.pbar = QProgressBar()
        self.pbar.setRange(0, 0)
        self.pbar.setTextVisible(False)
        self.pbar.setFixedSize(140, 6)
        self.pbar.hide()
        sb.addWidget(self.lbl_count)
        sb.addWidget(self.lbl_path, 1)
        sb.addPermanentWidget(self.lbl_prog)
        sb.addPermanentWidget(self.pbar)

        # shortcuts
        def sc(seq, widget, fn, ctx=Qt.ShortcutContext.WindowShortcut):
            s = QShortcut(QKeySequence(seq), widget)
            s.setContext(ctx)
            s.activated.connect(fn)
        sc("Ctrl+F", self, lambda: (self.search.setFocus(), self.search.selectAll()))
        sc("F5", self, self.refresh_current)
        sc("Esc", self, self.stop_search)
        sc("Alt+Left", self, self.go_back)
        sc("Alt+Up", self, self.go_up)
        for key in ("Return", "Enter"):
            sc(key, self.table, self.open_selected, Qt.ShortcutContext.WidgetWithChildrenShortcut)

    # ---- small helpers
    def set_badge(self, label: QLabel, text: str, state: str) -> None:
        label.setText(text)
        label.setProperty("state", state)
        label.style().unpolish(label)
        label.style().polish(label)

    def set_busy(self, busy: bool) -> None:
        self._busy = busy
        self.btn_stop.setVisible(busy)
        self.btn_stop.setEnabled(busy)
        self.update_state_badge()

    def update_state_badge(self) -> None:
        if self._busy:
            self.set_badge(self.badge_state, "Scanning…", "busy")
        elif self.indexer is not None:
            self.set_badge(self.badge_state, "Indexing…", "busy")
        else:
            self.set_badge(self.badge_state, "Idle", "ok")
        self.pbar.setVisible(self._busy or self.indexer is not None)

    def update_count_badge(self) -> None:
        total = sum(len(d["paths"]) for d in self.index.values())
        self.set_badge(self.badge_count, f"{total:,} items indexed", "ok" if total else "warn")

    def elide(self, text: str) -> str:
        return self.lbl_path.fontMetrics().elidedText(text, Qt.TextElideMode.ElideMiddle, max(300, self.width() // 2))

    def all_roots(self) -> list[str]:
        roots = [d.root for d in self.drives if d.dtype != DRIVE_REMOTE]
        return roots or [os.path.expanduser("~")]

    # ---- drives / sidebar
    def refresh_drives(self, force: bool = False) -> None:
        if force:
            self._bus_cache.clear()
        self.drives = list_drives(self._bus_cache)
        self._mask = drive_mask()
        self.populate_sidebar()
        if self.mode == "pc":
            self.show_pc()
        if force:
            self.lbl_prog.setText(f"{len(self.drives)} drive(s) detected")
        self.sync_index()

    def poll_drives(self) -> None:
        if drive_mask() != self._mask:
            self.refresh_drives()
            self.lbl_prog.setText("Drive change detected")
            if self.current_path and not os.path.isdir(self.current_path):
                self.navigate(None, push=False)

    def populate_sidebar(self) -> None:
        sb = self.sidebar
        sb.clear()

        def section(text):
            it = QListWidgetItem(text)
            it.setFlags(Qt.ItemFlag.NoItemFlags)
            f = QFont()
            f.setPointSize(8)
            f.setBold(True)
            it.setFont(f)
            it.setForeground(QColor(MUTED))
            it.setSizeHint(QSize(0, 34))
            sb.addItem(it)

        def entry(text, ic, path, frac=None, height=40):
            it = QListWidgetItem(ic, text)
            it.setData(Qt.ItemDataRole.UserRole, path)
            if frac is not None:
                it.setData(Qt.ItemDataRole.UserRole + 1, frac)
            it.setSizeHint(QSize(0, height))
            sb.addItem(it)

        section("QUICK ACCESS")
        SL = QStandardPaths.StandardLocation
        for title, loc, key in (("Desktop", SL.DesktopLocation, "desktop"),
                                ("Downloads", SL.DownloadLocation, "download"),
                                ("Documents", SL.DocumentsLocation, "documents"),
                                ("Pictures", SL.PicturesLocation, "pictures")):
            p = QStandardPaths.writableLocation(loc)
            if p and os.path.isdir(p):
                entry(title, icon(key), os.path.normpath(p))
        section("DRIVES & EXTERNAL STORAGE")
        for d in self.drives:
            frac = (d.total - d.free) / d.total if d.total else None
            sub = f"{human_size(d.free)} free of {human_size(d.total)}" if d.total else d.label
            entry(f"{d.display}\n{sub}", icon("usb" if d.usb else "drive"), d.root, frac, 66)

    def on_sidebar_click(self, item: QListWidgetItem) -> None:
        p = item.data(Qt.ItemDataRole.UserRole)
        if p:
            self.navigate(p)

    # ---- navigation
    def drive_rows(self) -> list[tuple]:
        return [(d.display, "USB Drive" if d.usb else "Network Drive" if d.dtype == DRIVE_REMOTE else "Local Disk",
                 0, d.total if d.total else -1, 0.0, d.root, K_USB if d.usb else K_DRIVE) for d in self.drives]

    def show_pc(self) -> None:
        self.model.clear()
        self.model.add_rows(self.drive_rows())
        self.lbl_count.setText(f"{len(self.model.rows)} drives")
        self.lbl_path.setText("This PC")

    def navigate(self, path: str | None, push: bool = True) -> None:
        self.cancel_worker()
        self._debounce.stop()
        self.search.blockSignals(True)
        self.search.clear()
        self.search.blockSignals(False)
        self._everywhere = False
        if path is not None:
            path = os.path.normpath(path)
            if not os.path.isdir(path):
                self.lbl_prog.setText(f"Cannot open: {path}")
                return
        if push and path != self.current_path:
            self.history.append(self.current_path)
        self.current_path = path
        self.update_crumbs()
        if path is None:
            self.mode = "pc"
            self.show_pc()
            self.set_busy(False)
            self.lbl_prog.setText("")
            return
        self.mode = "browse"
        self.lbl_path.setText(self.elide(path))
        self.start_worker([path], "", True)

    def go_back(self) -> None:
        if self.history:
            self.navigate(self.history.pop(), push=False)

    def go_up(self) -> None:
        if self.current_path:
            parent = os.path.dirname(self.current_path.rstrip("\\/")) if len(self.current_path) > 3 else ""
            self.navigate(parent if parent and parent != self.current_path else None)

    def update_crumbs(self) -> None:
        def link(text, href):
            return f'<a href="{html.escape(href)}" style="color:{ACCENT};text-decoration:none">{html.escape(text)}</a>'
        sep = f' <span style="color:{MUTED}">&nbsp;›&nbsp;</span> '
        parts = [link("This PC", "pc:")]
        if self.current_path:
            pp = Path(self.current_path).parts
            for i, part in enumerate(pp):
                parts.append(link(part.rstrip("\\/") or part, os.path.join(*pp[:i + 1])))
        text = sep.join(parts)
        if self.mode == "search":
            scope = "all drives" if (self._everywhere or not self.current_path) else "this folder"
            text += f'{sep}<span style="color:{MUTED}">search “{html.escape(self.query)}” in {scope}</span>'
        self.crumbs.setText(text)

    def refresh_current(self) -> None:
        if self.search.text().strip():
            self.run_search()
        elif self.mode == "pc":
            self.refresh_drives(force=True)
        else:
            self.navigate(self.current_path, push=False)

    # ---- searching
    def _search_now(self) -> None:
        self._debounce.stop()
        self.run_search()

    def _search_everywhere(self) -> None:
        self._debounce.stop()
        if not self.search.text().strip():
            self.search.setFocus()
            self.lbl_prog.setText("Type something to search for")
            return
        self.run_search(everywhere=True)

    def run_search(self, everywhere: bool | None = None) -> None:
        if everywhere is not None:
            self._everywhere = everywhere
        q = self.search.text().strip()
        if not q:
            if self.mode == "search":
                self.navigate(self.current_path, push=False)
            return
        roots = self.all_roots() if (self._everywhere or self.current_path is None) else [self.current_path]
        self.mode, self.query = "search", q
        self.update_crumbs()
        self.start_worker(roots, q, False)

    def stop_search(self) -> None:
        if self.worker and self.worker.isRunning():
            self.worker.requestInterruption()
            self.btn_stop.setEnabled(False)

    def start_worker(self, roots: list[str], query: str, browse: bool) -> None:
        self.cancel_worker()
        self.gen += 1
        self.model.clear()
        w = ScanWorker(self.gen, roots, query, self.filter_group.checkedId(), browse, dict(self.index), set(self.pending))
        w.batch.connect(self.on_batch)
        w.progress.connect(self.on_progress)
        w.done.connect(self.on_done)
        self.worker = w
        self.lbl_count.setText("0 items matched")
        self.lbl_prog.setText("")
        self.set_busy(True)
        w.start()

    def cancel_worker(self) -> None:
        w = self.worker
        if w is None:
            return
        self.worker = None
        self.gen += 1  # results from the old worker are ignored from now on
        w.requestInterruption()
        if w.isRunning():
            self._retired.append(w)
            w.finished.connect(lambda w=w: self._retired.remove(w) if w in self._retired else None)
        self.set_busy(False)

    def on_batch(self, gen: int, rows: list) -> None:
        if gen != self.gen:
            return
        self.model.add_rows(rows)
        self.lbl_count.setText(f"{len(self.model.rows):,} items matched")

    def on_progress(self, gen: int, scanned: int, current: str) -> None:
        if gen != self.gen:
            return
        self.lbl_prog.setText(f"Scanning… {scanned:,} checked")
        self.lbl_path.setText(self.elide(current))

    def on_done(self, gen: int, scanned: int, matched: int, secs: float, state: str) -> None:
        if gen != self.gen:
            return
        self.set_busy(False)
        self.model.resort()
        self.lbl_count.setText(f"{len(self.model.rows):,} items matched")
        self.lbl_path.setText(self.elide(self.current_path or "This PC"))
        self._partial = state == "partial"
        if state == "stopped":
            self.set_badge(self.badge_state, "Stopped", "warn")
        elif state == "limit":
            self.set_badge(self.badge_state, "Limit reached", "warn")
        word = {"ok": "Finished", "stopped": "Stopped", "limit": f"Stopped at {MAX_RESULTS:,} results",
                "partial": "Partial results - index still building"}[state]
        self.lbl_prog.setText(f"{word} in {secs:.2f}s")

    # ---- index management
    def sync_index(self) -> None:
        """Drop indexes of unplugged drives; index any mounted drive that has none yet."""
        live = {d.root: d for d in self.drives if d.dtype != DRIVE_REMOTE}
        for k in [k for k in self.index if k not in live]:
            del self.index[k]
        self.update_count_badge()
        if self.indexer is None:
            self.start_indexing([d for k, d in live.items() if k not in self.index and k not in self.pending])

    def start_indexing(self, drives: list, force: bool = False) -> None:
        if self.indexer is not None or not drives:
            return
        self.pending |= {d.root for d in drives}
        w = IndexWorker(drives, force)
        w.ready.connect(self.on_index_ready)
        w.progress.connect(self.on_index_progress)
        w.finished.connect(self.on_index_finished)
        self.indexer = w
        self.update_state_badge()
        w.start()

    def reindex_all(self) -> None:
        if self.indexer is not None:
            self.lbl_prog.setText("Indexing is already running")
            return
        self.start_indexing([d for d in self.drives if d.dtype != DRIVE_REMOTE], force=True)

    def on_index_progress(self, key: str, n: int, current: str) -> None:
        if not self._busy:
            self.lbl_prog.setText(f"Indexing {key}  ·  {n:,} items")
            self.lbl_path.setText(self.elide(current))

    def on_index_ready(self, key: str, data: dict, cached: bool) -> None:
        self.index[key] = data
        self.pending.discard(key)
        self.update_count_badge()
        if not self._busy:
            self.lbl_prog.setText(f"{'Loaded saved' if cached else 'Updated'} index for {key} ({len(data['paths']):,} items)")
        if self._partial and self.search.text().strip():
            self._partial = False
            self.run_search()  # earlier results were partial -> redo them with the finished index

    def on_index_finished(self) -> None:
        w, self.indexer = self.indexer, None
        if w is not None:
            w.wait()
        self.pending.clear()
        self.update_state_badge()
        self.sync_index()  # picks up drives plugged in while indexing

    # ---- actions
    def open_row(self, row: tuple) -> None:
        path = row[5]
        try:
            if row[6] >= K_DIR:
                self.navigate(path)
            else:
                open_path(path)
        except OSError as e:
            self.lbl_prog.setText(f"Could not open: {e}")

    def open_selected(self) -> None:
        idx = self.table.currentIndex()
        if idx.isValid():
            self.open_row(self.model.rows[idx.row()])

    def show_menu(self, pos) -> None:
        idx = self.table.indexAt(pos)
        if not idx.isValid():
            return
        if not self.table.selectionModel().isRowSelected(idx.row()):
            self.table.selectRow(idx.row())
        row = self.model.rows[idx.row()]
        m = QMenu(self)
        a_open = m.addAction("Open")
        a_reveal = m.addAction("Open Containing Folder in Explorer")
        m.addSeparator()
        a_copy = m.addAction("Copy Full Path")
        act = m.exec(self.table.viewport().mapToGlobal(pos))
        try:
            if act == a_open:
                self.open_row(row)
            elif act == a_reveal:
                reveal_in_explorer(row[5])
            elif act == a_copy:
                rows = sorted(i.row() for i in self.table.selectionModel().selectedRows())
                QGuiApplication.clipboard().setText("\n".join(self.model.rows[r][5] for r in rows))
                self.lbl_prog.setText("Path copied to clipboard")
        except OSError as e:
            self.lbl_prog.setText(f"Action failed: {e}")

    def closeEvent(self, ev) -> None:
        self.gen += 1
        threads = ([self.worker] if self.worker else []) + list(self._retired) + ([self.indexer] if self.indexer else [])
        for w in threads:
            w.requestInterruption()
        for w in threads:
            w.wait(3000)
        super().closeEvent(ev)


# --------------------------------------------------------------------------- assets + entry point
MANIFEST = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
    <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
  </requestedPrivileges></security></trustInfo>
  <application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
    <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
    <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
  </windowsSettings></application>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
    <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    <supportedOS Id="{1f676c76-80e1-4239-95bb-83d0f6d0da78}"/>
  </application></compatibility>
</assembly>
"""


def make_assets() -> None:
    """Write a multi-size app.ico (PNG frames) and app.manifest next to the script."""
    sizes = (16, 32, 48, 64, 128, 256)
    blobs = []
    for s in sizes:
        ba = QByteArray()
        buf = QBuffer(ba)
        buf.open(QIODevice.OpenModeFlag.WriteOnly)
        _pm(d_app, s).save(buf, "PNG")
        blobs.append(ba.data())
    off, entries = 6 + 16 * len(sizes), b""
    for s, b in zip(sizes, blobs):
        entries += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(b), off)
        off += len(b)
    Path("app.ico").write_bytes(struct.pack("<HHH", 0, 1, len(sizes)) + entries + b"".join(blobs))
    Path("app.manifest").write_text(MANIFEST, encoding="utf-8")
    print("Created app.ico and app.manifest")


def main() -> None:
    if "--make-assets" in sys.argv:
        app = QGuiApplication(sys.argv)  # must stay referenced while pixmaps are drawn
        make_assets()
        del app
        return
    if IS_WIN:
        try:
            ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID("NovaExplorer.App.1")
        except Exception:
            pass
    QApplication.setHighDpiScaleFactorRoundingPolicy(Qt.HighDpiScaleFactorRoundingPolicy.PassThrough)
    app = QApplication(sys.argv)
    app.setStyle("Fusion")
    app.setFont(QFont("Segoe UI", 10))
    app.setStyleSheet(QSS)
    app.setWindowIcon(app_icon())
    win = MainWindow()
    win.show()
    sys.exit(app.exec())


if __name__ == "__main__":
    main()

# ---------------------------------------------------------------------------
# BUILD (Windows, Python 3.10+):
#   pip install pyqt6 pyinstaller
#   python nova_explorer.py --make-assets
#   pyinstaller --noconsole --onefile --clean --name NovaExplorer --icon app.ico --manifest app.manifest nova_explorer.py
# Result: dist\NovaExplorer.exe
# ---------------------------------------------------------------------------