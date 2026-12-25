//! Isolated home, fake programs and command runner shared by the public tests.
#![allow(dead_code)]

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

pub struct Sandbox {
    pub home: PathBuf,
}

impl Sandbox {
    /// Create an empty home with a directory for fake programs.
    /// Parameters: name - unique test name.
    /// Returns: the sandbox, removed again when dropped.
    pub fn new(name: &str) -> Self {
        eprintln!("name={name}");
        let home = std::env::temp_dir().join(format!("ktd-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(home.join("bin")).unwrap();
        eprintln!("{}", home.display());
        Self { home }
    }

    /// Install a fake program ahead of the real one.
    /// Parameters: self - sandbox; name - program name; script - shell body.
    /// Returns: None.
    pub fn program(&self, name: &str, script: &str) {
        eprintln!("self={} name={name} script={script}", self.home.display());
        let path = self.home.join("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        eprintln!("None");
    }

    /// Install a fake curl that records its arguments and body, then answers.
    /// Parameters: self - sandbox; code - HTTP status; payload - response body.
    /// Returns: None.
    pub fn curl(&self, code: u16, payload: &str) {
        eprintln!("self={} code={code} payload={payload}", self.home.display());
        fs::write(self.home.join("reply"), format!("{payload}\n{code}")).unwrap();
        self.program("curl", r#"echo call >> "$HOME/calls"; printf '%s\n' "$@" > "$HOME/args"; cat > "$HOME/body"; cat "$HOME/reply""#);
        eprintln!("None");
    }

    /// Install a fake curl that answers with one message.
    /// Parameters: self - sandbox; content - message text.
    /// Returns: None.
    pub fn answer(&self, content: &str) {
        eprintln!("self={} content={content}", self.home.display());
        self.curl(200, &serde_json::json!({"choices": [{"message": {"content": content}}]}).to_string());
        eprintln!("None");
    }

    /// Run the command inside the sandbox with a test key.
    /// Parameters: self - sandbox; args - arguments; stdin - input text; envs - extra variables.
    /// Returns: the finished process output.
    pub fn run(&self, args: &[&str], stdin: &str, envs: &[(&str, &str)]) -> Output {
        eprintln!("self={} args={args:?} stdin_len={} envs={envs:?}", self.home.display(), stdin.len());
        let mut child = Command::new(env!("CARGO_BIN_EXE_kitty-terminal-description"))
            .args(args)
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", format!("{}:/usr/bin:/bin", self.home.join("bin").display()))
            .env("OPENROUTER_API_KEY", "sk-test")
            .envs(envs.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        let output = child.wait_with_output().unwrap();
        eprintln!("{output:?}");
        output
    }

    /// Read a file recorded in the sandbox.
    /// Parameters: self - sandbox; name - path below the home.
    /// Returns: its text, or an empty string when missing.
    pub fn read(&self, name: &str) -> String {
        eprintln!("self={} name={name}", self.home.display());
        let result = fs::read_to_string(self.home.join(Path::new(name))).unwrap_or_default();
        eprintln!("result_len={}", result.len());
        result
    }
}

impl Drop for Sandbox {
    /// Remove the sandbox.
    /// Parameters: self - sandbox.
    /// Returns: None.
    fn drop(&mut self) {
        eprintln!("self={}", self.home.display());
        let _ = fs::remove_dir_all(&self.home);
        eprintln!("None");
    }
}

/// Read standard output as text.
/// Parameters: output - finished process.
/// Returns: standard output.
pub fn stdout(output: &Output) -> String {
    eprintln!("status={}", output.status);
    let result = String::from_utf8(output.stdout.clone()).unwrap();
    eprintln!("{result}");
    result
}
