#!/usr/bin/env python3
"""Structural and blank-install tests for installer assets."""

import json
import os
import shutil
import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent


def run_installer(home, *arguments, **variables):
    """Run the installer against an isolated home.

    Parameters: home - target home; arguments - installer arguments; variables - extra environment.
    Returns: the completed process.
    """
    print(f"home={home} arguments={arguments} variables={sorted(variables)}")
    env = {
        **os.environ,
        "TARGET_HOME": str(home),
        "XDG_STATE_HOME": str(home.parent / "state"),
        "ISC_HOTKEY_INTERACTIVE": "0",
        **variables,
    }
    result = subprocess.run(
        ["bash", str(ROOT / "install.sh"), *arguments],
        capture_output=True,
        text=True,
        env=env,
        stdin=subprocess.DEVNULL,
        timeout=600,
    )
    print(f"returncode={result.returncode}")
    return result


def test_components_install_and_uninstall_without_losing_user_settings(tmp_path):
    """Install every file-based component, then restore the user's own files.

    Parameters: tmp_path - isolated directory.
    Returns: None.
    """
    print(f"tmp_path={tmp_path}")
    home = tmp_path / "home"
    kitty = home / ".config/kitty/kitty.conf"
    claude = home / ".claude/settings.json"
    key_file = home / ".config/linux-kitty-terminal-description/openrouter.env"
    bin_dir = home / ".local/bin"
    for folder in (kitty.parent, claude.parent, bin_dir):
        folder.mkdir(parents=True)
    kitty.write_text("font_size 12\n")
    original = {"model": "x", "hooks": {"UserPromptSubmit": [
        {"matcher": "", "hooks": [{"type": "command", "command": "echo keep"}]}]}}
    claude.write_text(json.dumps(original))
    for name in ("kitty_config.py", "title_prompt.txt", "logging_utils.py"):
        (bin_dir / name).write_text("old launcher")
    source = tmp_path / "source.env"
    source.write_text("OTHER=private\nexport OPENROUTER_API_KEY=sk-installer-secret\n")
    components = "env_file,kitty_remote_control,claude_hook"

    for _ in range(2):
        result = run_installer(home, "--reconfigure", components,
                               KTD_SOURCE_ENV=str(source), OPENROUTER_API_KEY="sk-shell-secret")
        assert result.returncode == 0, result.stderr
        assert "-secret" not in result.stdout + result.stderr
        assert "sk-installer-secret" in key_file.read_text()
        assert "OTHER" not in key_file.read_text()
        assert key_file.stat().st_mode & 0o777 == 0o600
        assert kitty.read_text().count("\nallow_remote_control yes\n") == 1
        assert claude.read_text().count("kitty-terminal-description claude-hook") == 1
        # logging_utils.py is a common name, so another project may own it.
        assert {path.name for path in bin_dir.iterdir()} == {"kitty-terminal-description", "logging_utils.py"}

    result = run_installer(home, "--uninstall", components)
    assert result.returncode == 0, result.stderr
    assert not key_file.parent.exists()
    assert kitty.read_text() == "font_size 12\n"
    assert json.loads(claude.read_text()) == original
    print(None)


def test_failed_build_stops_the_install(tmp_path):
    """A machine that cannot build must fail clearly and install nothing.

    Parameters: tmp_path - isolated directory.
    Returns: None.
    """
    print(f"tmp_path={tmp_path}")
    checkout = tmp_path / "checkout"
    shutil.copytree(ROOT, checkout, ignore=shutil.ignore_patterns("target", ".git", ".venv"))
    tools = tmp_path / "tools"
    tools.mkdir()
    for name in ("cargo", "curl"):
        (tools / name).write_text("#!/bin/sh\nexit 7\n")
        (tools / name).chmod(0o755)
    home = tmp_path / "home"
    home.mkdir()
    env = {**os.environ, "PATH": f"{tools}:/usr/bin:/bin", "TARGET_HOME": str(home), "XDG_STATE_HOME": str(tmp_path / "state")}
    result = subprocess.run(["bash", str(checkout / "install.sh"), "--select", ""],
                            env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=60)
    assert result.returncode != 0
    assert "could not build kitty-terminal-description" in result.stdout + result.stderr
    assert not (home / ".local/bin/kitty-terminal-description").exists()
    assert not list((checkout / "target").glob("rust.*"))
    print(None)


