//! Claude UserPromptSubmit hook registration for Kitty titles.

use serde_json::{json, Value};
use std::fs;
use std::path::Path;

const HOOK_COMMAND: &str = "kitty-terminal-description claude-hook";

/// Register a UserPromptSubmit hook once.
/// Parameters: path - Claude settings file; command - hook command.
/// Returns: nothing, or why the file was left unchanged.
pub fn configure(path: &Path, command: &str) -> Result<(), String> {
    eprintln!("path={} command={command}", path.display());
    let mut settings = read_object(path)?;
    let hooks = object_mut(&mut settings, "hooks");
    let entries = array_mut(hooks, "UserPromptSubmit");
    if !entries.iter().any(|entry| entry_has_command(entry, command)) {
        let mut attached = false;
        for entry in entries.iter_mut() {
            if entry.is_object() && entry.get("matcher").and_then(Value::as_str).unwrap_or("") == "" {
                if !entry.get("hooks").map(Value::is_array).unwrap_or(false) {
                    entry.as_object_mut().unwrap().insert("hooks".into(), json!([]));
                }
                entry.get_mut("hooks").and_then(Value::as_array_mut).unwrap().push(json!({"type": "command", "command": command}));
                attached = true;
                break;
            }
        }
        if !attached {
            entries.push(json!({"matcher": "", "hooks": [{"type": "command", "command": command}]}));
        }
    }
    write_pretty(path, &settings)?;
    eprintln!("configured");
    Ok(())
}

/// Remove our UserPromptSubmit hook and keep every other hook.
/// Parameters: path - Claude settings file.
/// Returns: nothing, or why writing failed.
pub fn remove(path: &Path) -> Result<(), String> {
    eprintln!("path={}", path.display());
    let Ok(text) = fs::read_to_string(path) else { return Ok(()) };
    let Ok(mut settings) = serde_json::from_str::<Value>(&text) else { return Ok(()) };
    let Some(settings_obj) = settings.as_object_mut() else { return Ok(()) };
    let Some(hooks) = settings_obj.get_mut("hooks").and_then(Value::as_object_mut) else { return Ok(()) };
    if let Some(entries) = hooks.get_mut("UserPromptSubmit").and_then(Value::as_array_mut) {
        entries.retain_mut(|entry| {
            let Some(commands) = entry.get_mut("hooks").and_then(Value::as_array_mut) else { return true };
            let before = commands.len();
            commands.retain(|hook| !hook.get("command").and_then(Value::as_str).is_some_and(|text| text.contains(HOOK_COMMAND)));
            // Drop only an entry that our own hook was the last part of.
            commands.len() == before || !commands.is_empty()
        });
        if entries.is_empty() {
            hooks.remove("UserPromptSubmit");
        }
    }
    if hooks.is_empty() {
        settings_obj.remove("hooks");
    }
    write_pretty(path, &settings)
}

fn entry_has_command(entry: &Value, command: &str) -> bool {
    entry.get("hooks").and_then(Value::as_array).map(|hooks| hooks.iter().any(|hook| hook.get("command").and_then(Value::as_str) == Some(command))).unwrap_or(false)
}

/// Read Claude settings without ever discarding content that does not parse.
/// Parameters: path - Claude settings file.
/// Returns: the settings object, empty for a missing or blank file, or the reason it cannot be edited.
fn read_object(path: &Path) -> Result<Value, String> {
    eprintln!("path={}", path.display());
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(format!("cannot read {}: {err}", path.display())),
    };
    let result = if text.trim().is_empty() { json!({}) } else {
        serde_json::from_str(&text).map_err(|err| format!("{} is not valid JSON, so it was left unchanged: {err}", path.display()))?
    };
    if !result.is_object() {
        return Err(format!("{} does not hold a JSON object, so it was left unchanged", path.display()));
    }
    eprintln!("read");
    Ok(result)
}

fn object_mut<'a>(value: &'a mut Value, key: &str) -> &'a mut serde_json::Map<String, Value> {
    let object = value.as_object_mut().unwrap();
    if !object.get(key).map(Value::is_object).unwrap_or(false) {
        object.insert(key.to_string(), json!({}));
    }
    object.get_mut(key).and_then(Value::as_object_mut).unwrap()
}

fn array_mut<'a>(object: &'a mut serde_json::Map<String, Value>, key: &str) -> &'a mut Vec<Value> {
    if !object.get(key).map(Value::is_array).unwrap_or(false) {
        object.insert(key.to_string(), json!([]));
    }
    object.get_mut(key).and_then(Value::as_array_mut).unwrap()
}

fn write_pretty(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|err| err.to_string())?;
    fs::write(path, format!("{text}\n")).map_err(|err| err.to_string())
}
