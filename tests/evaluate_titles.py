"""Run after cargo build. Record synthetic title requests and responses outside Git."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

cases = [
    ("Fix the crash when opening the sidebar", "bugfix", "sidebar"),
    ("Build a calendar view for upcoming events", "feature", "calendar"),
    ("Write README instructions for exporting CSV", "docs", "csv"),
    ("Add Qwen to the list of available models", "config", "qwen"),
    ("How does the scheduler decide what runs first?", "query", "schedul"),
    ("Extract the parser into a module without behavior changes", "refactor", "pars"),
    ("Add regression tests for pagination", "test", "pagin"),
    ("Translate this greeting into Finnish: good morning", "other", "finnish"),
]
root = Path(__file__).resolve().parents[1]
out = Path(tempfile.mkdtemp(prefix="title-eval-"))
print(out, flush=True)
wrapper = out / "curl"
wrapper.write_text("""#!/bin/sh
for arg in "$@"; do
    if [ "$previous" = --data-binary ]; then printf %s "$arg" > "$CASE/request"; fi
    previous=$arg
done
"$REAL_CURL" "$@" > "$CASE/raw"
status=$?
echo "$status" > "$CASE/exit"
cat "$CASE/raw"
exit "$status"
""")
wrapper.chmod(0o700)
failed = []
for model in ("qwen/qwen4-35b-a3b", "qwen/qwen3.7-flash"):
    for prompt, expected, keyword in cases:
        for attempt in range(3):
            folder = out / model.split("/")[1] / expected / str(attempt)
            folder.mkdir(parents=True)
            env = dict(os.environ, OPENROUTER_SUMMARY_MODEL=model, CASE=str(folder),
                       REAL_CURL=shutil.which("curl"), PATH=f"{out}:{os.environ['PATH']}")
            call = subprocess.run([root / "target/debug/kitty-terminal-description", "describe",
                                   "--json", "--prompt", prompt], env=env, timeout=15,
                                  capture_output=True, text=True)
            (folder / "cli").write_text(f"{call.returncode}\n{call.stdout}\n{call.stderr}")
            call.check_returncode()
            result = json.loads(call.stdout)
            print(model, expected, result, flush=True)
            if not result["detail"].startswith("HTTP 429") or attempt == 2:
                break
            time.sleep(10 * (attempt + 1))
        if result["status"] != "ok":
            raise SystemExit(1)
        raw = json.loads((folder / "raw").read_text().rsplit("\n", 1)[0])
        assert raw["model"] == model, raw["model"]
        assert (folder / "exit").read_text().strip() == "0"
        answer = raw["choices"][0]["message"]["content"].strip()
        wrong = "feature" if expected != "feature" else "bugfix"
        verdicts = []
        controls = [(answer, True), (f"{wrong}|{result['label']}", False)]
        if expected == "other":
            controls.append(("query|Translate greeting to Finnish", False))
        for candidate, required in controls:
            kind, _, title = candidate.partition("|")
            accepted = (kind == expected and keyword in title.lower()
                        and 2 <= len(title.split()) <= 5 and title == result["label"]
                        and result["category"] == expected)
            verdicts.append([candidate, accepted, required])
            if accepted != required:
                failed.append((model, prompt, candidate))
        (folder / "judge").write_text(json.dumps(verdicts))
assert not failed, failed
