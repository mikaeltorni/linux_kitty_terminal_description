//! Public checks for renaming the tab from the title command and the Claude hook.

mod common;

use common::{stdout, Sandbox};
use std::fs;

const OFFLINE: (&str, &str) = ("OPENROUTER_API_KEY", "");
const HOOK: &str = r#"{"hook_event_name":"UserPromptSubmit","prompt":"fix  tests","cwd":"/repo/demo"}"#;

/// Install a fake kitty that records its arguments.
/// Parameters: sandbox - test home; code - exit status.
/// Returns: None.
fn kitty(sandbox: &Sandbox, code: u8) {
    eprintln!("sandbox={} code={code}", sandbox.home.display());
    sandbox.program("kitty", &format!(r#"printf '%s|' "$@" >> "$HOME/kitty"; exit {code}"#));
    eprintln!("None");
}

/// The title command renames the tab and window, and prints only on request.
/// Parameters: none.
/// Returns: None.
#[test]
fn title_renames_the_kitty_window() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("kitty");
    kitty(&sandbox, 0);
    let args = ["title", "--prompt=fix tests", "--project-path", "/repo/demo", "--kitty-window-id", "7", "--codex-home", "x", "--kitty-listen-on", "y", "--kitty-pid", "1"];
    assert_eq!(stdout(&sandbox.run(&args, "", &[OFFLINE])), "");
    let expected = "@|set-tab-title|--match|window_id:7|fix tests · Demo|@|set-window-title|--match|id:7|fix tests · Demo|";
    assert_eq!(sandbox.read("kitty"), expected);
    let printed = sandbox.run(&["title", "--prompt", "fix tests", "--print-title"], "", &[OFFLINE]);
    assert!(stdout(&printed).starts_with("fix tests"));
    assert_eq!(sandbox.read("kitty"), expected);
    eprintln!("None");
}

/// The hook renames the tab silently and ignores everything else.
/// Parameters: none.
/// Returns: None.
#[test]
fn claude_hook_renames_the_tab() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("hook");
    kitty(&sandbox, 0);
    let envs = [OFFLINE, ("KITTY_WINDOW_ID", "3")];
    for ignored in ["", "not json", "[]", r#"{"hook_event_name":"Stop","prompt":"x"}"#, r#"{"hook_event_name":"UserPromptSubmit","prompt":" "}"#] {
        let output = sandbox.run(&["claude-hook"], ignored, &envs);
        assert!(output.status.success() && output.stdout.is_empty(), "{ignored}");
    }
    assert_eq!(sandbox.read("kitty"), "");
    sandbox.run(&["claude-hook"], HOOK, &[OFFLINE, ("KITTY_WINDOW_ID", "3"), ("TERM", "dumb")]);
    assert_eq!(sandbox.read("kitty"), "");
    assert_eq!(stdout(&sandbox.run(&["claude-hook"], HOOK, &envs)), "");
    assert!(sandbox.read("kitty").contains("window_id:3|fix tests · Demo|"));
    eprintln!("None");
}

/// A device gets a safe escape sequence when Kitty is absent or refuses.
/// Parameters: none.
/// Returns: None.
#[test]
fn title_falls_back_to_the_terminal_device() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("device");
    let device = sandbox.home.join("tty");
    let device_text = device.to_str().unwrap();
    for refuse in [false, true] {
        if refuse {
            kitty(&sandbox, 1);
        }
        fs::write(&device, "").unwrap();
        sandbox.run(&["claude-hook"], HOOK, &[OFFLINE, ("KITTY_WINDOW_ID", "3"), ("ACC_TERMINAL_DEVICE", device_text)]);
        assert_eq!(sandbox.read("tty"), "\u{1b}]2;fix tests · Demo\u{7}");
    }
    fs::write(&device, "").unwrap();
    sandbox.run(&["title", "--prompt", "a\u{1b}]0;x\u{7}b\u{202e}c", "--project-path", "/repo/demo", "--terminal-device", device_text], "", &[OFFLINE]);
    assert_eq!(sandbox.read("tty"), "\u{1b}]2;a]0;xbc · Demo\u{7}");
    let missing = sandbox.run(&["title", "--prompt", "x", "--terminal-device", "/nonexistent/tty"], "", &[OFFLINE]);
    assert!(missing.status.success());
    eprintln!("None");
}
