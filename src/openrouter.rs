//! OpenRouter requests through curl, and the key lookup they need.

use crate::settings::expand_home;
use std::env;
use std::fs;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

const ENDPOINT: &str = "https://openrouter.ai/api/v1/chat/completions";

#[derive(Debug)]
pub struct Generated {
    pub status: String,
    pub label: String,
    pub detail: String,
}

/// Write one curl config file carrying a header line to a fresh mode-0600 file.
/// Parameters: header - the complete header line, e.g. "Authorization: Bearer ...".
/// Returns: the config file path, or None when no file could be created.
fn write_curl_config(header: &str) -> Option<PathBuf> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let escaped = header.replace('\\', "\\\\").replace('"', "\\\"");
    let content = format!("header = \"{escaped}\"\n");
    for _ in 0..64 {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!("kitty-openrouter-curl-{}-{id}.conf", std::process::id()));
        // create_new + mode 0600: the secret file never exists group/other-readable.
        let opened = fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path);
        match opened {
            Ok(mut file) => {
                if file.write_all(content.as_bytes()).is_err() {
                    let _ = fs::remove_file(&path);
                    continue;
                }
                return Some(path);
            }
            Err(_) => continue,
        }
    }
    None
}

/// Submit a chat request using the supplied routing order.
/// Parameters: system_prompt - model instructions; user_prompt - input text; models - nonempty ordered model IDs; max_tokens - output limit; temperature - sampling temperature; timeout - request limit in seconds.
/// Returns: response content or a structured failure.
pub fn request_chat(system_prompt: &str, user_prompt: &str, models: &[&str], max_tokens: i64, temperature: f64, timeout: f64) -> Generated {
    // Log prompt lengths only: full prompts may contain private text.
    eprintln!("system_prompt_len={} user_prompt_len={} models={models:?} max_tokens={max_tokens} temperature={temperature} timeout={timeout}", system_prompt.len(), user_prompt.len());
    let key = api_key();
    if key.is_empty() {
        let result = Generated { status: "no_key".into(), label: String::new(), detail: "no OPENROUTER_API_KEY".into() };
        eprintln!("{result:?}");
        return result;
    }
    let mut body = serde_json::json!({
        "messages": [
            {"role": "system", "content": system_prompt},
            {"role": "user", "content": user_prompt}
        ],
        "max_tokens": max_tokens,
        "temperature": temperature,
        "reasoning": {"enabled": false}
    });
    if let [model] = models {
        body["model"] = serde_json::json!(model);
    } else {
        body["models"] = serde_json::json!(models);
    }
    let body = body.to_string();
    // The API key must never appear in curl's argv: /proc/<pid>/cmdline is
    // world-readable. Hand curl a fresh mode-0600 config file via --config and
    // remove it as soon as the request finishes.
    let Some(config_path) = write_curl_config(&format!("Authorization: Bearer {key}")) else {
        let result = Generated { status: "error".into(), label: String::new(), detail: "could not create curl config file".into() };
        eprintln!("{result:?}");
        return result;
    };
    let output = run_curl(&config_path, &body, timeout);
    let _ = fs::remove_file(&config_path);
    let output = match output {
        Ok(output) if output.status.success() => output,
        failed => {
            let reason = failed.map(|output| String::from_utf8_lossy(&output.stderr).trim().to_string()).unwrap_or_else(|err| format!("curl: {err}"));
            let result = Generated { status: "error".into(), label: String::new(), detail: format!("request failed: {reason}") };
            eprintln!("{result:?}");
            return result;
        }
    };
    let text = String::from_utf8_lossy(&output.stdout).to_string();
    let (payload, code) = text.rsplit_once('\n').unwrap_or((text.as_str(), ""));
    if code != "200" {
        let result = Generated { status: classify_http_error(code, payload).into(), label: String::new(), detail: format!("HTTP {code}: {}", &payload.chars().take(200).collect::<String>()) };
        eprintln!("{result:?}");
        return result;
    }
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(payload) else {
        let result = Generated { status: "error".into(), label: String::new(), detail: "bad response".into() };
        eprintln!("{result:?}");
        return result;
    };
    let content = parsed.pointer("/choices/0/message/content").and_then(|value| value.as_str()).unwrap_or("").to_string();
    if content.trim().is_empty() {
        let result = Generated { status: "error".into(), label: String::new(), detail: "empty response".into() };
        eprintln!("{result:?}");
        return result;
    }
    let result = Generated { status: "ok".into(), label: content, detail: String::new() };
    eprintln!("status=ok label_len={}", result.label.len());
    result
}

