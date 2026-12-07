#!/usr/bin/env python3
"""Tests for the OpenRouter env-file helper owned by this repository.

The copy-only-OPENROUTER_API_KEY logic used to live in Agent Command Center; it
now lives here as the single source of truth so any consumer can hand over its
own ``.env`` without leaking unrelated secrets into the Kitty config.
"""

from __future__ import annotations

import importlib.util
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
MODULE_PATH = ROOT / "scripts" / "openrouter_env.py"


def load_module():
    """Load the openrouter_env helper module from the scripts directory."""
    spec = importlib.util.spec_from_file_location("openrouter_env", MODULE_PATH)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def test_copy_openrouter_key_preserves_unrelated_env_values(tmp_path):
    """Copy only OPENROUTER_API_KEY and keep unrelated target values."""
    mod = load_module()
    source = tmp_path / ".env"
    target = tmp_path / "openrouter.env"
    source.write_text("OTHER=source\nexport OPENROUTER_API_KEY=secret\n", encoding="utf-8")
    target.write_text("KEEP=1\nOPENROUTER_API_KEY=old\n", encoding="utf-8")

    assert mod.copy_openrouter_key(source, target) is True

    assert target.read_text(encoding="utf-8") == "KEEP=1\nexport OPENROUTER_API_KEY=secret\n"
    assert oct(target.stat().st_mode & 0o777) == "0o600"


def test_copy_openrouter_key_skips_when_absent(tmp_path):
    """No OPENROUTER_API_KEY in source means nothing is copied."""
    mod = load_module()
    source = tmp_path / ".env"
    target = tmp_path / "openrouter.env"
    source.write_text("OTHER=source\n", encoding="utf-8")

    assert mod.copy_openrouter_key(source, target) is False
    assert not target.exists()


def test_write_openrouter_key_stores_secret_without_logging_it(tmp_path, caplog):
    """Direct key entry writes a private env file without emitting the key."""
    mod = load_module()
    target = tmp_path / "openrouter.env"
    secret = "sk-or-v1-super-secret"

    assert mod.write_openrouter_key(target, secret) is True

    assert target.read_text(encoding="utf-8") == f"OPENROUTER_API_KEY={secret}\n"
    assert oct(target.stat().st_mode & 0o777) == "0o600"
    assert secret not in caplog.text


def test_write_openrouter_key_rejects_newlines(tmp_path):
    """A key cannot inject additional env-file entries."""
    mod = load_module()

    assert mod.write_openrouter_key(tmp_path / "openrouter.env", "secret\nOTHER=value") is False


def test_copy_openrouter_key_repairs_a_world_readable_existing_file(tmp_path):
    """A pre-existing 0644 env file is replaced by a mode-0600 file atomically.

    No group/other-readable window may exist and no temp file may be left.
    """
    mod = load_module()
    source = tmp_path / ".env"
    target = tmp_path / "openrouter.env"
    source.write_text("export OPENROUTER_API_KEY=secret\n", encoding="utf-8")
    target.write_text("KEEP=1\nOPENROUTER_API_KEY=old\n", encoding="utf-8")
    target.chmod(0o644)

    assert mod.copy_openrouter_key(source, target) is True

    assert target.read_text(encoding="utf-8") == "KEEP=1\nexport OPENROUTER_API_KEY=secret\n"
    assert oct(target.stat().st_mode & 0o777) == "0o600"
    assert sorted(p.name for p in tmp_path.iterdir()) == [".env", "openrouter.env"]


def test_write_openrouter_key_repairs_a_world_readable_existing_file(tmp_path):
    """Direct key entry on a 0644 file ends at mode 0600 with no temp left."""
    mod = load_module()
    target = tmp_path / "openrouter.env"
    target.write_text("KEEP=1\n", encoding="utf-8")
    target.chmod(0o644)

    assert mod.write_openrouter_key(target, "sk-or-v1-super-secret") is True

    assert target.read_text(encoding="utf-8") == "KEEP=1\nOPENROUTER_API_KEY=sk-or-v1-super-secret\n"
    assert oct(target.stat().st_mode & 0o777) == "0o600"
    assert [p.name for p in tmp_path.iterdir()] == ["openrouter.env"]


def test_shell_placeholder_is_created_atomically_mode_0600():
    """install_standalone.sh must not touch-then-chmod the env placeholder."""
    source = (ROOT / "scripts" / "install_standalone.sh").read_text(encoding="utf-8")

    assert 'install -m 0600 /dev/null "$target_env"' in source
    assert 'run_as_target touch "$target_env"' not in source
    assert 'run_as_target chmod 0600 "$target_env"' not in source


def test_installer_uses_overridable_source_env_and_key_only_copy():
    """The installer honors the consumer source-env override via key-only copy."""
    source = (ROOT / "scripts" / "install_standalone.sh").read_text(encoding="utf-8")

    assert 'KITTY_TERMINAL_DESCRIPTION_SOURCE_ENV:-$SCRIPT_DIR/.env' in source
    assert "openrouter_env.py" in source
    # The old whole-file copy (which would leak unrelated secrets) is gone.
    assert 'install -m 0600 "$source_env" "$target_env"' not in source
    assert 'read -r -s -p "OpenRouter API key' in source
    assert "set-key" in source


def test_openrouter_env_uses_centralized_stderr_logging():
    """The helper CLI should route install diagnostics through logging_utils."""
    source = MODULE_PATH.read_text(encoding="utf-8")

    assert "from logging_utils import get_logger, log_call" in source
    assert 'get_logger("openrouter_env", "events.log", stream=True)' in source
    assert "logging.basicConfig" not in source
