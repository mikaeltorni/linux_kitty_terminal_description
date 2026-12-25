# Kitty tab title generator: development guide

Developer notes for [Linux Kitty Terminal Description](../README.md). User settings are in the [command and configuration reference](configuration.md).

## Run the tests

```bash
cargo test
uv sync --extra test
uv run pytest
bash -n install.sh scripts/install_standalone.sh scripts/build_cli.sh
```

[uv](https://docs.astral.sh/uv/) resolves Python dependencies with a 24-hour release delay (`exclude-newer`) and verifies hashes. Do not use plain `pip install` for this project.

`cargo build && python3 tests/evaluate_titles.py` checks both title models with synthetic tasks and wrong-category controls. It sends paid requests to OpenRouter.

## Code layout

| File | Responsibility |
| --- | --- |
| `src/main.rs` | Command parsing |
| `src/summary.rs` | Titles, commit subjects and text generation |
| `src/openrouter.rs` | OpenRouter requests, failures and key lookup |
| `src/title_prompt.txt` | Instructions for the title model |
| `src/title.rs`, `src/label.rs` | Title composition and label cleaning |
| `src/terminal.rs` | Kitty tab and terminal titles |
| `src/cache.rs` | Summary and label cache |
| `src/settings.rs` | Environment variables |
| `src/envfile.rs`, `src/hookcfg.rs` | Key file and Claude Code hook editing |
| `scripts/install_standalone.sh` | Installer steps |
| `scripts/build_cli.sh` | Builds the command, with a temporary Rust when needed |
| `installer/components.sh` | Installer component list |

The remaining Python files are tests that run the installer and the command from outside.

## Relationship to Agent Command Center

This repository owns prompt titles and finish-message summaries. When Linux Agent Command Center is installed, its installer copies the OpenRouter key to this project's key file, and its tracker calls `kitty-terminal-description`. Without the command, the tracker uses the raw prompt. This project does not need Agent Command Center.

## Shared installer files

`.installer-support/` is a licensed copy of the shared component menu from `linux_installation_scripts_functions`. `manifest.json` records its origin and SHA-256 hashes, and its `LICENSE.md` keeps the MIT grant. Regenerate these files from their source instead of editing them. A normal install downloads nothing extra for them.

`ISC_COMPONENT_LIB_DIR` and `ISC_FUNCTIONS_DIR` point the installer at a development copy of that library.
