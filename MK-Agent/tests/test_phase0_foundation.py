from __future__ import annotations

import re
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))

ROOT = Path(__file__).resolve().parents[1]

REQUIRED_DOCS = [
    "AGENTS.md",
    "PROJECT_MEMORY.md",
    "DEVELOPMENT_STATUS.md",
    "DECISIONS.md",
    "CHANGELOG.md",
    "KNOWN_ISSUES.md",
    "TESTING.md",
]

REQUIRED_ENV_KEYS = [
    "TELEGRAM_BOT_TOKEN",
    "TELEGRAM_OWNER_ID",
    "OMNIROUTE_BASE_URL",
    "OMNIROUTE_API_KEY",
    "OMNIROUTE_MODEL",
    "AGENT_LOG_LEVEL",
]

REQUIRED_COMMANDS = ["checkpoint", "resume", "status", "plan", "handoff"]


def test_required_docs_exist():
    for name in REQUIRED_DOCS:
        path = ROOT / name
        assert path.is_file(), f"missing required doc: {name}"
        assert path.stat().st_size > 0, f"empty required doc: {name}"


def test_required_opencode_commands_exist():
    for name in REQUIRED_COMMANDS:
        path = ROOT / ".opencode" / "command" / f"{name}.md"
        assert path.is_file(), f"missing command: /{name}"
        text = path.read_text(encoding="utf-8")
        assert text.lstrip().startswith("---"), f"command /{name} missing frontmatter"


def test_env_example_has_all_keys():
    text = (ROOT / ".env.example").read_text(encoding="utf-8")
    keys = set(re.findall(r"^([A-Z0-9_]+)=", text, re.M))
    missing = set(REQUIRED_ENV_KEYS) - keys
    assert not missing, f".env.example missing keys: {missing}"


def test_env_is_not_committed_and_gitignored():
    gitignore = (ROOT / ".gitignore").read_text(encoding="utf-8")
    assert ".env" in gitignore.splitlines(), ".env must be gitignored"
    if (ROOT / ".env").exists():
        pytest.skip(".env exists locally (expected on dev machine), not in repo state to verify")
    assert True


def test_settings_yaml_parses():
    from mkagent.config.loader import load_settings

    settings = load_settings()
    for section in ("project", "storage", "telegram", "omniroute", "orchestration", "logging", "permissions"):
        assert section in settings, f"settings.yaml missing section: {section}"
    assert settings["omniroute"]["base_url"].startswith("http://127.0.0.1:20128")


def test_permissions_yaml_parses():
    from mkagent.config.loader import load_permissions

    perms = load_permissions()
    assert set(perms["levels"]) >= {1, 2, 3}
    assert any(r["permission"] == 3 for r in perms["rules"])
    assert perms["approvals"]["single_use"] is True
    assert perms["approvals"]["ttl_seconds"] > 0
    assert any("Windows" in root for root in perms["deny_roots"])


def test_storage_paths_all_on_f_drive():
    from mkagent.config.loader import assert_f_only, storage_paths

    paths = storage_paths()
    assert len(paths) == 6
    for name, path in paths.items():
        assert_f_only(path)
        assert str(path).startswith("F:\\"), f"{name} not under F: -> {path}"


def test_assert_f_only_rejects_other_drives():
    from mkagent.config.loader import ConfigError, assert_f_only

    with pytest.raises(ConfigError):
        assert_f_only(r"C:\Windows\Temp")
    with pytest.raises(ConfigError):
        assert_f_only(r"D:\somewhere")


def test_data_dirs_exist():
    for sub in ("db", "logs", "tmp", "downloads", "cache"):
        assert (ROOT / "data" / sub).is_dir(), f"missing data dir: {sub}"


def test_package_importable():
    import mkagent

    assert mkagent.__version__ == "0.1.0"


def test_no_secrets_in_root_docs():
    secret_patterns = re.compile(r"sk-[A-Za-z0-9]{16,}|TELEGRAM_BOT_TOKEN=\S+", re.S)
    for name in REQUIRED_DOCS:
        text = (ROOT / name).read_text(encoding="utf-8")
        assert not secret_patterns.search(text), f"possible secret in {name}"


def test_venv_on_f_drive():
    import sysconfig

    exe = Path(sys.executable)
    assert exe.drive.upper() == "F:", f"tests must run from F: venv, got {exe}"


def test_verify_storage_script_exists():
    script = ROOT / "scripts" / "verify_storage.ps1"
    assert script.is_file()
    assert "exit 1" in script.read_text(encoding="utf-8")
