# Kitty tab title generator: commands and configuration

Reference for [Linux Kitty Terminal Description](../README.md).

## Rust command and Python launcher

The installer puts one of two programs at `~/.local/bin/kitty-terminal-description`. It builds the Rust command when `cargo` is on `PATH`; otherwise it copies the Python launcher and its modules.

| Behavior | Rust command | Python launcher |
| --- | --- | --- |
| `describe`, `commit-message`, `generate-json` | Yes | Yes |
| `title` and `claude-hook` rename the Kitty tab | No | Yes |
| `completion-message` | Accepted, prints nothing | Prints the cached message |
| `clean-label`, `env-*`, `hook-*` | Yes | No |
| Summary cache | No | Yes, six hours |
| Request timeout | Fixed at 8 seconds | Configurable |
| `--help` | No; prints an error and exits 2 | Yes |

To use the Python launcher, run the installer with a `PATH` that does not contain `cargo`. You can also run `python3 scripts/kitty_terminal_description.py` from the checkout.

The Python launcher first asks Kitty to rename the tab and window. If that fails, it writes a standard title escape sequence to the terminal.

## `kitty-terminal-description` subcommand reference

An unknown command, or no command, prints an error and exits with a non-zero code.

| Subcommand | Arguments or input | Output |
| --- | --- | --- |
| `describe` | `--prompt TEXT` (required), `--project-path PATH`, `--json` | The title; with `--json`, `status`, `label`, `title`, `category` and `detail` |
| `title` | `--prompt TEXT` (required), `--project-path PATH`, `--print-title` | The title, only with `--print-title` |
| `completion-message` | `--project-name`, `--project-path` | Completion notice for the tab title |
| `commit-message` | `--project-path`; unified diff on stdin | One Conventional Commits subject; exits 2 with no subject on missing credentials, a provider error, an empty diff or invalid model output |
| `generate-json` | One JSON object on stdin | JSON with `status`, `text` and `detail`; failures are reported in `status` |
| `claude-hook` | Claude Code `UserPromptSubmit` JSON on stdin | None |
| `clean-label` | `TEXT` | Cleaned label, at most 8 words and 64 characters |
| `env-copy-key` | `SOURCE TARGET` | Copies `OPENROUTER_API_KEY` between env files |
| `env-set-key` | `TARGET`; key on stdin | Writes the key to the file with mode `0600` |
| `hook-config` | `SETTINGS COMMAND` | Registers a `UserPromptSubmit` hook in a Claude Code `settings.json` |
| `hook-remove` | `SETTINGS` | Removes that hook |

The Python `title` command also accepts `--kitty-window-id` and `--terminal-device` to choose the target, plus `--codex-home`, `--kitty-listen-on` and `--kitty-pid`, which are accepted for older callers and ignored.

### Prompt categories

`describe --json` returns one of `prompt`, `bugfix`, `feature`, `docs`, `config`, `query`, `refactor`, `test` or `other`. The `prompt` category covers writing, refining or evaluating AI instructions. An unknown category is returned as empty. When a request fails, the category is empty too, and the raw prompt becomes the title.

### Generate JSON from a model

`generate-json` is the machine-readable text generation interface used by Linux Keyboard Workflows project prompts:

```bash
printf '%s' '{"system_prompt":"Return Markdown.","user_prompt":"Project context","max_tokens":65536}' | kitty-terminal-description generate-json
```

`max_tokens` defaults to 65,536. The Python launcher also honors `model` and `temperature` in the request. The Rust command ignores both, uses the summary model below, and always uses temperature zero.

### Commit subjects

`commit-message` sends the diff to OpenRouter and validates the reply before printing it. The Rust command sends at most the first 120,000 characters.

## Environment variables

Every variable is optional. "Both" means the Rust command and the Python launcher.

| Variable | Default | Used by | What it does |
| --- | --- | --- | --- |
| `OPENROUTER_API_KEY` | unset | Both | OpenRouter key |
| `KTD_OPENROUTER_ENV_FILE` | unset | Both | First key file to search |
| `KTD_OPENROUTER_SUMMARY_MODEL` | `qwen/qwen4-35b-a3b`, falling back to `qwen/qwen3.7-flash` | Both | Title model. For `generate-json` in Rust the default is `google/gemini-2.5-flash-lite` |
| `KTD_OPENROUTER_COMMIT_MODEL` | `google/gemini-2.5-flash-lite` | Both | Commit subject model. In Rust, an unset value uses `KTD_OPENROUTER_SUMMARY_MODEL` first |
| `KTD_OPENROUTER_SUMMARY_TIMEOUT` | `8` seconds | Python | Request timeout; invalid or non-positive values use the default |
| `KTD_OPENROUTER_GENERATE_TIMEOUT` | `600` seconds | Python | Timeout for `generate-json` |
| `KTD_OPENROUTER_SUMMARY_CACHE_TTL` | `21600` seconds | Python | Cache lifetime; zero or less disables it |
| `KTD_OPENROUTER_SUMMARY_CACHE_DIR` | `summary-cache` in the state directory | Python | Cache location |
| `KTD_STATE_DIR` | `~/.local/state/linux-kitty-terminal-description` | Python | State directory |
| `KTD_LOG_DIR` | `~/.local/.log` for the installed launcher; `.log` in the checkout when run from there | Python | Log directory |
| `KTD_SOURCE_ENV` | `.env` in the checkout | Installer | File the installer copies the key from |
| `XDG_CONFIG_HOME` | `~/.config` | Both | Base directory for the key file lookup |
| `KITTY_WINDOW_ID` | set by Kitty | Python | Window to rename |
| `ACC_PROJECT_PATH` | unset | Both | Project path supplied by Agent Command Center |
| `ACC_TERMINAL_DEVICE` | unset | Python | Terminal device supplied by Agent Command Center |

`KTD_RUST_BUILT` is internal to the installer.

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

Then delete the command and its files. The Python launcher keeps its files next to
the command:

```bash
cd ~/.local/bin
rm -f kitty-terminal-description title_prompt.txt logging_utils.py \
  kitty_config.py kitty_labels.py kitty_titles.py kitty_cache.py kitty_openrouter.py
rm -rf ~/.local/state/linux-kitty-terminal-description
```

Check that no other program of yours uses a file with one of these names before
deleting it. Restart Kitty and Claude Code to finish. Running the installer again,
even for one component, puts the command back.
