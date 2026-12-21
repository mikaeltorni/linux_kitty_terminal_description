#!/usr/bin/env python3
"""Configuration, constants and environment resolvers for the Kitty title CLI.

This module owns the independently changeable configuration surface of the
``kitty_terminal_description`` entry point: model, endpoint, prompt and
status constants, the state directory, the shared logger, the ``SummaryResult``
record and the pure environment resolvers (model ids, request timeouts, cache
TTL, env-file candidates). The orchestration that consumes them stays in
``kitty_terminal_description.py`` so callers can keep patching the entry
module's attributes.
"""

from __future__ import annotations

import os
from pathlib import Path
from typing import NamedTuple

from logging_utils import get_logger


# Keep generic text and commit generation independent of title routing.
DEFAULT_SUMMARY_MODEL = "google/gemini-2.5-flash-lite"


TITLE_MODEL = "qwen/qwen4-35b-a3b"


TITLE_FALLBACK_MODEL = "qwen/qwen3.7-flash"


DEFAULT_SUMMARY_CACHE_TTL_SECONDS = 6 * 60 * 60


FEATURE_LABEL_TTL_SECONDS = 2 * 60 * 60


OPENROUTER_ENDPOINT = "https://openrouter.ai/api/v1/chat/completions"


HTTP_REFERER = "https://github.com/mikaeltorni/linux_kitty_terminal_description"


X_TITLE = "Linux Kitty Terminal Description"


SYSTEM_PROMPT = Path(__file__).with_name("title_prompt.txt").read_text().strip()


COMMIT_SYSTEM_PROMPT = (
    "You write one Conventional Commits subject for the supplied Git diff. "
    "Output exactly one line using type(scope): imperative summary. Allowed "
    "types: feat, fix, docs, style, refactor, perf, test, build, ci, chore, "
    "revert. Use a short lowercase scope when useful. Do not add markdown, a "
    "body, quotes, reasoning, or a trailing period. Keep it at most 100 characters."
)


STATUS_OK = "ok"


STATUS_RATE_LIMITED = "rate_limited"


STATUS_OUT_OF_CREDITS = "out_of_credits"


STATUS_ERROR = "error"


STATUS_SKIPPED = "skipped"


STATUS_NO_KEY = "no_key"


STATE_DIR = Path(
    os.environ.get(
        "KTD_STATE_DIR",
        Path.home() / ".local" / "state" / "linux-kitty-terminal-description",
    )
)


class SummaryResult(NamedTuple):
    """Outcome of a prompt-summary attempt.

    Attributes:
        status (str): One of the ``STATUS_*`` constants describing the outcome.
        label (str): The resulting feature label (empty unless ``status`` is
            :data:`STATUS_OK`).
        detail (str): Human-readable context, such as an error message or the
            ``"cache"`` source marker.
    """

    status: str
    label: str = ""
    detail: str = ""
    category: str = ""

logger = get_logger("kitty_terminal_description", "events.log")


def summary_model() -> str:
    """Resolve the OpenRouter summary model id.

    Returns:
        str: ``KTD_OPENROUTER_SUMMARY_MODEL`` when set and non-empty, otherwise
        :data:`DEFAULT_SUMMARY_MODEL`.
    """
    model = (os.environ.get("KTD_OPENROUTER_SUMMARY_MODEL") or "").strip() or DEFAULT_SUMMARY_MODEL
    logger.debug("summary_model resolved=%s", model)
    return model


def request_timeout() -> float:
    """Resolve the OpenRouter request timeout in seconds.

    Reads ``KTD_OPENROUTER_SUMMARY_TIMEOUT`` and falls back to ``8.0`` for unset,
    non-numeric, or non-positive values.

    Returns:
        float: A positive timeout in seconds.
    """
    raw = (os.environ.get("KTD_OPENROUTER_SUMMARY_TIMEOUT") or "").strip()
    try:
        value = float(raw)
    except ValueError:
        logger.debug("request_timeout invalid=%r using default=8.0", raw)
        return 8.0
    timeout = value if value > 0 else 8.0
    logger.debug("request_timeout resolved=%s", timeout)
    return timeout


def generate_timeout() -> float:
    """Resolve the timeout for long generic text-generation requests.

    Returns:
        float: ``KTD_OPENROUTER_GENERATE_TIMEOUT`` when positive, otherwise 600.
    """
    raw = (os.environ.get("KTD_OPENROUTER_GENERATE_TIMEOUT") or "").strip()
    try:
        value = float(raw)
    except ValueError:
        logger.debug("generate_timeout invalid=%r using default=600.0", raw)
        return 600.0
    timeout = value if value > 0 else 600.0
    logger.debug("generate_timeout resolved=%s", timeout)
    return timeout


def summary_cache_ttl() -> float:
    """Resolve the prompt-summary cache time-to-live in seconds.

    Reads ``KTD_OPENROUTER_SUMMARY_CACHE_TTL`` and falls back to
    :data:`DEFAULT_SUMMARY_CACHE_TTL_SECONDS` for unset or non-numeric values.
    A value ``<= 0`` disables caching at the call sites.

    Returns:
        float: The cache TTL in seconds.
    """
    raw = (os.environ.get("KTD_OPENROUTER_SUMMARY_CACHE_TTL") or "").strip()
    if not raw:
        return float(DEFAULT_SUMMARY_CACHE_TTL_SECONDS)
    try:
        return float(raw)
    except ValueError:
        logger.debug("summary_cache_ttl invalid=%r using default", raw)
        return float(DEFAULT_SUMMARY_CACHE_TTL_SECONDS)


def env_file_candidates() -> list[Path]:
    """Build the ordered list of env-file paths to probe, most specific first.

    Order: ``KTD_OPENROUTER_ENV_FILE`` override, the XDG config file, the
    repository-root ``.env``, and the ``.env`` beside the installed script.

    Returns:
        list[Path]: Candidate env-file paths in priority order.
    """
    candidates: list[Path] = []
    override = (os.environ.get("KTD_OPENROUTER_ENV_FILE") or "").strip()
    if override:
        candidates.append(Path(override).expanduser())
    config_home = os.environ.get("XDG_CONFIG_HOME") or str(Path.home() / ".config")
    candidates.append(Path(config_home) / "linux-kitty-terminal-description" / "openrouter.env")
    here = Path(__file__).resolve()
    candidates.append(here.parent.parent / ".env")
    candidates.append(here.parent / ".env")
    logger.debug("env_file_candidates count=%d", len(candidates))
    return candidates
