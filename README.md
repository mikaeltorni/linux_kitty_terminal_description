# Linux Kitty Terminal Description — Kitty tab title generator

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

`claude_hook` needs `claude_code` from [Linux CLI Setup](https://github.com/mikaeltorni/linux_codex_claude_code_setup). `kitty_remote_control` needs `terminal` from [Linux Installations Setup](https://github.com/mikaeltorni/linux_installations_setup). MT Stack reuses detected prerequisites and installs and verifies missing ones before applying your selection.

Linux Kitty Terminal Description is a Kitty tab title generator that summarizes Codex and Claude Code prompts and includes project and Git context.

It turns a long prompt into a short label such as `Fix flaky test · My project`. It is for people who run several coding agents in [Kitty](https://sw.kovidgoyal.net/kitty/) tabs and want to see which tab is doing what. Without an OpenRouter key it uses the prompt itself as the label.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_kitty_terminal_description)](https://github.com/mikaeltorni/linux_kitty_terminal_description/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_kitty_terminal_description)](https://github.com/mikaeltorni/linux_kitty_terminal_description/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_kitty_terminal_description)](https://github.com/mikaeltorni/linux_kitty_terminal_description/issues)

[Requirements](#requirements-for-kitty-tab-titles) · [Install](#install) · [Usage](#generate-kitty-tab-titles-from-the-command-line) · [Configuration](#configuration-and-environment-variables) · [FAQ](#frequently-asked-questions) · [MT Stack project guide](https://github.com/mikaeltorni/mt_stack#related-linux-setup-projects)

## Features

- Summarizes a coding prompt into a short tab title through [OpenRouter](https://openrouter.ai/), a service that gives access to many AI models.
- Adds the project name, and the Git worktree folder when it differs, to each title.
- Falls back to the original prompt when there is no key, no network, or a provider error.
- Sorts prompts into categories such as `bugfix`, `feature` and `docs`, available as JSON.
- Writes a [Conventional Commits](https://www.conventionalcommits.org/) subject line from a Git diff.
- Connects to Claude Code through a prompt hook, and to Codex through [Linux Agent Command Center](https://github.com/mikaeltorni/linux_agent_command_center).

It is a title generator, not a terminal emulator, a Kitty theme, or a coding agent.

## Requirements for Kitty tab titles

| Need | Details |
| --- | --- |
| Operating system | Tested on Ubuntu 24.04.5 LTS (x86_64) with Kitty and tmux |
| `curl` | Used for OpenRouter requests, and for the install when Rust is missing |
| Kitty | A running Kitty window, for tab titles |
| OpenRouter API key | Optional; without it titles use the raw prompt |
| Claude Code | Optional; needed only for the Claude Code hook |
| Linux Agent Command Center | Optional; needed only for Codex prompt titles |
| Rust `cargo` and a C compiler | Optional; without them the installer downloads a temporary Rust toolchain and deletes it after the build |
| Python 3 | Optional; needed only for the installer options `--config` and `--export-selection` |

The installer needs no `sudo` and no private repository.

## Install

```bash
git clone https://github.com/mikaeltorni/linux_kitty_terminal_description.git
cd linux_kitty_terminal_description
bash install.sh
```

A menu opens in a terminal. For an install without the menu, run `bash install.sh --default`. The installer asks for your OpenRouter key with hidden input; leave it blank to add one later. It then:

- puts `kitty-terminal-description` in `~/.local/bin`
- saves the key in `~/.config/linux-kitty-terminal-description/openrouter.env`, readable only by you
- adds `allow_remote_control yes` to `~/.config/kitty/kitty.conf`, which lets programs rename tabs
- adds a `UserPromptSubmit` hook to `~/.claude/settings.json` when Claude Code is present

The installer compiles the command on your machine, which takes about a minute. See [how the command is built](docs/configuration.md#how-the-command-is-built).

### Inspect the installer components

List what the installer can set up before choosing:

```bash
bash install.sh --list-components
```

![Terminal output from the installer query, showing component IDs, labels and default states.](docs/component-catalog.png)

| Component | What it sets up | Default |
| --- | --- | --- |
| `env_file` | OpenRouter API key file | on |
| `kitty_remote_control` | Kitty remote control | on |
| `claude_hook` | Claude Code prompt hook | on |
| `codex_hook` | Check for Codex; Agent Command Center supplies the titles | on |

Install only some of them with `bash install.sh --select env_file,claude_hook`. The command itself is always installed.

### Install through Mt_stack

[Mt_stack](https://github.com/mikaeltorni/mt_stack) can install this project along with the tools its components need. Remove `--dry-run` after checking the preview:

```bash
git clone https://github.com/mikaeltorni/mt_stack.git
cd mt_stack
bash install.sh --select linux_kitty_terminal_description --dry-run
```

### Verify, update and uninstall

```bash
bash install.sh --detect
kitty-terminal-description describe --prompt "fix the flaky test" --project-path "$PWD"
```

To update, run `git pull` and then `bash install.sh --reconfigure env_file,kitty_remote_control,claude_hook`. To remove components, run `bash install.sh --uninstall env_file,kitty_remote_control,claude_hook`. The key file is deleted with `env_file`. The command stays in `~/.local/bin` until you delete it. All flags are in the [installer reference](docs/configuration.md#installer-commands).

## Generate Kitty tab titles from the command line

```bash
# Print a title
kitty-terminal-description title --prompt "fix the flaky test" --project-path "$PWD" --print-title

# Print the title, category and status as JSON
kitty-terminal-description describe --json --prompt "fix the flaky test" --project-path "$PWD"

# Suggest a commit subject from the current diff
git diff HEAD | kitty-terminal-description commit-message --project-path "$PWD"
```

With the Claude Code hook installed, the command runs on each prompt you submit. Summaries and commit subjects send your prompt or diff to OpenRouter, so do not use them with text you cannot share.

Every command, argument and exit code is in the [subcommand reference](docs/configuration.md#kitty-terminal-description-subcommand-reference).

## Configuration and environment variables

All variables are optional. Set one before a command, for example
`KTD_OPENROUTER_SUMMARY_MODEL=google/gemini-2.5-flash-lite kitty-terminal-description title ...`,
or see [keep a setting](docs/configuration.md#keep-a-setting) to make it permanent.

| Variable | Default | What it does |
| --- | --- | --- |
| `OPENROUTER_API_KEY` | unset | OpenRouter key; takes priority over key files |
| `KTD_OPENROUTER_ENV_FILE` | unset | First file to search for the key |
| `KTD_OPENROUTER_SUMMARY_MODEL` | `qwen/qwen4-35b-a3b`, then `qwen/qwen3.7-flash` | Model for titles; setting it turns off the fallback model |
| `KTD_OPENROUTER_COMMIT_MODEL` | `google/gemini-2.5-flash-lite` | Model for commit subjects |

Timeout, cache, log and installer variables are in the [full environment variable reference](docs/configuration.md#environment-variables).

## Frequently asked questions

### What does the Kitty tab title contain?

It contains a short prompt summary and the project name. If the Git worktree folder has a different name, that is added too. This makes tabs distinguishable when more than one coding agent is active.

### What happens when OpenRouter is unavailable?

The title falls back to the original prompt. This covers a missing key, a network failure, exhausted credits and rate limits. Use `describe --json` to see the reason in `status` and `detail`.

### Can I use the Claude Code hook on its own?

Yes, it does not need Agent Command Center. The hook renames the Kitty tab itself. Codex prompt titles do need Agent Command Center.

### Where is the OpenRouter API key stored?

It is stored in `~/.config/linux-kitty-terminal-description/openrouter.env` with mode `0600`, so only your user can read it. You can instead set `OPENROUTER_API_KEY` in the environment.

### Can I generate a conventional commit subject?

Yes. Pipe a unified diff to `commit-message`. It prints one checked subject line, or exits with an error and prints no subject.

### Why does my Kitty tab title not change?

Check that `allow_remote_control yes` is in `kitty.conf`, then restart Kitty. If you installed an older version, run the installer again: its compiled command did not rename tabs.

### Why is the `kitty-terminal-description` command not found?

Add `~/.local/bin` to your `PATH`, for example with `export PATH="$HOME/.local/bin:$PATH"` in `~/.bashrc`, then open a new terminal.

### How do I change my OpenRouter key?

Edit `OPENROUTER_API_KEY=` in `~/.config/linux-kitty-terminal-description/openrouter.env`. Running the installer again keeps the key already saved there, unless the checkout has a `.env` file with a key.

### How do I remove everything?

Follow [remove everything](docs/configuration.md#remove-everything). Uninstalling components keeps the command itself.

## Related projects

- [Linux Agent Command Center](https://github.com/mikaeltorni/linux_agent_command_center) tracks agent sessions and applies titles for Codex.
- [Linux Codex and Claude Code setup](https://github.com/mikaeltorni/linux_codex_claude_code_setup) installs the coding agents.
- [Linux Installations Setup](https://github.com/mikaeltorni/linux_installations_setup) installs Kitty and base packages.

## Development and license

See the [development guide](docs/development.md) for code layout and tests. Released under the [MIT License](LICENSE.md) without warranty; read the [disclaimer](DISCLAIMER.md) before relying on it.
