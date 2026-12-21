#!/usr/bin/env python3
"""On-disk summary-label cache for the Kitty title CLI.

Owns the prompt-summary cache shared by the title and completion-message
callers: cache path derivation, freshness reads and atomic writes. The
per-project feature-label cache stays with the entry module because tests
patch that module's ``STATE_DIR`` attribute.
"""

from __future__ import annotations

import hashlib
import os
import time
from pathlib import Path

from kitty_config import STATE_DIR, logger, summary_cache_ttl


def summary_cache_dir() -> Path:
    """Resolve the directory holding cached OpenRouter labels.

    Returns:
        Path: ``KTD_OPENROUTER_SUMMARY_CACHE_DIR`` when set, else the
        ``summary-cache`` subdirectory of :data:`STATE_DIR`.
    """
    override = (os.environ.get("KTD_OPENROUTER_SUMMARY_CACHE_DIR") or "").strip()
    if override:
        return Path(override).expanduser()
    return STATE_DIR / "summary-cache"


def _summary_cache_path(model: str, prompt: str) -> Path:
    """Compute the cache file path for a model/prompt pair.

    Args:
        model (str): Resolved OpenRouter model id.
        prompt (str): Whitespace-normalized prompt text.

    Returns:
        Path: A ``<sha256>.txt`` path inside :func:`summary_cache_dir`.
    """
    digest = hashlib.sha256(f"{model}\n{prompt}".encode("utf-8")).hexdigest()
    return summary_cache_dir() / f"{digest}.txt"


def read_cached_label(model: str, prompt: str) -> str | None:
    """Return a still-fresh cached label for a model/prompt pair.

    Args:
        model (str): Resolved OpenRouter model id.
        prompt (str): Whitespace-normalized prompt text.

    Returns:
        str | None: The cached label when present and within the TTL window,
        otherwise ``None`` (also on disabled caching or read errors).
    """
    ttl = summary_cache_ttl()
    if ttl <= 0:
        return None
    try:
        path = _summary_cache_path(model, prompt)
        if not path.is_file() or (time.time() - path.stat().st_mtime) > ttl:
            logger.debug("read_cached_label miss model=%s", model)
            return None
        label = path.read_text(encoding="utf-8").strip() or None
        logger.debug("read_cached_label hit=%s model=%s", bool(label), model)
        return label
    except OSError as exc:
        logger.warning("read_cached_label failed model=%s error=%s", model, exc)
        return None


def write_cached_label(model: str, prompt: str, label: str) -> None:
    """Persist a prompt label so paired title/completion calls reuse it.

    Writes atomically via a temporary file. No-ops when the label is empty or
    caching is disabled, and swallows filesystem errors.

    Args:
        model (str): Resolved OpenRouter model id.
        prompt (str): Whitespace-normalized prompt text.
        label (str): Feature label to cache.

    Returns:
        None
    """
    if not label or summary_cache_ttl() <= 0:
        return
    try:
        path = _summary_cache_path(model, prompt)
        path.parent.mkdir(parents=True, exist_ok=True)
        tmp = path.with_suffix(".tmp")
        tmp.write_text(label, encoding="utf-8")
        tmp.replace(path)
        logger.debug("write_cached_label stored model=%s", model)
    except OSError as exc:
        logger.warning("write_cached_label failed model=%s error=%s", model, exc)
