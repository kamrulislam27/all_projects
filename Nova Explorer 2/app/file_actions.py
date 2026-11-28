from __future__ import annotations

import os
import subprocess

NAME_COL, TYPE_COL, EXT_COL, SIZE_COL, MOD_COL, DEPTH_COL, PATH_COL = range(7)
COLUMNS = ["Name", "Type", "Extension", "Size", "Modified", "Depth", "Path"]


def path_exists(path: str) -> bool:
    try:
        return os.path.exists(path)
    except OSError:
        return False


def open_item(path: str) -> tuple[bool, str]:
    if not path_exists(path):
        return False, "Path no longer exists"
    try:
        os.startfile(path)  # type: ignore[attr-defined]
        return True, ""
    except OSError as exc:
        return False, str(exc)


def reveal_in_explorer(path: str) -> tuple[bool, str]:
    if not path_exists(path):
        return False, "Path no longer exists"
    try:
        subprocess.Popen(["explorer", "/select,", os.path.normpath(path)])
        return True, ""
    except OSError as exc:
        return False, str(exc)


def open_folder_in_explorer(path: str) -> tuple[bool, str]:
    if not path_exists(path) or not os.path.isdir(path):
        return False, "Folder no longer exists"
    try:
        subprocess.Popen(["explorer", os.path.normpath(path)])
        return True, ""
    except OSError as exc:
        return False, str(exc)


def copy_path_to_clipboard(path: str) -> bool:
    try:
        from PyQt6.QtWidgets import QApplication
        QApplication.clipboard().setText(path)
        return True
    except Exception:
        return False

