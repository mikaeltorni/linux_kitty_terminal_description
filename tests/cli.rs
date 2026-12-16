//! Public checks for the Kitty description command.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_kitty-terminal-description"))
}

fn isolated(command: &mut Command) {
    let home = std::env::temp_dir().join(format!("kitty-cli-{}", std::process::id()));
    let _ = fs::create_dir_all(&home);
    command.env("XDG_CONFIG_HOME", &home);
    command.env("OPENROUTER_ENV_FILE", home.join("missing.env"));
    command.env("KITTY_TERMINAL_DESCRIPTION_STATE_DIR", &home);
    command.env_remove("OPENROUTER_API_KEY");
    command.env_remove("CODEX_AGENT_PROJECT_PATH");
}

/// Verify offline title and metadata.
/// Parameters: none.
/// Returns: None.
#[test]
fn describe_without_key_matches_raw_title_twice() {
    eprintln!("parameters=none");
    let mut runs = Vec::new();
    for _ in 0..2 {
        let mut command = Command::new(bin());
        isolated(&mut command);
        command.args(["describe", "--prompt", "fix the queue race", "--project-path", "/work/demo"]);
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(0));
        runs.push(String::from_utf8_lossy(&output.stdout).to_string());
    }
    assert_eq!(runs[0], "fix the queue race · Demo\n");
    assert_eq!(runs[0], runs[1]);
    let mut command = Command::new(bin());
    isolated(&mut command);
    command.args(["describe", "--json", "--prompt", "fix the queue race", "--project-path", "/work/demo"]);
    let output = command.output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "{\"category\": \"\", \"detail\": \"no OPENROUTER_API_KEY\", \"label\": \"\", \"status\": \"no_key\", \"title\": \"fix the queue race \\u00b7 Demo\"}"
    );
    eprintln!("None");
}

