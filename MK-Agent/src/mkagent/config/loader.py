from __future__ import annotations

import os
from pathlib import Path
from typing import Any

import yaml

PROJECT_ROOT = Path(os.environ.get("MKAGENT_ROOT", r"F:\All Projects\MK-Agent"))
CONFIG_DIR = PROJECT_ROOT / "config"
SETTINGS_PATH = CONFIG_DIR / "settings.yaml"
PERMISSIONS_PATH = CONFIG_DIR / "permissions.yaml"
ENV_PATH = PROJECT_ROOT / ".env"


class ConfigError(Exception):
    pass


def _load_yaml(path: Path) -> dict[str, Any]:
    if not path.is_file():
        raise ConfigError(f"Missing config file: {path}")
    data = yaml.safe_load(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        raise ConfigError(f"Config root must be a mapping: {path}")
    return data


def load_settings(path: Path = SETTINGS_PATH) -> dict[str, Any]:
    return _load_yaml(path)


def load_permissions(path: Path = PERMISSIONS_PATH) -> dict[str, Any]:
    data = _load_yaml(path)
    for key in ("levels", "authorized_roots", "deny_roots", "rules", "approvals"):
        if key not in data:
            raise ConfigError(f"permissions.yaml missing required key: {key}")
    return data


def load_env(path: Path = ENV_PATH) -> dict[str, str]:
    values: dict[str, str] = {}
    if not path.is_file():
        return values
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, _, value = line.partition("=")
        values[key.strip()] = value.strip()
    return values


def storage_paths(settings: dict[str, Any] | None = None) -> dict[str, Path]:
    settings = settings if settings is not None else load_settings()
    storage = settings["storage"]
    return {
        name: Path(storage[f"{name}_dir" if f"{name}_dir" in storage else name])
        for name in ("root", "db_dir", "log_dir", "tmp_dir", "downloads_dir", "cache_dir")
    }


def assert_f_only(path: Path | str) -> Path:
    p = Path(path)
    try:
        resolved = p.resolve()
    except OSError:
        resolved = p
    if resolved.drive and resolved.drive.upper() != "F:":
        raise ConfigError(f"Path must be on F: drive: {p}")
    return p
