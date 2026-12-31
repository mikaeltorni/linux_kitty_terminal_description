# Kitty tab title generator: commands and configuration

Reference for [Linux Kitty Terminal Description](../README.md).

## How the command is built

The installer compiles one Rust program and puts it at `~/.local/bin/kitty-terminal-description`.

- With `cargo` and a C compiler (`cc`) installed, it uses them.
- Otherwise it downloads a pinned Rust toolchain into the checkout's `target/` folder, checks the downloader's SHA-256, builds the command and deletes the toolchain. This needs `curl` and an internet connection, but no `sudo` and no C compiler. It works on x86_64 and ARM64.

If the build fails, the installer stops with an error and keeps any command you already have.

`title` and `claude-hook` first ask Kitty to rename the tab and window. If that fails, they write a standard title escape sequence to the terminal.

## `kitty-terminal-description` subcommand reference

An unknown command, or no command, prints an error and exits with a non-zero code.

| Subcommand | Arguments or input | Output |
| --- | --- | --- |
| `describe` | `--prompt TEXT` (required), `--project-path PATH`, `--json` | The title; with `--json`, `status`, `label`, `title`, `category` and `detail` |
| `title` | `--prompt TEXT` (required), `--project-path PATH`, `--print-title` | Renames the tab; prints the title only with `--print-title` |
| `completion-message` | `--project-name`, `--project-path` | `Project NAME done with LABEL` for a title made in the last two hours, otherwise nothing |
| `commit-message` | `--project-path`; unified diff on stdin | One Conventional Commits subject; exits 2 with no subject on missing credentials, a provider error, an empty diff or invalid model output |
| `generate-json` | One JSON object on stdin | JSON with `status`, `text` and `detail`; failures are reported in `status` |
| `claude-hook` | Claude Code `UserPromptSubmit` JSON on stdin | None |
| `clean-label` | `TEXT` | Cleaned label, at most 8 words and 64 characters |
| `env-copy-key` | `SOURCE TARGET` | Copies `OPENROUTER_API_KEY` between env files |
| `env-set-key` | `TARGET`; key on stdin | Writes the key to the file with mode `0600` |
| `hook-config` | `SETTINGS COMMAND` | Registers a `UserPromptSubmit` hook in a Claude Code `settings.json` |
| `hook-remove` | `SETTINGS` | Removes that hook |

The `title` command also accepts `--kitty-window-id` and `--terminal-device` to choose the target, plus `--codex-home`, `--kitty-listen-on` and `--kitty-pid`, which are accepted for older callers and ignored.

### Prompt categories

`describe --json` returns one of `prompt`, `bugfix`, `feature`, `docs`, `config`, `query`, `refactor`, `test` or `other`. The `refactor` category includes restructuring, porting, migrating, or converting existing code between languages without adding new features; the `prompt` category covers tasks whose sole goal is writing, refining or evaluating AI instructions. An unknown category is returned as empty. When a request fails, the category is empty too, and the raw prompt becomes the title.

### Generate JSON from a model

`generate-json` is the machine-readable text generation interface used by Linux Keyboard Workflows project prompts:

```bash
printf '%s' '{"system_prompt":"Return Markdown.","user_prompt":"Project context","max_tokens":65536}' | kitty-terminal-description generate-json
```

`max_tokens` defaults to 65,536. The request can also set `model` and `temperature`; the defaults are the `generate-json` model below and zero.

When a request fails, `status` is `no_key`, `rate_limited`, `out_of_credits`, `skipped` (empty input) or `error`.

### Commit subjects

`commit-message` sends the diff to OpenRouter and validates the reply before printing it. It sends at most the first 120,000 characters.

## Environment variables

Every variable is optional.

| Variable | Default | What it does |
| --- | --- | --- |
| `OPENROUTER_API_KEY` | unset | OpenRouter key |
| `KTD_OPENROUTER_ENV_FILE` | unset | First key file to search |
| `KTD_OPENROUTER_SUMMARY_MODEL` | `qwen/qwen4-35b-a3b`, falling back to `qwen/qwen3.7-flash` | Title model. For `generate-json` the default is `google/gemini-2.5-flash-lite` |
| `KTD_OPENROUTER_COMMIT_MODEL` | `google/gemini-2.5-flash-lite` | Commit subject model. An unset value uses `KTD_OPENROUTER_SUMMARY_MODEL` first |
| `KTD_OPENROUTER_SUMMARY_TIMEOUT` | `8` seconds | Request timeout; invalid or non-positive values use the default |
| `KTD_OPENROUTER_GENERATE_TIMEOUT` | `600` seconds | Timeout for `generate-json` |
| `KTD_OPENROUTER_SUMMARY_CACHE_TTL` | `21600` seconds | Cache lifetime; zero or less disables it |
| `KTD_OPENROUTER_SUMMARY_CACHE_DIR` | `summary-cache` in the state directory | Cache location |
| `KTD_STATE_DIR` | `~/.local/state/linux-kitty-terminal-description` | State directory |
| `KTD_SOURCE_ENV` | `.env` in the checkout | File the installer copies the key from |
| `XDG_CONFIG_HOME` | `~/.config` | Base directory for the key file lookup |
| `KITTY_WINDOW_ID` | set by Kitty | Window to rename |
| `ACC_PROJECT_PATH` | unset | Project path supplied by Agent Command Center |
| `ACC_TERMINAL_DEVICE` | unset | Terminal device supplied by Agent Command Center |