def test_codex_hook_component_has_detect_function():
    """codex_hook must declare a detect function so it can report installed.

    The component creates no persistent artifact of its own (the prompt-title
    summary runs at agent launch inside the ACC tracker) and the framework's
    receipt fallback is unreliable across root/non-root runs, so without
    detect_codex_hook the component could never converge on a clean machine."""
    components = (ROOT / "installer" / "components.sh").read_text(encoding="utf-8")
    installer = (ROOT / "scripts" / "install_standalone.sh").read_text(encoding="utf-8")

    codex_line = next(
        line for line in components.splitlines() if line.strip().startswith('"codex_hook|')
    )
    assert "detect_codex_hook" in codex_line
    assert "detect_codex_hook()" in installer
    # Detection mirrors configure_codex_hook: installed when Codex is present.
    detect_body = installer.split("detect_codex_hook()", 1)[1].split("}", 1)[0]
    assert ".codex" in detect_body
    assert "command -v codex" in detect_body


def test_env_and_logs_are_ignored():
    """Secrets and runtime logs must stay out of git."""
    ignore = (ROOT / ".gitignore").read_text(encoding="utf-8")

    assert ".env" in ignore
    assert ".log/" in ignore


def test_core_cli_uses_the_validated_runtime_hook():
    """Keep the CLI core behind the shared runtime's request validation.

    Parameters: none.
    Returns: None.
    """
    print("parameters=none")
    source = (ROOT / "scripts" / "install_standalone.sh").read_text(encoding="utf-8")

    assert "ensure_core_cli()" in source
    assert 'ISC_CORE="ensure_core_cli"' in source
    print(None)


def test_cli_queries_and_rejections_preserve_the_target_home(tmp_path):
    """Run metadata queries and invalid selections before any core deployment.

    Parameters: tmp_path - isolated directory for each target home.
    Returns: None.
    """
    print(f"tmp_path={tmp_path}")
    cases = (
        (("--list-configurable-components",), 0),
        (("--list-select-configure-components",), 0),
        (("--list-component-config-values",), 0),
        (("--select", "fixture_unknown_component"), 2),
        (("--select", "codex_hook,codex_hook"), 2),
        (("--select",), 2),
        (("--reconfigure", "fixture_unknown_component"), 2),
    )
    for index, (arguments, expected) in enumerate(cases):
        home = tmp_path / str(index)
        home.mkdir()
        env = {
            **os.environ,
            "PATH": "/usr/bin:/bin",
            "TARGET_HOME": str(home),
            "XDG_STATE_HOME": str(home / "state"),
        }
        result = subprocess.run(
            ["bash", str(ROOT / "install.sh"), *arguments],
            env=env,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            timeout=30,
        )
        assert result.returncode == expected, (arguments, result.stderr)
        assert not list(home.iterdir()), (arguments, sorted(home.rglob("*")))
    print(None)


def test_blank_selection_still_installs_the_core_cli(tmp_path):
    """End-to-end: `--select ''` installs no component but yields a working core."""
    fake_home = tmp_path / "home"
    fake_home.mkdir()
    result = run_installer(fake_home, "--select", "")

    assert result.returncode == 0, result.stderr
    cli = fake_home / ".local" / "bin" / "kitty-terminal-description"
    assert cli.is_file(), result.stderr
    assert os.access(cli, os.X_OK)
    # Nothing optional may be installed by a blank selection.
    assert not (fake_home / ".config" / "linux-kitty-terminal-description").exists()


def test_cli_is_not_an_optional_toggle():
    """The core CLI must not appear as a deselectable component."""
    manifest = (ROOT / "installer" / "components.sh").read_text(encoding="utf-8")

    # Optional, freely-togglable customizations only — no "cli|...|install_cli".
    assert "install_cli" not in manifest
    for required in ("env_file", "kitty_remote_control", "claude_hook", "codex_hook"):
        assert required in manifest