#[test]
fn copy_key_and_hook_config_match_python_files() {
    let dir = std::env::temp_dir().join(format!("kitty-setup-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("source.env");
    let target = dir.join("target.env");
    fs::write(&source, "OTHER=1\nexport OPENROUTER_API_KEY=sk-test-value\nSECRET=no\n").unwrap();
    let output = Command::new(bin()).args(["env-copy-key", source.to_str().unwrap(), target.to_str().unwrap()]).output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(fs::read_to_string(&target).unwrap(), "export OPENROUTER_API_KEY=sk-test-value\n");
    assert_eq!(fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o600);
    let settings = dir.join("settings.json");
    let output = Command::new(bin()).args(["hook-config", settings.to_str().unwrap(), "kitty-terminal-description claude-hook"]).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let golden = "{\n  \"hooks\": {\n    \"UserPromptSubmit\": [\n      {\n        \"matcher\": \"\",\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"kitty-terminal-description claude-hook\"\n          }\n        ]\n      }\n    ]\n  }\n}\n";
    assert_eq!(fs::read_to_string(&settings).unwrap(), golden);
    let again = Command::new(bin()).args(["hook-config", settings.to_str().unwrap(), "kitty-terminal-description claude-hook"]).output().unwrap();
    assert_eq!(again.status.code(), Some(0));
    assert_eq!(fs::read_to_string(&settings).unwrap(), golden);
    let _ = fs::remove_dir_all(dir);
}

/// Replay the logged throttle through the public JSON title command.
/// Parameters: none.
/// Returns: None.
#[test]
fn describe_routes_around_the_logged_primary_model_throttle() {
    eprintln!("parameters=none");
    let dir = std::env::temp_dir().join(format!("kitty-title-throttle-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let curl = dir.join("curl");
    // Simulate OpenRouter routing the same request to a healthy fallback.
    fs::write(&curl, r#"#!/bin/sh
while [ "$#" -gt 1 ] && [ "$1" != "--data-binary" ]; do shift; done
case "$2" in
    *'"model":"openai/gpt-4.1-nano"'*)
        printf '%s\n200' '{"choices":[{"message":{"content":"Pinned title model"}}]}'
        ;;
    *'lets add the logo to each of the bars'*'"models":["qwen/qwen4-35b-a3b","qwen/qwen3.7-flash"]'*)
        printf '%s\n200' '{"model":"qwen/qwen3.7-flash","choices":[{"message":{"content":"feature|Logo background placement"}}]}'
        ;;
    *)
        printf '%s\n429' '{"error":{"message":"Provider returned error","code":429,"metadata":{"raw":"qwen/qwen4-35b-a3b is temporarily rate-limited upstream."}}}'
        ;;
esac
"#).unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o700)).unwrap();
    let mut paths = vec![dir.clone()];
    paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    for (model, prompt, status, label, title) in [
        (
            None, include_str!("title_rate_limit_prompt.txt").trim(), "ok",
            "Logo background placement", "Logo background placement · Demo",
        ),
        (
            Some("openai/gpt-4.1-nano"), "Fix the queue race", "ok",
            "Pinned title model", "Pinned title model · Demo",
        ),
        (
            None, "Fix the queue race", "error",
            "", "Fix the queue race · Demo",
        ),
    ] {
        let mut command = Command::new(bin());
        isolated(&mut command);
        if let Some(model) = model {
            command.env("OPENROUTER_SUMMARY_MODEL", model);
        } else {
            command.env_remove("OPENROUTER_SUMMARY_MODEL");
        }
        let output = command
            .env("PATH", std::env::join_paths(&paths).unwrap())
            .env("OPENROUTER_API_KEY", "test-key")
            .args(["describe", "--json", "--prompt", prompt, "--project-path", "/work/demo"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{:?}", output);
        let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["status"], status, "{result}");
        assert_eq!(result["label"], label);
        assert_eq!(result["category"], if label == "Logo background placement" { "feature" } else { "" });
        assert_eq!(result["title"], title);
    }
    fs::remove_dir_all(dir).unwrap();
    eprintln!("None");
}

/// The OpenRouter key must never appear in curl's argv (/proc/<pid>/cmdline is
/// world-readable); curl gets a mode-0600 config file via --config instead.
/// Parameters: none. Returns: None.
#[test]
fn curl_argv_never_contains_the_api_key() {
    eprintln!("parameters=none");
    let dir = std::env::temp_dir().join(format!("kitty-curl-argv-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let curl = dir.join("curl");
    let record = dir.join("record.txt");
    fs::write(&curl, format!(r#"#!/bin/sh
printf '%s\n' "$@" >> {record}
config=""
prev=""
for arg in "$@"; do
  if [ "$prev" = "--config" ]; then config="$arg"; fi
  prev="$arg"
done
if [ -n "$config" ]; then
  printf 'config=%s mode=%s\n' "$config" "$(stat -c %a "$config" 2>/dev/null)" >> {record}
  cat "$config" >> {record}
fi
printf '%s\n200' '{{"choices":[{{"message":{{"content":"Keyless argv label"}}}}]}}'
"#, record = record.display())).unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o700)).unwrap();
    let mut paths = vec![dir.clone()];
    paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    let mut command = Command::new(bin());
    isolated(&mut command);
    let output = command
        .env("PATH", std::env::join_paths(&paths).unwrap())
        .env("OPENROUTER_API_KEY", "sk-test-secret-key-123")
        .args(["describe", "--json", "--prompt", "rotate the vault keys", "--project-path", "/work/demo"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output);
    let record = fs::read_to_string(&record).unwrap();
    // The argv lines (everything recorded before the config= marker) must not
    // contain the key; only the config file body may.
    assert!(!record.lines().take_while(|l| !l.starts_with("config=")).any(|l| l.contains("sk-test-secret-key-123")), "api key leaked into curl argv:\n{record}");
    assert!(record.contains("--config"), "curl must receive a config file:\n{record}");
    assert!(record.contains("Authorization: Bearer sk-test-secret-key-123"), "config file must carry the header:\n{record}");
    assert!(record.contains("mode=600"), "config file must be mode 0600:\n{record}");
    let config_paths: Vec<&str> = record.lines().filter_map(|l| l.strip_prefix("config=")).map(|l| l.split_whitespace().next().unwrap_or("")).collect();
    assert!(!config_paths.is_empty());
    for path in config_paths {
        assert!(!PathBuf::from(path).exists(), "config file must be removed after the request: {path}");
    }
    fs::remove_dir_all(&dir).unwrap();
    eprintln!("None");
}

/// Full prompts must not be logged; only their lengths may appear on stderr.
/// Parameters: none. Returns: None.
#[test]
fn stderr_logs_prompt_lengths_not_full_prompts() {
    eprintln!("parameters=none");
    let dir = std::env::temp_dir().join(format!("kitty-stderr-prompt-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let curl = dir.join("curl");
    fs::write(&curl, "#!/bin/sh\nprintf '%s\\n200' '{\"choices\":[{\"message\":{\"content\":\"Logged length only\"}}]}'\n").unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o700)).unwrap();
    let mut paths = vec![dir.clone()];
    paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    let marker = "super-private-prompt-marker-9f3d";
    let prompt = format!("please handle {marker} carefully");
    let mut command = Command::new(bin());
    isolated(&mut command);
    let output = command
        .env("PATH", std::env::join_paths(&paths).unwrap())
        .env("OPENROUTER_API_KEY", "sk-test-secret-key-123")
        .args(["describe", "--json", "--prompt", &prompt, "--project-path", "/work/demo"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains(marker), "full prompt leaked to stderr:\n{stderr}");
    assert!(stderr.contains("prompt_len="), "expected a length-only log line:\n{stderr}");
    assert!(stderr.contains("user_prompt_len="), "expected a length-only log line:\n{stderr}");
    fs::remove_dir_all(&dir).unwrap();
    eprintln!("None");
}

/// Title classification must quote raw user text as data and run deterministically.
/// Parameters: none.
/// Returns: None.
#[test]
fn describe_quotes_user_message_and_uses_zero_temperature() {
    eprintln!("parameters=none");
    let dir = std::env::temp_dir().join(format!("kitty-quote-temp-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let curl = dir.join("curl");
    let body_file = dir.join("body.json");
    fs::write(&curl, format!(r#"#!/bin/sh
while [ "$#" -gt 1 ] && [ "$1" != "--data-binary" ]; do shift; done
printf '%s' "$2" > {body}
printf '%s\n200' '{{"choices":[{{"message":{{"content":"bugfix|Fix review queue stuck"}}}}]}}'
"#, body = body_file.display())).unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o700)).unwrap();
    let mut paths = vec![dir.clone()];
    paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    let mut command = Command::new(bin());
    isolated(&mut command);
    let output = command
        .env("PATH", std::env::join_paths(&paths).unwrap())
        .env("OPENROUTER_API_KEY", "sk-test-key")
        .args(["describe", "--json", "--prompt", "/goal investigate why queue is stuck and fix it", "--project-path", "/work/demo"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output);
    let sent: serde_json::Value = serde_json::from_str(&fs::read_to_string(&body_file).unwrap()).unwrap();
    assert_eq!(sent["temperature"], serde_json::json!(0.0));
    let user_msg = sent["messages"][1]["content"].as_str().unwrap_or("");
    assert!(user_msg.contains("<user_message>\ninvestigate why queue is stuck and fix it\n</user_message>"), "unexpected user message:\n{user_msg}");
    let reply: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(reply["category"], "bugfix");
    assert_eq!(reply["label"], "Fix review queue stuck");
    fs::remove_dir_all(&dir).unwrap();
    eprintln!("None");
}
