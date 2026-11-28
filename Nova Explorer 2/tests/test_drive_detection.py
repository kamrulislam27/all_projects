from __future__ import annotations

import os

import pytest

from app.drive_detector import (
    DRIVE_CDROM,
    DRIVE_CATEGORIES,
    DRIVE_FIXED,
    DRIVE_NO_ROOT_DIR,
    DRIVE_RAMDISK,
    DRIVE_REMOTE,
    DRIVE_REMOVABLE,
    DRIVE_TYPE_NAMES,
    DRIVE_UNKNOWN,
    DriveInfo,
    detect_drives,
    drive_exists,
    get_drive_type,
    get_logical_drives,
)


def test_drive_constants():
    assert DRIVE_UNKNOWN == 0
    assert DRIVE_NO_ROOT_DIR == 1
    assert DRIVE_REMOVABLE == 2
    assert DRIVE_FIXED == 3
    assert DRIVE_REMOTE == 4
    assert DRIVE_CDROM == 5
    assert DRIVE_RAMDISK == 6


def test_drive_mappings():
    expected_codes = {
        DRIVE_UNKNOWN,
        DRIVE_NO_ROOT_DIR,
        DRIVE_REMOVABLE,
        DRIVE_FIXED,
        DRIVE_REMOTE,
        DRIVE_CDROM,
        DRIVE_RAMDISK,
    }
    assert set(DRIVE_TYPE_NAMES) == expected_codes
    assert set(DRIVE_CATEGORIES) == expected_codes
    assert DRIVE_TYPE_NAMES[DRIVE_FIXED] == "Local Disk"
    assert DRIVE_TYPE_NAMES[DRIVE_REMOVABLE] == "Removable"
    assert DRIVE_TYPE_NAMES[DRIVE_REMOTE] == "Network Drive"
    assert DRIVE_TYPE_NAMES[DRIVE_CDROM] == "Optical Drive"
    assert DRIVE_TYPE_NAMES[DRIVE_RAMDISK] == "RAM Disk"
    assert DRIVE_CATEGORIES[DRIVE_FIXED] == "fixed"
    assert DRIVE_CATEGORIES[DRIVE_REMOVABLE] == "removable"
    assert DRIVE_CATEGORIES[DRIVE_REMOTE] == "network"
    assert DRIVE_CATEGORIES[DRIVE_CDROM] == "optical"
    assert DRIVE_CATEGORIES[DRIVE_RAMDISK] == "ramdisk"


def test_drive_info_properties():
    info = DriveInfo(
        letter="C:",
        type_code=DRIVE_FIXED,
        type_name=DRIVE_TYPE_NAMES[DRIVE_FIXED],
        category=DRIVE_CATEGORIES[DRIVE_FIXED],
        label="System",
        filesystem="NTFS",
        total_bytes=1000,
        free_bytes=500,
    )
    assert info.root == "C:\\"
    assert info.display == "C: (System)"

    unlabeled = DriveInfo(
        letter="D:",
        type_code=DRIVE_REMOVABLE,
        type_name=DRIVE_TYPE_NAMES[DRIVE_REMOVABLE],
        category=DRIVE_CATEGORIES[DRIVE_REMOVABLE],
        label=None,
        filesystem=None,
        total_bytes=None,
        free_bytes=None,
    )
    assert unlabeled.root == "D:\\"
    assert unlabeled.display == "D:"


@pytest.mark.skipif(os.name != "nt", reason="Windows drive APIs required")
def test_windows_drive_apis():
    drives = detect_drives()
    assert drives

    valid_codes = set(DRIVE_TYPE_NAMES)
    for drive in drives:
        assert drive.letter.endswith(":")
        assert drive.letter[:-1].isalpha()
        assert drive.type_code in valid_codes
        assert drive.type_name == DRIVE_TYPE_NAMES.get(drive.type_code, "Unknown")
        assert drive.category == DRIVE_CATEGORIES.get(drive.type_code, "other")
        assert drive.root == drive.letter + "\\"
        assert drive.display == drive.letter or drive.display == f"{drive.letter} ({drive.label})"
        if drive.total_bytes is not None:
            assert drive.total_bytes >= 0
        if drive.free_bytes is not None:
            assert drive.free_bytes >= 0
        assert drive_exists(drive.letter) == (drive.type_code not in (DRIVE_NO_ROOT_DIR, DRIVE_UNKNOWN))

    letters = get_logical_drives()
    assert letters == [drive.letter for drive in drives]

    for letter in letters:
        assert get_drive_type(letter) in valid_codes