### Keep a setting

The installer does not save these variables. Add a line such as
`export KTD_OPENROUTER_COMMIT_MODEL=google/gemini-2.5-flash-lite` to `~/.bashrc`,
open a new terminal and start Claude Code from it, so its hook gets the setting too.
Keep the OpenRouter key in `openrouter.env` instead, where only your user can read it.

### OpenRouter key lookup order

`OPENROUTER_API_KEY` in the environment wins. Otherwise the first file holding a key is used:

1. The file named by `KTD_OPENROUTER_ENV_FILE`
2. `~/.config/linux-kitty-terminal-description/openrouter.env`
3. The `.env` file in the checkout, or in the folder above the installed command
4. The `.env` file next to the installed command

## Installer commands

Run these from the checkout. The installer checks component IDs and options before changing anything.

| Command | Behavior |
| --- | --- |
| `bash install.sh` | Open the menu in a terminal; otherwise use the default selection |
| `bash install.sh --help` | Show accepted options (`-h` also works) |
| `bash install.sh --list-components` | Print component IDs, labels and defaults |
| `bash install.sh --default` | Apply the components that are on by default |
| `bash install.sh --all` | Apply every component |
| `bash install.sh --select ID,...` | Apply exactly these components; `--select ""` installs only the command |
| `bash install.sh --reconfigure ID,...` | Apply these components again |
| `bash install.sh --uninstall ID,...` | Remove these components; `--uninstall ""` does nothing |
| `bash install.sh --detect` | Print `ID<TAB>installed` or `ID<TAB>absent` |
| `bash install.sh --export-selection` | Print the selection as JSON without applying it |
| `bash install.sh --config NAME` | Load `installation_configs/NAME` or a JSON path |
| `bash install.sh --auth` | Allow actions that need authentication |
| `bash install.sh --configure-component ID` | Open one component's settings screen |
| `bash install.sh --list-configurable-components` | List components with settings screens |
| `bash install.sh --list-select-configure-components` | List components configured on selection |
| `bash install.sh --list-component-config-values` | List editable settings and current values |

`--config=NAME`, `--select=ID,...`, `--reconfigure=ID,...`, `--uninstall=ID,...` and `--configure-component=ID` are equivalent forms. This project has no component settings screens, so the listing commands print nothing.

In the menu, use the arrow keys to move, Space to select, Enter to apply and `q` or Escape to cancel. `a` selects all and `n` selects none. For installed components, `r` marks a reapply and `u` marks a removal. Cancelling changes nothing.

The installer records completed actions under `${XDG_STATE_HOME:-~/.local/state}/isc/receipts/`. `codex_hook` has nothing to remove: uninstalling it clears only its record, and `--detect` keeps reporting it as installed while Codex is present.

### Installer logs

| Variable | Default | What it does |
| --- | --- | --- |
| `ISC_LOG_DIR` | `.log` in this checkout | Folder for the installer log |
| `ISC_LOG_NAME` | `installer_components.log` | Log file name |
| `ISC_LOG_LEVEL` | `debug` | Least important message to log: `verbose`, `debug`, `info`, `warn` or `error` |

### Remove everything

Remove the components first. This deletes your saved OpenRouter key and takes the
setting out of `kitty.conf` and the hook out of Claude Code:

```bash
bash install.sh --uninstall env_file,kitty_remote_control,claude_hook,codex_hook
```

Then delete the command and its saved labels:

```bash
rm -f ~/.local/bin/kitty-terminal-description
rm -rf ~/.local/state/linux-kitty-terminal-description
```

Versions with a Python launcher also left `~/.local/bin/logging_utils.py`. Delete it
only if no other program of yours uses it. Restart Kitty and Claude Code to finish. Running the installer again,
even for one component, puts the command back.
