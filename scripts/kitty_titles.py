#!/usr/bin/env python3
"""Terminal-title composition and application for the Kitty title CLI.

Owns the title-facing helpers: project-name humanizing, prompt normalization,
Git worktree context, the kitty remote-control / OSC 2 title writer and the
Claude hook payload reader. The entry module composes these with the
summarizer and dispatches the CLI.
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

from kitty_config import logger


def human_project_name(path: str) -> str:
    """Convert a filesystem path into a human-friendly project display name.

    Uses the final path component, replaces ``-``/``_`` runs with spaces, and
    capitalizes the first letter.

    Args:
        path (str): Project path (or bare name) to humanize.

    Returns:
        str: A display name, or ``"Project"`` when the input is empty.
    """
    name = Path(path).name or path
    words = re.sub(r"[-_]+", " ", name).strip()
    return words[:1].upper() + words[1:] if words else "Project"


def clean_title_prompt(prompt: str | None) -> str:
    """Normalize prompt text for user-visible titles and summary fallbacks.

    Collapses whitespace, strips a leading ``RAW:`` marker (legacy session
    fallbacks), and strips one leading harness ``/goal`` token. The agent
    launch prompt itself must keep ``/goal`` — only call this for titles,
    OpenRouter summary input, and similar display/summary surfaces.

    Args:
        prompt (str | None): Raw task text, possibly ``None``.

    Returns:
        str: Cleaned prompt text, or an empty string for non-strings / empty input.
    """
    if not isinstance(prompt, str):
        return ""
    text = " ".join(prompt.split())
    if text.startswith("RAW:"):
        text = text[4:].lstrip()
        logger.debug("clean_title_prompt stripped RAW: marker")
    if text == "/goal" or text.startswith("/goal "):
        text = text[5:].lstrip()
        logger.debug("clean_title_prompt stripped leading /goal")
    return text


def normalize_task_description(task_description: str | None) -> str:
    """Collapse whitespace and strip harness markers from a task description.

    Args:
        task_description (str | None): Raw task text, possibly ``None``.

    Returns:
        str: Whitespace-normalized title-safe text, or empty for non-strings.
    """
    return clean_title_prompt(task_description)


def git_summary_for_project(project_path: str | None = "") -> str | None:
    """Return a compact Git worktree label for use in terminal titles.

    Args:
        project_path (str | None): Path to a working tree. Empty, ``"."`` or
            ``None`` short-circuit to ``None``.

    Returns:
        str | None: The basename of the Git worktree root (the worktree
        name), or ``None`` when the path is not a usable Git repository.
    """
    if not project_path or str(project_path).strip() in {"", "."}:
        return None
    cwd = str(Path(project_path).expanduser().resolve())
    try:
        toplevel_result = subprocess.run(
            ["git", "-C", cwd, "rev-parse", "--show-toplevel"],
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            timeout=2,
            check=False,
        )
    except (OSError, subprocess.SubprocessError, ValueError) as exc:
        logger.debug("git_summary_for_project failed path=%s error=%s", project_path, exc)
        return None
    toplevel = (toplevel_result.stdout or "").strip() if toplevel_result.returncode == 0 else ""
    if not toplevel:
        return None
    return Path(toplevel).name or None


def set_terminal_prompt_title(
    title_text: str,
    max_length: int = 255,
    kitty_window_id: str | None = None,
    terminal_device: str | None = None,
) -> None:
    """Set, and within Kitty lock, the terminal window title.

    Prefers Kitty remote-control commands when a window id and the ``kitty``
    binary are available; otherwise emits an OSC 2 escape sequence to the given
    terminal device or stdout. No-ops on empty/unprintable titles, dumb
    terminals, or when no usable output target exists.

    Args:
        title_text (str): Desired title; whitespace-collapsed and stripped of
            unprintable characters before use.
        max_length (int): Maximum title length before truncation. Defaults to
            ``255``.
        kitty_window_id (str | None): Target Kitty window id; falls back to the
            ``KITTY_WINDOW_ID`` environment variable.
        terminal_device (str | None): Path to a TTY device to receive the OSC
            escape when Kitty remote control is unavailable.

    Returns:
        None
    """
    target_kitty_window = kitty_window_id or os.environ.get("KITTY_WINDOW_ID", "")
    if not title_text or (not target_kitty_window and not terminal_device and not sys.stdout.isatty()) or os.environ.get("TERM") == "dumb":
        return
    title = " ".join(title_text.split())
    title = "".join(char for char in title if char.isprintable())
    if not title:
        return
    if len(title) > max_length:
        title = f"{title[:max_length - 3].rstrip()}..."
    if target_kitty_window and shutil.which("kitty"):
        commands = [
            ["kitty", "@", "set-tab-title", "--match", f"window_id:{target_kitty_window}", title],
            ["kitty", "@", "set-window-title", "--match", f"id:{target_kitty_window}", title],
        ]
        results = [
            subprocess.run(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)
            for command in commands
        ]
        if all(result.returncode == 0 for result in results):
            logger.debug("set_terminal_prompt_title via kitty window=%s", target_kitty_window)
            return
    title_sequence = f"\033]2;{title}\007"
    if terminal_device:
        try:
            with Path(terminal_device).open("w", encoding="utf-8") as terminal:
                terminal.write(title_sequence)
                terminal.flush()
            logger.debug("set_terminal_prompt_title via device=%s", terminal_device)
            return
        except OSError as exc:
            logger.warning("terminal title write failed device=%s error=%s", terminal_device, exc)
    if sys.stdout.isatty():
        sys.stdout.write(title_sequence)
        sys.stdout.flush()


def user_prompt_from_payload(payload: dict) -> str:
    """Extract prompt text from a Claude hook payload.

    Args:
        payload (dict): Decoded hook JSON; the first non-empty string among the
            ``prompt``, ``message``, and ``input`` keys is used.

    Returns:
        str: Whitespace-normalized prompt text, or an empty string when absent.
    """
    for key in ("prompt", "message", "input"):
        value = payload.get(key)
        if isinstance(value, str) and value.strip():
            return " ".join(value.split())
    return ""
