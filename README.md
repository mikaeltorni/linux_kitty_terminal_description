# Linux Kitty Terminal Description — Kitty tab title generator

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

The Claude Code hook needs Claude Code. Mt_stack reuses the installed CLI or installs it through [Linux CLI Setup](https://github.com/mikaeltorni/linux_codex_claude_code_setup). Mt_stack supplies Kitty for the remote-control component when needed. Codex prompt titles use the optional Agent Command Center tracker. [Linux Installations Setup](https://github.com/mikaeltorni/linux_installations_setup)

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_kitty_terminal_description)](https://github.com/mikaeltorni/linux_kitty_terminal_description/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_kitty_terminal_description)](https://github.com/mikaeltorni/linux_kitty_terminal_description/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_kitty_terminal_description)](https://github.com/mikaeltorni/linux_kitty_terminal_description/issues)

Linux Kitty Terminal Description is a Kitty tab title generator that summarizes Codex and Claude Code prompts and includes project and Git context.

Use it when multiple Kitty tabs run coding agents and you want the title to reflect the current prompt, project, and Git branch. Without OpenRouter access, it can use the original prompt.

[Installation guide](#install) · [MT Stack project guide](https://github.com/mikaeltorni/mt_stack#related-linux-setup-projects) · [FAQ](#frequently-asked-questions) · [MIT License](LICENSE.md)

## Inspect the installer components

On Ubuntu, list the installer components and their defaults before choosing what to install.

```bash
git clone https://github.com/mikaeltorni/linux_kitty_terminal_description.git
cd linux_kitty_terminal_description
bash install.sh --list-components
```

The catalog gives the component ID, label, and default state for each selection.

![Terminal output from the installer query, showing component IDs, labels and default states.](docs/component-catalog.png)

Standalone Kitty terminal title generation for Codex and Claude prompts. It
summarizes a prompt with OpenRouter, includes project/Git context in the title,
and falls back to the raw prompt when the API key or network is unavailable.

This repository is the **single source of truth** for OpenRouter prompt
summarization across the desktop setup. The summarizer used to be duplicated
inside `linux_agent_command_center`;
it now lives here only, exposed through the `kitty-terminal-description` CLI and
installed into the Claude Code and Codex agent hooks. When Agent Command Center
is installed on the same machine, its installer copies `OPENROUTER_API_KEY` from
`linux_agent_command_center/.env` into this tool's local env file, and its tracker
shells out to `kitty-terminal-description` for every prompt-title and
finish-announcement summary (degrading to the raw-prompt title when the command
is absent — it keeps no summarizer of its own).

## Requirements

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64). with Kitty and tmux.
- Python >= 3.12 (`pyproject.toml`), a running Kitty instance for the tab titles, and optionally an OpenRouter API key or a Claude Code install for the title providers

## Repository dependencies

This repository installs and runs **standalone** — it summarizes prompts on its
own and degrades to the raw prompt when the API key or network is unavailable.

- **Installer support:** the maintained MIT library is included in
  `.installer-support/`, with its license and verifiable source manifest.
  Framework discovery works offline without a private checkout or credentials.
- **Consumer (Agent Command Center):** when
  `linux_agent_command_center`
  is installed on the same machine, *its* installer copies `OPENROUTER_API_KEY`
  into this tool's env file, and its tracker calls `kitty-terminal-description`
  for all prompt-title and finish-label summaries (this repo owns the summarizer;
  ACC no longer bundles its own). This repository does not require ACC to
  function — the Claude Code hook works on its own.

See the [public MT Stack project guide](https://github.com/mikaeltorni/mt_stack#related-linux-setup-projects) for standalone installation options.

## Install

```bash
git clone https://github.com/mikaeltorni/linux_kitty_terminal_description.git
cd linux_kitty_terminal_description
bash install.sh
```

The installer is sudo-free. If no key exists in `.env`, it securely prompts for
the OpenRouter API key with hidden input; the key value is never logged. It
installs `kitty-terminal-description` to `~/.local/bin`, copies the key to
`~/.config/linux-kitty-terminal-description/openrouter.env` with mode `0600`,
enables Kitty remote control if `~/.config/kitty/kitty.conf` exists, and wires a
Claude `UserPromptSubmit` hook when `~/.claude` or `claude` exists.

Codex is detected but not force-wrapped by this standalone installer, because
Codex setups commonly already use Agent Command Center's notify wrapper. When
Agent Command Center is installed, Codex prompt titles are connected through
that tracker path.

## Usage

The installed `kitty-terminal-description` command is a Rust binary when cargo
is available. It accepts `describe`, `title`, `completion-message`,
`commit-message`, `generate-json`, `claude-hook`, `clean-label`,
`env-copy-key`, `env-set-key`, `hook-config`, and `hook-remove`. Without an
OpenRouter key, `describe` prints the raw prompt title and does not call the
network. The installer uses `env-copy-key`, `env-set-key`, and `hook-config`
to write the key file and the Claude hook.

For title summaries, OpenRouter tries `qwen/qwen4-35b-a3b` first and
can route the same request to `qwen/qwen3.7-flash` if the primary model is
rate limited or unavailable. Set `KTD_OPENROUTER_SUMMARY_MODEL` to a different model
ID to use that model alone. If title generation fails, the standalone command
returns a raw-prompt title and ACC uses its neutral `Task` placeholder. Use
`describe --json` to read the generation status alongside the title and label.
The same request produces a separate `category` field. Values are `bugfix`,
`feature`, `docs`, `config` (including model choices), `query`, `refactor`,
`test`, `prompt` and `other`. An unavailable or unrecognized category is empty.
The `prompt` category covers pure prompt engineering tasks such as writing,
refining or evaluating AI instructions. For example,
`kitty-terminal-description describe --json --prompt "Rewrite the system prompt to cite sources"`
should return `"category": "prompt"`. Building a prompt editor is a `feature`.
Run `cargo build && python3 tests/evaluate_titles.py` for a paid OpenRouter
check of both title models with synthetic tasks and wrong-category controls.

```bash
kitty-terminal-description describe --prompt "fix the flaky test" --project-path "$PWD"
kitty-terminal-description title --prompt "fix the flaky test" --project-path "$PWD"
git diff HEAD | kitty-terminal-description commit-message --project-path "$PWD"
printf '%s' '{"system_prompt":"Return Markdown.","user_prompt":"Project context","model":"google/gemini-2.5-flash-lite","max_tokens":65536,"temperature":0}' | kitty-terminal-description generate-json
kitty-terminal-description claude-hook < claude-hook-payload.json
```

`commit-message` uses the same private OpenRouter key lookup as title summaries
and defaults to `google/gemini-2.5-flash-lite`. It reads a unified diff from stdin,
sends it to OpenRouter, and prints exactly one validated Conventional Commits
subject. Missing credentials, provider errors, empty diffs, and invalid model
output return a non-zero status and print no commit subject.

`generate-json` is the machine-readable generic generation boundary used by
Linux Keyboard Workflows project prompts. It accepts one JSON request on stdin and
prints `{status,text,detail}` JSON on stdout. It does not truncate the supplied
prompts; its default output ceiling is 65,536 tokens, temperature is zero, and
`KTD_OPENROUTER_GENERATE_TIMEOUT` controls its long-request timeout (600 seconds by
default). Provider failures are returned as structured statuses.

Environment is read in this order:

1. `KTD_OPENROUTER_ENV_FILE`
2. `~/.config/linux-kitty-terminal-description/openrouter.env` (mode 0600, holds `OPENROUTER_API_KEY`)
3. this repository's `.env`
4. `.env` next to the installed command

### `kitty-terminal-description` subcommand reference

The installed command is `~/.local/bin/kitty-terminal-description` — a Rust
binary when cargo is available at install time, otherwise the Python launcher
`scripts/kitty_terminal_description.py` (same subcommands). Unknown commands
print usage and exit non-zero.

| Subcommand | Arguments / input | Output |
| --- | --- | --- |
| `describe` | `--prompt TEXT` (required), `--project-path PATH`, `--json` | The generated title; with `--json`, a `{status,label,title,category,detail}` object including the generation status. Falls back to the raw prompt title without a key. |
| `title` | `--prompt TEXT` (required), `--project-path PATH`, `--print-title` | The title (only with `--print-title`). |
| `completion-message` | `--project-name`, `--project-path` | Completion notice for the tab title. |
| `commit-message` | `--project-path`; unified diff on **stdin** | Exactly one validated Conventional Commits subject; exits 2 with no output on missing credentials, empty diff, or invalid model output. |
| `generate-json` | one JSON request on **stdin** (`system_prompt`, `user_prompt`, `model`, `max_tokens`, `temperature`) | `{status,text,detail}` JSON; 65,536-token output ceiling, temperature 0. |
| `claude-hook` | Claude `UserPromptSubmit` payload on **stdin** | Tab-title update for the Claude hook. |
| `clean-label` | `TEXT` | Sanitized label, clamped to 8–64 chars. |
| `env-copy-key` | `SOURCE TARGET` | Copies `OPENROUTER_API_KEY` between env files. |
| `env-set-key` | `TARGET`; key on **stdin** | Writes the key to the target env file (mode 0600); exit 2 on failure. |
| `hook-config` | `SETTINGS COMMAND` | Registers a `hooks.UserPromptSubmit` entry (`{"type":"command","command":…}`) in a Claude `settings.json`. |
| `hook-remove` | `SETTINGS` | Removes that hook entry. |

The `claude_hook` component wires `UserPromptSubmit` in `~/.claude/settings.json`
to `kitty-terminal-description claude-hook`; the `env_file` component prompts
for the OpenRouter key and stores it in
`~/.config/linux-kitty-terminal-description/openrouter.env`.

### Environment variables

Variables owned by this repo use the `KTD_` prefix. `OPENROUTER_API_KEY` and
`KITTY_WINDOW_ID` are third-party product variables (OpenRouter / Kitty) and
keep their upstream names.

| Variable | Meaning | Default | Where read/written |
| --- | --- | --- | --- |
| `KTD_OPENROUTER_ENV_FILE` | First lookup location for the API key | _(unset)_ | `scripts/kitty_config.py`, `src/summary.rs` |
| `OPENROUTER_API_KEY` | OpenRouter API key (third-party var, not renamed) | — | env-file lookup order above; written by `scripts/install_standalone.sh` (`install_env_file`) into `~/.config/linux-kitty-terminal-description/openrouter.env` (mode 0600) |
| `KTD_OPENROUTER_SUMMARY_MODEL` | Title/summary model | `qwen/qwen4-35b-a3b` (fallback `qwen/qwen3.7-flash` for titles) | `scripts/kitty_config.py`, `scripts/kitty_terminal_description.py`, `src/summary.rs` |
| `KTD_OPENROUTER_COMMIT_MODEL` | Commit-subject model | same as summary model | `scripts/kitty_terminal_description.py`, `src/summary.rs` |
| `KTD_OPENROUTER_SUMMARY_TIMEOUT` | Per-request timeout (non-positive/invalid → default) | `8` s | `scripts/kitty_config.py` |
| `KTD_OPENROUTER_GENERATE_TIMEOUT` | Timeout for `generate-json` long requests | `600` s | `scripts/kitty_config.py` |
| `KTD_OPENROUTER_SUMMARY_CACHE_TTL` | Summary cache lifetime; `<= 0` disables | `21600` s (6 h) | `scripts/kitty_config.py`, `scripts/kitty_cache.py` |
| `KTD_OPENROUTER_SUMMARY_CACHE_DIR` | Summary cache directory | `$STATE_DIR/summary-cache` | `scripts/kitty_cache.py` |
| `KTD_LOG_DIR` | Log directory override | repo default | `scripts/logging_utils.py` |
| `KTD_STATE_DIR` | State directory override | repo default | `scripts/kitty_config.py` |
| `KTD_SOURCE_ENV` | Source `.env` for the standalone installer's key copy (Agent Command Center can hand over its own `.env`) | `$SCRIPT_DIR/.env` | `scripts/install_standalone.sh` (`install_env_file`) |
| `KTD_RUST_BUILT` | Installer-internal flag: the Rust CLI was already built this run | _(unset)_ | `scripts/install_standalone.sh` (`kitty_setup_bin`) |
| `ACC_PROJECT_PATH` | Project path supplied by Agent Command Center (`CODEX_AGENT_PROJECT_PATH`, cross-repo rename) | _(unset)_ | `scripts/kitty_terminal_description.py`, `src/main.rs`, `tests/cli.rs` |
| `ACC_TERMINAL_DEVICE` | Terminal device supplied by Agent Command Center (`CODEX_AGENT_TERMINAL_DEVICE`, cross-repo rename) | _(unset)_ | `scripts/kitty_terminal_description.py` |
| `KITTY_WINDOW_ID` | Kitty window the title applies to (third-party var, not renamed) | — | `scripts/kitty_titles.py` |

The installer also appends `allow_remote_control yes` to
`~/.config/kitty/kitty.conf` (idempotent) via the `kitty_remote_control`
component.

## Development

This project uses uv protections for Python dependency resolution:
`exclude-newer = "24 hours"` plus hash verification for `uv pip`.

```bash
uv sync --extra test
uv run pytest
bash -n install.sh scripts/install_standalone.sh
```

Do not use plain `pip install <package>` for dependency resolution.

### Python launcher layout

`scripts/kitty_terminal_description.py` is the thin CLI entry (the installed
`kitty-terminal-description` launcher) and re-exports every public name. The
focused sibling modules under `scripts/` own the independently changeable
pieces: `kitty_config.py` (constants, state dir, env resolvers),
`kitty_labels.py` (model-output cleaning/parsing), `kitty_titles.py` (title
composition and the terminal-title writer), `kitty_cache.py` (summary-label
cache) and `kitty_openrouter.py` (OpenRouter request/response plumbing). The
orchestration graph stays in the entry module so callers can keep patching its
attributes; the installer ships the sibling modules next to the launcher.

## Component selection

This repository's `install.sh` participates in the shared installer
component menu (see the `installation_scripts`
master installer). Run standalone, it offers an interactive submenu on a
terminal; the master installer drives it non-interactively.

```bash
bash install.sh                 # interactive component selection (TTY), else defaults
bash install.sh --default       # install all default-on components, no prompts
bash install.sh --all           # install every component, no prompts
bash install.sh --select a,b    # install exactly these component ids
bash install.sh --list-components  # print: id<TAB>label<TAB>default
```

The `kitty-terminal-description` CLI is the program's **core** and is always
installed before any component runs — you cannot deselect it, so the core keeps
working no matter what you choose. Everything else is an optional customization
you can freely toggle.

In the interactive menu, **space** toggles a component, `a`/`n` select all
or none, and **Enter** installs the selection. Optional components:

| Component id | Description | Default |
|---|---|---|
| `env_file` | Configure OpenRouter API key | on |
| `kitty_remote_control` | Enable Kitty remote control | on |
| `claude_hook` | Claude Code UserPromptSubmit hook | on |
| `codex_hook` | Codex prompt-title hook (via Agent Command Center tracker) | on |

Runtime behaviour is further tunable through environment variables read by the
CLI: `KTD_OPENROUTER_SUMMARY_MODEL`, `KTD_OPENROUTER_SUMMARY_TIMEOUT`,
`KTD_OPENROUTER_SUMMARY_CACHE_TTL`, `KTD_OPENROUTER_SUMMARY_CACHE_DIR`, and
`KTD_OPENROUTER_ENV_FILE`. `KTD_OPENROUTER_GENERATE_TIMEOUT` controls generic long-form
requests. `KTD_OPENROUTER_COMMIT_MODEL` optionally selects the model used for
commit subjects.


## Detect, reconfigure, and uninstall

This installer tracks what it has installed and can re-apply or remove it, so you
can refresh configuration after a repo update or cleanly back a feature out.

```bash
bash install.sh --detect            # show each component as installed|absent
bash install.sh --reconfigure a,b   # re-apply (idempotent) these component ids
bash install.sh --uninstall a,b     # uninstall these component ids
```

In the interactive menu (run `bash install.sh` on a terminal, or via the master
installer), already-installed components show a green `✓`. Select one with
**space** to **reconfigure** it (`~`), press **`u`** to mark it for **uninstall**
(`✗`), or press **`r`** to reconfigure every installed component at once. Detection
uses a live check where deterministic and otherwise an install receipt under
`${XDG_STATE_HOME:-~/.local/state}/isc/receipts/`; a component without a reversal
step simply clears that receipt on uninstall.

## Frequently asked questions

### What does the Kitty tab title contain?

It can show a short prompt summary with project and Git context. This makes tabs distinguishable when more than one coding agent is active.

### What happens when OpenRouter is unavailable?

The title generator can fall back to the original prompt. That includes cases where the machine has no usable OpenRouter key.

### Can I use the Claude Code hook on its own?

The Claude Code UserPromptSubmit hook and CLI work standalone. The Codex prompt-title hook uses the Agent Command Center tracker when that optional integration is installed.

### Where is the OpenRouter API key stored?

The interactive setup uses hidden input and writes a user-only environment file under `~/.config/linux-kitty-terminal-description/`. The CLI also supports an environment-provided key.

### Can I generate a conventional commit subject?

The `kitty-terminal-description` CLI includes a separate commit-subject command. The usage section documents its arguments and validation behavior.

## Disclaimer

This software is provided under the MIT License on an **“as is”** basis, without warranties of any kind. To the maximum extent permitted by applicable law, the authors and copyright holders shall not be liable for any claims, damages, losses, or other liability arising from the use of this software.

You are solely responsible for determining whether this software is suitable, safe, lawful, and appropriate for your intended use. Unless explicitly stated otherwise, this project is general-purpose software and is not designed, tested, certified, or approved for safety-critical, medical, automotive, aviation, industrial-control, life-support, cybersecurity-critical, financial-critical, or other high-risk use cases.

The authors and copyright holders make no guarantees regarding security, reliability, availability, correctness, compliance, non-infringement, or fitness for any particular purpose.

This notice is intended to clarify the nature of the project and does not impose additional restrictions beyond the MIT License.

## Installer lifecycle

Run these commands from this checkout. The component IDs printed by discovery
are the same IDs used by the terminal menu and programmatic actions.

| Command | Behavior |
| --- | --- |
| `bash install.sh` | Open component selection on a terminal; use the default/config selection otherwise. |
| `bash install.sh --help` | Show accepted options (`-h` is equivalent). |
| `bash install.sh --list-components` | Print component IDs, labels and defaults. |
| `bash install.sh --default` | Apply default-on components. |
| `bash install.sh --all` | Apply every component. |
| `bash install.sh --select ID,...` | Apply exactly the named components. |
| `bash install.sh --reconfigure ID,...` | Reapply those components through the same install operations. |
| `bash install.sh --uninstall ID,...` | Run the selected removal operations. |
| `bash install.sh --detect` | Print `ID<TAB>installed` or `ID<TAB>absent`. |
| `bash install.sh --export-selection` | Print selection JSON without applying it. |

The shared interface also accepts `--config NAME` (an installation JSON name
or path) and `--auth` (explicit permission for authenticated component actions).
`--config=NAME`, `--select=ID,...`, `--reconfigure=ID,...`,
`--uninstall=ID,...` and `--configure-component=ID` are equivalent forms.
Advanced discovery is available through `--list-configurable-components`,
`--list-select-configure-components` and `--list-component-config-values`;
`--configure-component ID` opens an available nested screen. Atomic owners
return empty advanced listings and reject unavailable nested configuration.

Explicit `--select ""` installs the core CLI and skips every optional component.
`--uninstall ""` is a no-op. The installer validates IDs, operands, and modes
before deploying the core or applying component changes. Help, discovery,
detection, and export leave the target home unchanged.
Cancelling the component menu performs no install/removal. Configuration screens
may save their own settings when explicitly accepted.

The shared terminal screen uses arrows to move, Space to toggle, Enter to
apply and `q`/Escape to cancel; installed components support `u` for removal.
A right-arrow detail action appears where the owner provides configuration.
Removal-only selections skip core installation.

The licensed `.installer-support/` package is generated by
`linux_installation_scripts_functions`; `manifest.json` records provenance and
SHA-256 hashes, and `LICENSE.md` retains the MIT grant. It is a shared library
subset, not an application checkout. The default bootstrap requires no private
download or sibling repository. Explicit `ISC_COMPONENT_LIB_DIR` /
`ISC_FUNCTIONS_DIR` overrides remain available for development and the old setup
chain. Regenerate support from its owner rather than editing copies. Bash and
Python 3 are needed for this library; project build/runtime requirements above
still apply.

Components without a reversible uninstall callback clear their installation
receipt only; they do not undo installed packages, downloaded models or settings.
Live detection can therefore continue to report an installed resource afterward.
This applies to: `codex_hook`.

For example, inspect IDs first, then use the same ID with either interface:

```bash
bash install.sh --list-components
bash install.sh --select env_file
bash install.sh --detect
bash install.sh --uninstall env_file
```
