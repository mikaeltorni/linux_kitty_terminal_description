//! Public checks for cached labels and completion messages.

mod common;

use common::{stdout, Sandbox};
use std::fs;
use std::time::{Duration, SystemTime};

const PROMPT: [&str; 6] = ["describe", "--json", "--prompt", "Fix flaky test", "--project-path", "/repo/example_project"];

/// Backdate every file in a sandbox directory.
/// Parameters: sandbox - test home; directory - path below it; seconds - age.
/// Returns: None.
fn age(sandbox: &Sandbox, directory: &str, seconds: u64) {
    eprintln!("sandbox={} directory={directory} seconds={seconds}", sandbox.home.display());
    for entry in fs::read_dir(sandbox.home.join(directory)).unwrap() {
        let file = fs::File::options().write(true).open(entry.unwrap().path()).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(seconds)).unwrap();
    }
    eprintln!("None");
}

/// Repeated prompts reuse one answer until it expires, per model.
/// Parameters: none.
/// Returns: None.
#[test]
fn repeated_prompts_reuse_the_answer() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("cache");
    sandbox.answer("bugfix|Fix flaky test");
    let calls = |expected: usize| assert_eq!(sandbox.read("calls").lines().count(), expected);
    let first = stdout(&sandbox.run(&PROMPT, "", &[]));
    assert!(first.contains(r#""detail": """#));
    let cached = stdout(&sandbox.run(&PROMPT, "", &[("OPENROUTER_API_KEY", "")]));
    assert_eq!(cached, first.replace(r#""detail": """#, r#""detail": "cache""#));
    calls(1);
    sandbox.run(&PROMPT, "", &[("KTD_OPENROUTER_SUMMARY_MODEL", "vendor/other")]);
    calls(2);
    sandbox.run(&PROMPT, "", &[("KTD_OPENROUTER_SUMMARY_CACHE_TTL", "0")]);
    calls(3);
    sandbox.run(&PROMPT, "", &[("KTD_OPENROUTER_SUMMARY_CACHE_DIR", "~/elsewhere")]);
    calls(4);
    assert_eq!(fs::read_dir(sandbox.home.join("elsewhere")).unwrap().count(), 1);
    age(&sandbox, ".local/state/linux-kitty-terminal-description/summary-cache", 6 * 3600 + 60);
    sandbox.run(&PROMPT, "", &[]);
    calls(5);
    eprintln!("None");
}

/// An unusable answer is reported and never cached.
/// Parameters: none.
/// Returns: None.
#[test]
fn empty_labels_are_not_cached() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("empty");
    sandbox.answer("bugfix|");
    for _ in 0..2 {
        assert!(stdout(&sandbox.run(&PROMPT, "", &[])).contains(r#""detail": "empty label""#));
    }
    assert_eq!(sandbox.read("calls").lines().count(), 2);
    eprintln!("None");
}

/// Completion messages use the project's latest label for two hours.
/// Parameters: none.
/// Returns: None.
#[test]
fn completion_message_uses_the_latest_label() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("completion");
    let envs = [("KTD_STATE_DIR", "~/state")];
    let derived = ["completion-message", "--project-path", "/repo/example_project"];
    let named = ["completion-message", "--project-name", "My app", "--project-path", "/repo/example_project"];
    assert_eq!(stdout(&sandbox.run(&derived, "", &envs)), "");
    sandbox.answer("bugfix|Flaky test fix");
    sandbox.run(&PROMPT, "", &envs);
    assert_eq!(stdout(&sandbox.run(&derived, "", &envs)), "Project Example project done with Flaky test fix\n");
    assert_eq!(stdout(&sandbox.run(&named, "", &envs)), "Project My app done with Flaky test fix\n");
    assert_eq!(stdout(&sandbox.run(&["completion-message"], "", &envs)), "");
    age(&sandbox, "state/feature-label", 2 * 3600 + 60);
    assert_eq!(stdout(&sandbox.run(&derived, "", &envs)), "");
    eprintln!("None");
}

/// Titles drop launch markers, and model reasoning never becomes a label.
/// Parameters: none.
/// Returns: None.
#[test]
fn text_is_cleaned_for_display() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("clean");
    for (prompt, title) in [
        ("/goal fix console title", "fix console title · Demo"),
        ("RAW:/goal fix console title", "fix console title · Demo"),
        ("RAW:plain prompt", "plain prompt · Demo"),
        ("/goalie rename", "/goalie rename · Demo"),
    ] {
        let output = sandbox.run(&["describe", "--prompt", prompt, "--project-path", "/repo/demo"], "", &[("OPENROUTER_API_KEY", "")]);
        assert_eq!(stdout(&output), format!("{title}\n"));
    }
    for (text, label) in [
        ("\"Persistent dark mode toggle.\"", "Persistent dark mode toggle"),
        ("Fix queue race condition\nextra line", "Fix queue race condition"),
        ("<think>let me consider</think>HTTP client retry", "HTTP client retry"),
        ("</think>Persistent dark mode toggle", "Persistent dark mode toggle"),
        ("<think>only reasoning, no answer", ""),
    ] {
        assert_eq!(stdout(&sandbox.run(&["clean-label", text], "", &[])), format!("{label}\n"));
    }
    eprintln!("None");
}
