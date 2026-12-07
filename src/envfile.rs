//! Copy or store only OPENROUTER_API_KEY.

use std::fs;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

fn env_key(line: &str) -> String {
    let stripped = line.trim();
    let mut key = stripped.split_once('=').map(|(key, _)| key.trim()).unwrap_or("");
    if let Some(rest) = key.strip_prefix("export ") {
        key = rest.trim();
    }
    key.to_string()
}

pub fn copy_openrouter_key(source: &Path, target: &Path) -> bool {
    let Ok(text) = fs::read_to_string(source) else { return false };
    let mut key_line = "";
    for raw in text.lines() {
        let stripped = raw.trim();
        if stripped.is_empty() || stripped.starts_with('#') || !stripped.contains('=') {
            continue;
        }
        if env_key(stripped) == "OPENROUTER_API_KEY" {
            key_line = stripped;
            break;
        }
    }
    if key_line.is_empty() {
        return false;
    }
    write_lines(target, key_line)
}

pub fn write_openrouter_key(target: &Path, key: &str) -> bool {
    if key.is_empty() || key.contains('\n') || key.contains('\r') {
        return false;
    }
    write_lines(target, &format!("OPENROUTER_API_KEY={key}"))
}

fn write_lines(target: &Path, key_line: &str) -> bool {
    eprintln!("target={target:?}");
    let mut lines = Vec::new();
    if let Ok(existing) = fs::read_to_string(target) {
        for raw in existing.lines() {
            if env_key(raw) != "OPENROUTER_API_KEY" {
                lines.push(raw.to_string());
            }
        }
    }
    lines.push(key_line.to_string());
    if let Some(parent) = target.parent() {
        if fs::create_dir_all(parent).is_err() {
            return false;
        }
    }
    let body = format!("{}\n", lines.join("\n").trim_end());
    let result = write_private(target, &body);
    eprintln!("{result}");
    result
}

/// Write the env file so the secret never exists group/other-readable. A fresh
/// file is created atomically with create_new + mode 0o600 (there is no 0644
/// window between create and chmod, unlike fs::write + set_permissions); an
/// existing file is replaced by renaming a fresh mode-0600 staged temp file over
/// it, which is atomic and keeps the 0600 mode.
/// Parameters: target - env file path; body - complete file contents (never logged).
/// Returns: true when the file holds the new body with mode 0o600.
fn write_private(target: &Path, body: &str) -> bool {
    eprintln!("target={target:?}");
    // Fresh file: create_new + mode 0o600 in a single atomic open. The mode is
    // masked by the umask, but 0o600 has no group/other bits for a umask to
    // clear, so the file is always born private.
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(target)
    {
        Ok(mut file) => return file.write_all(body.as_bytes()).is_ok(),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => return false,
    }
    // Existing file: stage a fresh 0600 temp next to the target, then rename it
    // over the target (rename keeps the temp file's 0600 mode).
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "env".to_string());
    for attempt in 0..64u32 {
        let temp = parent.join(format!(".{name}.tmp-{}-{attempt}", std::process::id()));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temp)
        {
            Ok(mut file) => {
                if file.write_all(body.as_bytes()).is_err() {
                    let _ = fs::remove_file(&temp);
                    return false;
                }
                drop(file);
                if fs::rename(&temp, target).is_ok() {
                    eprintln!("true");
                    return true;
                }
                let _ = fs::remove_file(&temp);
                return false;
            }
            Err(_) => continue,
        }
    }
    eprintln!("false");
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// A fresh env file is created atomically with mode 0600 and the key line.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn fresh_env_file_is_born_mode_0600() {
        println!("parameters=none");
        let dir = std::env::temp_dir().join(format!("envfile-test-fresh-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("openrouter.env");
        assert!(write_openrouter_key(&target, "sk-test-secret"));
        assert_eq!(fs::read_to_string(&target).unwrap(), "OPENROUTER_API_KEY=sk-test-secret\n");
        assert_eq!(fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o600);
        fs::remove_dir_all(&dir).unwrap();
        println!("None");
    }

    /// Rewriting an existing (even world-readable) env file replaces it with a
    /// mode-0600 file, preserves unrelated lines, and leaves no temp behind.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn rewrite_of_existing_file_stays_mode_0600_without_temp_left() {
        println!("parameters=none");
        let dir = std::env::temp_dir().join(format!("envfile-test-rewrite-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("openrouter.env");
        fs::write(&target, "KEEP=1\nOPENROUTER_API_KEY=old\n").unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(write_openrouter_key(&target, "sk-new-secret"));
        assert_eq!(fs::read_to_string(&target).unwrap(), "KEEP=1\nOPENROUTER_API_KEY=sk-new-secret\n");
        assert_eq!(fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o600);
        let leftovers: Vec<_> = fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name()).collect();
        assert_eq!(leftovers, vec![std::ffi::OsString::from("openrouter.env")], "{leftovers:?}");
        fs::remove_dir_all(&dir).unwrap();
        println!("None");
    }
}