/// Post one request body with curl.
/// Parameters: config_path - curl config holding the key header; body - JSON request; timeout - limit in seconds.
/// Returns: the finished curl process output, or the error that prevented it.
fn run_curl(config_path: &Path, body: &str, timeout: f64) -> std::io::Result<Output> {
    eprintln!("config_path={} body_len={} timeout={timeout}", config_path.display(), body.len());
    // The body goes through stdin: argv is world-readable and one argument is
    // limited to 128 KiB, which a large diff or prompt exceeds.
    let mut child = Command::new("curl")
        .args(["-sS", "-m", &timeout.to_string(), "-X", "POST", ENDPOINT, "--config"])
        .arg(config_path)
        .args(["-H", "Content-Type: application/json", "-H", "HTTP-Referer: https://github.com/mikaeltorni/linux_kitty_terminal_description", "-H", "X-Title: Linux Kitty Terminal Description", "--data-binary", "@-", "-w", "\n%{http_code}"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        // A curl that exits early closes the pipe; its exit status explains why.
        let _ = stdin.write_all(body.as_bytes());
    }
    let output = child.wait_with_output()?;
    eprintln!("curl_status={}", output.status);
    Ok(output)
}

/// Map a failed HTTP response to a status callers can act on.
/// Parameters: code - HTTP status code; body - response text.
/// Returns: rate_limited, out_of_credits or error.
fn classify_http_error(code: &str, body: &str) -> &'static str {
    eprintln!("code={code} body_len={}", body.len());
    let body = body.to_lowercase();
    let mentions = |words: &[&str]| words.iter().any(|word| body.contains(word));
    let result = if code == "429" || mentions(&["rate limit", "rate-limit"]) {
        "rate_limited"
    } else if code == "402" || mentions(&["insufficient", "out of credit", "credits", "quota"]) {
        "out_of_credits"
    } else {
        "error"
    };
    eprintln!("{result}");
    result
}

/// Find the OpenRouter key in the environment, then in the key files.
/// Parameters: none.
/// Returns: the key, or an empty string.
pub fn api_key() -> String {
    if let Some(key) = nonempty(&env::var("OPENROUTER_API_KEY").unwrap_or_default()) {
        return key;
    }
    for path in env_files() {
        if let Some(key) = key_in_file(&path) {
            return key;
        }
    }
    String::new()
}

/// List the key files, most specific first.
/// Parameters: none.
/// Returns: candidate paths.
fn env_files() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(path) = nonempty(&env::var("KTD_OPENROUTER_ENV_FILE").unwrap_or_default()) {
        paths.push(expand_home(&path));
    }
    let config = env::var("XDG_CONFIG_HOME").ok().filter(|value| !value.trim().is_empty()).map(PathBuf::from).or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
    if let Some(config) = config {
        paths.push(config.join("linux-kitty-terminal-description/openrouter.env"));
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            paths.push(parent.join(".env"));
            if let Some(grand) = parent.parent() {
                paths.push(grand.join(".env"));
            }
        }
    }
    paths
}

/// Read the OpenRouter key from one env file.
/// Parameters: path - env file.
/// Returns: the key, or None when absent or empty.
fn key_in_file(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || !line.contains('=') {
            continue;
        }
        let (mut key, value) = line.split_once('=').unwrap();
        key = key.trim().strip_prefix("export ").unwrap_or(key.trim());
        if key == "OPENROUTER_API_KEY" {
            return nonempty(value.trim().trim_matches('"').trim_matches('\''));
        }
    }
    None
}

/// Trim a value and drop it when nothing is left.
/// Parameters: value - raw text.
/// Returns: trimmed text or None.
fn nonempty(value: &str) -> Option<String> {
    let text = value.trim();
    if text.is_empty() { None } else { Some(text.to_string()) }
}
