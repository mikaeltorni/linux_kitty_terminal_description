"""Run after cargo build. Record synthetic and logged title requests/responses outside Git."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

cases = [
    ("Rewrite the system prompt to make the assistant cite sources", "prompt", "prompt",
     (("docs|Rewrite system prompt", False),)),
    ("Build a prompt editor with syntax highlighting", "feature", "prompt",
     (("prompt|Build prompt editor", False),)),
    ("Fix the crash when opening the sidebar", "bugfix", "sidebar", ()),
    ("Build a calendar view for upcoming events", "feature", "calendar", ()),
    ("Write README instructions for exporting CSV", "docs", "csv", ()),
    ("Add Qwen to the list of available models", "config", "qwen", ()),
    ("How does the scheduler decide what runs first?", "query", "schedul", ()),
    ("Extract the parser into a module without behavior changes", "refactor", "pars", ()),
    ("Add regression tests for pagination", "test", "pagin", ()),
    ("Translate this greeting into Finnish: good morning", "other", "finnish",
     (("query|Translate greeting to Finnish", False),)),
    ("/goal investigate why the review queue is stuck at 20. Is there some ghost session that has not been reviewed? cuz I have pressed right click many times to review them all and its still stuck. It should review the earliest ones first so we can push them gradually from there onwards. Analyze properly and implement a proper fix for it.",
     "bugfix", "review", (("query|Review queue stuck investigation", False),)),
    ("/goal thats not a question. See what went wrong, change the prompt properly or the systems to fix it",
     "bugfix", "prompt", (("query|Investigate prompt issue", False),)),
    ("/goal for some reason this seems incorrect in terms of commits in the past 24 hours. especially with the low token count and total run time. Investigate and fix it in the new deps repo.",
     "bugfix", "commit", (("query|Investigate incorrect commit stats", False),)),
    ("/goal for some reason its still not showing id IDs instead of the number and letter strings like the session topleft cli ids 3 numbered atm and of when 1000 sessions have been launched it will be four numbered",
     "bugfix", "id", (("query|Session ID display format", False),)),
    ("/goal lets start by VM testing the whole stack properly. Everything should be setup. Make sure so that the installation succeeds on this machine, fix any errors and keep testing until its complete with all of the components.",
     "test", "vm", (("query|VM test full stack installation", False),)),
    ("/goal the review system says that theres over 2000 commits and huge delta. What happened? can you investigate?",
     "bugfix", "delta", (("query|Investigate large commit delta", False),)),
    ("/goal investigate why the session 536 that we just finished still opened two different review sessions?",
     "bugfix", "review", (("query|Session 536 duplicate review sessions", False),)),
    ("/goal lets investigate why this is merged to master but I dont see the commits in the top right didnt try review try to resolve it",
     "bugfix", "commit", (("query|Investigate missing merged commits", False),)),
    ("Can you add a dark mode toggle to the settings page?",
     "feature", "dark", (("query|Dark mode toggle", False),)),
    ("Where is the OpenRouter API key loaded from?",
     "query", "key", (("config|OpenRouter API key", False),)),
    ("/goal lets use the conversion skill to continue working on the python to rust total conversion. According to our earlier agents, there was about 150k lines left to be converted from the python to rust. There should be fast progress alongside the stack and if you notice you get stuck or are slow with the subagents feel free to update the prompt itself too in the programming prompts repo.",
     "refactor", "rust", (("feature|Python to Rust conversion", False), ("prompt|Python to Rust conversion", False))),
    ("Port the remaining Bash installer helpers to Rust without changing CLI behavior",
     "refactor", "rust", (("feature|Port Bash helpers to Rust", False), ("other|Port Bash helpers to Rust", False))),
]
root = Path(__file__).resolve().parents[1]
out = Path(tempfile.mkdtemp(prefix="title-eval-"))
print(out, flush=True)
wrapper = out / "curl"
wrapper.write_text("""#!/bin/sh
cat > "$CASE/request"
"$REAL_CURL" "$@" < "$CASE/request" > "$CASE/raw"
status=$?
echo "$status" > "$CASE/exit"
cat "$CASE/raw"
exit "$status"
""")
wrapper.chmod(0o700)
failed = []
for model in ("qwen/qwen4-35b-a3b", "qwen/qwen3.7-flash"):
    for index, (prompt, expected, keyword, extra_controls) in enumerate(cases):
        for attempt in range(3):
            folder = out / model.split("/")[1] / f"{index:02d}-{expected}" / str(attempt)
            folder.mkdir(parents=True)
            env = dict(os.environ, KTD_OPENROUTER_SUMMARY_MODEL=model, CASE=str(folder),
                       REAL_CURL=shutil.which("curl"), PATH=f"{out}:{os.environ['PATH']}")
            call = subprocess.run([root / "target/debug/kitty-terminal-description", "describe",
                                   "--json", "--prompt", prompt], env=env, timeout=15,
                                  capture_output=True, text=True)
            (folder / "cli").write_text(f"{call.returncode}\n{call.stdout}\n{call.stderr}")
            call.check_returncode()
            result = json.loads(call.stdout)
            print(model, f"{index:02d}-{expected}", result, flush=True)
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
        controls = [(answer, True), (f"{wrong}|{result['label']}", False), *extra_controls]
        for candidate, required in controls:
            kind, _, title = candidate.partition("|")
            accepted = (kind == expected and keyword in title.lower()
                        and 2 <= len(title.split()) <= 5)
            if candidate == answer:
                accepted = accepted and title == result["label"] and result["category"] == expected
            verdicts.append([candidate, accepted, required])
            if accepted != required:
                failed.append((model, f"{index:02d}-{expected}", prompt, candidate))
        (folder / "judge").write_text(json.dumps(verdicts))
assert not failed, failed
