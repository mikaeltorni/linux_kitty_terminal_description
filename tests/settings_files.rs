//! Public checks for editing Claude settings and the key file.

mod common;

use common::Sandbox;
use serde_json::{json, Value};
use std::fs;
use std::os::unix::fs::PermissionsExt;

const HOOK: &str = "kitty-terminal-description claude-hook";

/// Adding and removing our hook keeps the user's hooks and settings.
/// Parameters: none.
/// Returns: None.
#[test]
fn hook_changes_preserve_user_hooks() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("hooks");
    let path = sandbox.home.join("settings.json");
    let file = path.to_str().unwrap();
    let own = json!({"type": "command", "command": "echo keep"});
    for original in [
        json!({"model": "x", "hooks": {"UserPromptSubmit": [{"matcher": "", "hooks": [own]}]}}),
        json!({"hooks": {"Stop": [{"hooks": [own]}], "UserPromptSubmit": ["odd", {"matcher": "a", "hooks": [own]}]}}),
        json!({"model": "x"}),
    ] {
        fs::write(&path, original.to_string()).unwrap();
        for _ in 0..2 {
            assert!(sandbox.run(&["hook-config", file, HOOK], "", &[]).status.success());
            assert_eq!(sandbox.read("settings.json").matches(HOOK).count(), 1);
        }
        assert!(sandbox.run(&["hook-remove", file], "", &[]).status.success());
        assert_eq!(serde_json::from_str::<Value>(&sandbox.read("settings.json")).unwrap(), original);
    }
    eprintln!("None");
}

/// Settings that cannot be parsed are reported and left alone.
/// Parameters: none.
/// Returns: None.
#[test]
fn unreadable_settings_are_not_replaced() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("broken");
    let path = sandbox.home.join("settings.json");
    for text in ["{\"model\": \"x\", // comment\n}", "[]"] {
        fs::write(&path, text).unwrap();
        let output = sandbox.run(&["hook-config", path.to_str().unwrap(), HOOK], "", &[]);
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(sandbox.read("settings.json"), text);
    }
    fs::write(&path, "\n").unwrap();
    assert!(sandbox.run(&["hook-config", path.to_str().unwrap(), HOOK], "", &[]).status.success());
    eprintln!("None");
}

/// Keys are stored privately, and unsafe or missing keys change nothing.
/// Parameters: none.
/// Returns: None.
#[test]
fn key_file_edits_are_private_and_safe() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("keys");
    let target = sandbox.home.join("openrouter.env");
    let source = sandbox.home.join("source.env");
    let (target_text, source_text) = (target.to_str().unwrap(), source.to_str().unwrap());
    fs::write(&source, "OTHER=source\n").unwrap();
    sandbox.run(&["env-copy-key", source_text, target_text], "", &[]);
    assert!(!target.exists());
    fs::write(&target, "KEEP=1\nOPENROUTER_API_KEY=old\n").unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o644)).unwrap();
    for bad in ["", "secret\nOTHER=value"] {
        assert_eq!(sandbox.run(&["env-set-key", target_text], bad, &[]).status.code(), Some(2));
    }
    let output = sandbox.run(&["env-set-key", target_text], "sk-super-secret\n", &[]);
    assert!(output.status.success());
    assert!(!String::from_utf8_lossy(&output.stderr).contains("sk-super-secret"));
    assert_eq!(sandbox.read("openrouter.env"), "KEEP=1\nOPENROUTER_API_KEY=sk-super-secret\n");
    assert_eq!(fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o600);
    eprintln!("None");
}
