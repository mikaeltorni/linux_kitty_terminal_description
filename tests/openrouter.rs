//! Public checks for OpenRouter requests and their failures.

mod common;

use common::{stdout, Sandbox};
use serde_json::{json, Value};

/// A request larger than one 128 KiB argument must reach curl through stdin.
/// Parameters: none.
/// Returns: None.
#[test]
fn large_prompts_are_sent_through_stdin() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("large");
    sandbox.answer("# Final");
    let user = "x".repeat(300_000);
    let request = json!({"system_prompt": "Contract", "user_prompt": user}).to_string();
    let reply: Value = serde_json::from_str(&stdout(&sandbox.run(&["generate-json"], &request, &[]))).unwrap();
    assert_eq!(reply, json!({"detail": "", "status": "ok", "text": "# Final"}));
    let body: Value = serde_json::from_str(&sandbox.read("body")).unwrap();
    assert_eq!(body["messages"][1]["content"], user);
    assert!(!sandbox.read("args").contains("xxx"));
    eprintln!("None");
}

/// Requests honor the caller's model and temperature and the configured limits.
/// Parameters: none.
/// Returns: None.
#[test]
fn generate_json_uses_request_settings_and_timeout() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("settings");
    sandbox.answer("done");
    let pinned = r#"{"system_prompt":"s","user_prompt":"u","model":"vendor/pinned","temperature":0.5,"max_tokens":7}"#;
    let plain = r#"{"system_prompt":"s","user_prompt":"u","model":""}"#;
    for (request, envs, model, temperature, tokens, limit) in [
        (pinned, vec![], "vendor/pinned", 0.5, 7, "600"),
        (plain, vec![("KTD_OPENROUTER_GENERATE_TIMEOUT", "12.5")], "google/gemini-2.5-flash-lite", 0.0, 65_536, "12.5"),
        (plain, vec![("KTD_OPENROUTER_GENERATE_TIMEOUT", "-1"), ("KTD_OPENROUTER_SUMMARY_MODEL", "vendor/env")], "vendor/env", 0.0, 65_536, "600"),
    ] {
        assert!(stdout(&sandbox.run(&["generate-json"], request, &envs)).contains(r#""status": "ok""#));
        let body: Value = serde_json::from_str(&sandbox.read("body")).unwrap();
        assert_eq!(body["model"], model);
        assert_eq!(body["temperature"], temperature);
        assert_eq!(body["max_tokens"], tokens);
        assert!(sandbox.read("args").contains(&format!("-m\n{limit}\n")), "{limit}");
    }
    eprintln!("None");
}

/// Failures keep the raw title and name a reason callers can act on.
/// Parameters: none.
/// Returns: None.
#[test]
fn failures_are_classified() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("failures");
    let describe = ["describe", "--json", "--prompt", "fix tests", "--project-path", "/work/demo"];
    for (code, payload, status) in [
        (429, "{}", "rate_limited"),
        (503, "upstream rate limit", "rate_limited"),
        (402, "{}", "out_of_credits"),
        (400, "You are out of credits", "out_of_credits"),
        (500, "boom", "error"),
        (200, "not json", "error"),
        (200, "{}", "error"),
    ] {
        sandbox.curl(code, payload);
        let reply: Value = serde_json::from_str(&stdout(&sandbox.run(&describe, "", &[]))).unwrap();
        assert_eq!(reply["status"], status, "{code} {payload}");
        assert_eq!(reply["title"], "fix tests · Demo");
    }
    sandbox.program("curl", "echo 'curl: (28) timed out' >&2; exit 28");
    let reply: Value = serde_json::from_str(&stdout(&sandbox.run(&describe, "", &[]))).unwrap();
    assert_eq!(reply["detail"], "request failed: curl: (28) timed out");
    eprintln!("None");
}

/// Commit subjects are validated, and neither diff nor subject failures leak the diff.
/// Parameters: none.
/// Returns: None.
#[test]
fn commit_message_validates_the_subject() {
    eprintln!("parameters=none");
    let sandbox = Sandbox::new("commit");
    let diff = "diff --git a/a.py b/a.py\n+private-diff-line";
    for (answer, code, expected) in [
        ("feat(review): add worktree diff navigation", 0, "feat(review): add worktree diff navigation\n"),
        ("fix(ui): correct colors.\nextra", 0, "fix(ui): correct colors\n"),
        ("Here is your commit message", 2, ""),
        (&format!("feat: {}", "x".repeat(200)), 2, ""),
    ] {
        sandbox.answer(answer);
        let output = sandbox.run(&["commit-message", "--project-path", "/repo/demo"], diff, &[]);
        assert_eq!(output.status.code(), Some(code), "{answer}");
        assert_eq!(stdout(&output), expected);
        assert!(!String::from_utf8_lossy(&output.stderr).contains("private-diff-line"));
    }
    let output = sandbox.run(&["commit-message"], diff, &[("OPENROUTER_API_KEY", "")]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("no OPENROUTER_API_KEY"));
    assert_eq!(sandbox.run(&["commit-message"], " \n", &[]).status.code(), Some(2));
    eprintln!("None");
}
