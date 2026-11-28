from __future__ import annotations

import ctypes
import logging
from dataclasses import dataclass
from typing import Optional

log = logging.getLogger("nova.drives")

DRIVE_UNKNOWN = 0
DRIVE_NO_ROOT_DIR = 1
DRIVE_REMOVABLE = 2
DRIVE_FIXED = 3
DRIVE_REMOTE = 4
DRIVE_CDROM = 5
DRIVE_RAMDISK = 6

DRIVE_TYPE_NAMES: dict[int, str] = {
    DRIVE_UNKNOWN: "Unknown",
    DRIVE_NO_ROOT_DIR: "No Root Directory",
    DRIVE_REMOVABLE: "Removable",
    DRIVE_FIXED: "Local Disk",
    DRIVE_REMOTE: "Network Drive",
    DRIVE_CDROM: "Optical Drive",
    DRIVE_RAMDISK: "RAM Disk",
}

DRIVE_CATEGORIES: dict[int, str] = {
    DRIVE_FIXED: "fixed",
    DRIVE_REMOVABLE: "removable",
    DRIVE_REMOTE: "network",
    DRIVE_CDROM: "optical",
    DRIVE_RAMDISK: "ramdisk",
    DRIVE_UNKNOWN: "other",
    DRIVE_NO_ROOT_DIR: "other",
}


def _windll():
    if not hasattr(ctypes, "windll"):
        raise OSError("Nova Explorer requires Windows")
    return ctypes.windll


@dataclass(frozen=True)
class DriveInfo:
    letter: str
    type_code: int
    type_name: str
    category: str
    label: Optional[str]
    filesystem: Optional[str]
    total_bytes: Optional[int]
    free_bytes: Optional[int]

    @property
    def root(self) -> str:
        return f"{self.letter}\\"

    @property
    def display(self) -> str:
        if self.label:
            return f"{self.letter} ({self.label})"
        return self.letter


def get_logical_drives() -> list[str]:
    """Return drive letters via GetLogicalDrives."""
    kernel = _windll().kernel32
    kernel.GetLogicalDrives.restype = ctypes.c_ulong
    mask = kernel.GetLogicalDrives()
    return [f"{chr(ord('A') + i)}:" for i in range(26) if mask & (1 << i)]


def get_drive_type(letter: str) -> int:
    """Return the DRIVE_* type constant for a drive letter via GetDriveTypeW."""
    kernel = _windll().kernel32
    kernel.GetDriveTypeW.argtypes = [ctypes.c_wchar_p]
    kernel.GetDriveTypeW.restype = ctypes.c_ulong
    return int(kernel.GetDriveTypeW(f"{letter}\\"))


def get_volume_info(letter: str) -> tuple[Optional[str], Optional[str]]:
    """Return (volume label, filesystem name) via GetVolumeInformationW."""
    root = f"{letter}\\"
    label_buf = ctypes.create_unicode_buffer(256)
    fs_buf = ctypes.create_unicode_buffer(256)
    serial = ctypes.c_ulong(0)
    max_component = ctypes.c_ulong(0)
    kernel = _windll().kernel32
    kernel.GetVolumeInformationW.argtypes = [
        ctypes.c_wchar_p,
        ctypes.POINTER(ctypes.c_wchar),
        ctypes.c_ulong,
        ctypes.POINTER(ctypes.c_ulong),
        ctypes.POINTER(ctypes.c_ulong),
        ctypes.POINTER(ctypes.c_wchar),
        ctypes.c_ulong,
        ctypes.c_ulong,
    ]
    kernel.GetVolumeInformationW.restype = ctypes.c_bool
    ok = kernel.GetVolumeInformationW(
        root,
        ctypes.cast(label_buf, ctypes.POINTER(ctypes.c_wchar)),
        256,
        ctypes.pointer(serial),
        ctypes.pointer(max_component),
        ctypes.cast(fs_buf, ctypes.POINTER(ctypes.c_wchar)),
        256,
        0,
    )
    if not ok:
        return None, None
    label = label_buf.value or None
    fs = fs_buf.value or None
    return label, fs


def get_capacity(letter: str) -> tuple[Optional[int], Optional[int]]:
    """Return (total_bytes, free_bytes) via GetDiskFreeSpaceExW."""
    root = f"{letter}\\"
    free_available = ctypes.c_ulonglong(0)
    total = ctypes.c_ulonglong(0)
    total_free = ctypes.c_ulonglong(0)
    kernel = _windll().kernel32
    kernel.GetDiskFreeSpaceExW.argtypes = [
        ctypes.c_wchar_p,
        ctypes.POINTER(ctypes.c_ulonglong),
        ctypes.POINTER(ctypes.c_ulonglong),
        ctypes.POINTER(ctypes.c_ulonglong),
    ]
    kernel.GetDiskFreeSpaceExW.restype = ctypes.c_bool
    ok = kernel.GetDiskFreeSpaceExW(
        root,
        ctypes.pointer(free_available),
        ctypes.pointer(total),
        ctypes.pointer(total_free),
    )
    if not ok:
        return None, None
    return int(total.value), int(free_available.value)


def detect_drives() -> list[DriveInfo]:
    """Discover all logical drives and their metadata."""
    drives: list[DriveInfo] = []
    for letter in get_logical_drives():
        type_code = get_drive_type(letter)
        label, filesystem = get_volume_info(letter)
        total, free = get_capacity(letter)
        info = DriveInfo(
            letter=letter,
            type_code=type_code,
            type_name=DRIVE_TYPE_NAMES.get(type_code, "Unknown"),
            category=DRIVE_CATEGORIES.get(type_code, "other"),
            label=label,
            filesystem=filesystem,
            total_bytes=total,
            free_bytes=free,
        )
        log.info("drive %s -> %s (%s)", letter, info.type_name, info.filesystem or "?")
        drives.append(info)
    return drives


def drive_exists(letter: str) -> bool:
    """A drive is usable only if it is mounted and has a root directory."""
    return get_drive_type(letter) not in (DRIVE_NO_ROOT_DIR, DRIVE_UNKNOWN)
