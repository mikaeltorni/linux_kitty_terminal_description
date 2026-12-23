# Kitty tab title generator: development guide

Developer notes for [Linux Kitty Terminal Description](../README.md). User settings are in the [command and configuration reference](configuration.md).

## Run the tests

```bash
cargo test
uv sync --extra test
uv run pytest
bash -n install.sh scripts/install_standalone.sh
```

[uv](https://docs.astral.sh/uv/) resolves Python dependencies with a 24-hour release delay (`exclude-newer`) and verifies hashes. Do not use plain `pip install` for this project.

`cargo build && python3 tests/evaluate_titles.py` checks both title models with synthetic tasks and wrong-category controls. It sends paid requests to OpenRouter.

## Code layout

| File | Responsibility |
| --- | --- |
| `src/main.rs` | Rust command parsing |
| `src/summary.rs` | OpenRouter requests, models and key lookup |
| `src/title.rs`, `src/label.rs` | Title composition and label cleaning |
| `src/envfile.rs`, `src/hookcfg.rs` | Key file and Claude Code hook editing |
| `scripts/kitty_terminal_description.py` | Python launcher; re-exports the public names |
| `scripts/kitty_config.py` | Constants and environment variables |
| `scripts/kitty_labels.py` | Model output cleaning and parsing |
| `scripts/kitty_titles.py` | Title composition and terminal title writing |
| `scripts/kitty_cache.py` | Summary and label cache |
| `scripts/kitty_openrouter.py` | OpenRouter requests and responses |
| `installer/components.sh` | Installer component list |

The installer copies the Python modules next to the launcher. The orchestration functions stay in the launcher so callers can patch its attributes.

## Relationship to Agent Command Center

This repository owns prompt titles and finish-message summaries. When Linux Agent Command Center is installed, its installer copies the OpenRouter key to this project's key file, and its tracker calls `kitty-terminal-description`. Without the command, the tracker uses the raw prompt. This project does not need Agent Command Center.

## Shared installer files

`.installer-support/` is a licensed copy of the shared component menu from `linux_installation_scripts_functions`. `manifest.json` records its origin and SHA-256 hashes, and its `LICENSE.md` keeps the MIT grant. Regenerate these files from their source instead of editing them. A normal install downloads nothing extra for them.

`ISC_COMPONENT_LIB_DIR` and `ISC_FUNCTIONS_DIR` point the installer at a development copy of that library.
