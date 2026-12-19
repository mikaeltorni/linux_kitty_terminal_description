#!/usr/bin/env python3
"""OpenRouter HTTP plumbing for the Kitty title CLI.

Owns the pure request/response pieces of one chat-completion call: payload
construction, authenticated request construction, response-content extraction
and HTTP error classification. The entry module keeps the orchestration
(credential lookup, diagnostics, status mapping) so its attributes stay
patchable.
"""

from __future__ import annotations

import json
import sys
from urllib import request

from kitty_config import (
    HTTP_REFERER,
    OPENROUTER_ENDPOINT,
    STATUS_ERROR,
    STATUS_OUT_OF_CREDITS,
    STATUS_RATE_LIMITED,
    X_TITLE,
)


def _classify_http_error(code: int, body: str) -> str:
    """Map an OpenRouter HTTP failure to a coarse status string.

    Args:
        code (int): HTTP status code from the failed response.
        body (str): Response body text used for keyword heuristics.

    Returns:
        str: :data:`STATUS_RATE_LIMITED`, :data:`STATUS_OUT_OF_CREDITS`, or
        :data:`STATUS_ERROR`.
    """
    lowered = (body or "").lower()
    if code == 429 or "rate limit" in lowered or "rate-limit" in lowered:
        return STATUS_RATE_LIMITED
    if code == 402 or "insufficient" in lowered or "out of credit" in lowered or "credits" in lowered or "quota" in lowered:
        return STATUS_OUT_OF_CREDITS
    return STATUS_ERROR


def build_completion_payload(
    messages: list[dict[str, str]],
    *,
    model: str,
    max_tokens: int,
    temperature: float,
    fallback_model: str | None = None,
) -> dict:
    """Build the OpenRouter chat-completions request payload.
    Parameters: messages - ordered chat messages; model - primary model ID; max_tokens - output limit; temperature - sampling temperature; fallback_model - optional backup model ID that replaces the single model field with a models list.
    Returns: the JSON-serializable payload dict.
    """
    print(
        f"messages={[(m.get('role'), len(m.get('content', ''))) for m in messages]} model={model} "
        f"max_tokens={max_tokens} temperature={temperature} fallback_model={fallback_model}",
        file=sys.stderr,
    )
    payload = {
        "model": model,
        "messages": messages,
        "max_tokens": max_tokens,
        "temperature": float(temperature),
        "reasoning": {"enabled": False},
    }
    if fallback_model:
        del payload["model"]
        payload["models"] = [model, fallback_model]
    safe_payload = {key: (f"<{len(value)} messages>" if key == "messages" else value) for key, value in payload.items()}
    print(safe_payload, file=sys.stderr)
    return payload


def build_completion_request(payload: dict, resolved_key: str) -> request.Request:
    """Build the authenticated POST request for a completion payload.
    Parameters: payload - JSON-serializable request body; resolved_key - non-empty OpenRouter API key (never printed).
    Returns: the urllib Request with the provider headers set.
    """
    print(f"payload_keys={sorted(payload)} key_present={bool(resolved_key)}", file=sys.stderr)
    data = json.dumps(payload).encode("utf-8")
    req = request.Request(OPENROUTER_ENDPOINT, data=data, method="POST")
    req.add_header("Authorization", f"Bearer {resolved_key}")
    req.add_header("Content-Type", "application/json")
    req.add_header("HTTP-Referer", HTTP_REFERER)
    req.add_header("X-Title", X_TITLE)
    print(f"request={req.method} {req.full_url}", file=sys.stderr)
    return req


def extract_message_content(body: str) -> str:
    """Extract the first choice's message content from a completion response.
    Parameters: body - raw response body text.
    Returns: the message content; raises ValueError, KeyError, IndexError or TypeError on a malformed body.
    """
    print(f"body_len={len(body)}", file=sys.stderr)
    parsed = json.loads(body)
    content = parsed["choices"][0]["message"]["content"]
    print(f"content_len={len(content) if isinstance(content, str) else content}", file=sys.stderr)
    return content
