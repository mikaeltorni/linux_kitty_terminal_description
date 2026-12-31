//! Labels kept on disk so paired title and completion calls agree.

use crate::settings;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

const FEATURE_LABEL_TTL: Duration = Duration::from_secs(2 * 60 * 60);

/// Read the cached model answer for a prompt.
/// Parameters: model - model ID; system_prompt - classifier system prompt; prompt - normalized prompt.
/// Returns: the answer, or None when missing, expired or disabled.
pub fn read_summary(model: &str, system_prompt: &str, prompt: &str) -> Option<String> {
    eprintln!("model={model} system_prompt_len={} prompt_len={}", system_prompt.len(), prompt.len());
    let result = settings::summary_cache_ttl().and_then(|ttl| read_fresh(&summary_path(model, system_prompt, prompt), ttl));
    eprintln!("hit={}", result.is_some());
    result
}

/// Cache the model answer for a prompt.
/// Parameters: model - model ID; system_prompt - classifier system prompt; prompt - normalized prompt; answer - text to keep.
/// Returns: None.
pub fn write_summary(model: &str, system_prompt: &str, prompt: &str, answer: &str) {
    eprintln!("model={model} system_prompt_len={} prompt_len={} answer_len={}", system_prompt.len(), prompt.len(), answer.len());
    if settings::summary_cache_ttl().is_some() {
        store(&summary_path(model, system_prompt, prompt), answer);
    }
    eprintln!("None");
}

/// Read the latest label of a project.
/// Parameters: project_path - project used as the key.
/// Returns: the label, or None when missing or older than two hours.
pub fn read_feature(project_path: &str) -> Option<String> {
    eprintln!("project_path={project_path}");
    let result = read_fresh(&feature_path(project_path), FEATURE_LABEL_TTL);
    eprintln!("hit={}", result.is_some());
    result
}

/// Remember the latest label of a project.
/// Parameters: project_path - project used as the key; label - text to keep.
/// Returns: None.
pub fn write_feature(project_path: &str, label: &str) {
    eprintln!("project_path={project_path} label_len={}", label.len());
    store(&feature_path(project_path), label);
    eprintln!("None");
}

/// Locate the cached answer for a prompt.
/// Parameters: model - model ID; system_prompt - classifier system prompt; prompt - normalized prompt.
/// Returns: the cache file path.
fn summary_path(model: &str, system_prompt: &str, prompt: &str) -> PathBuf {
    eprintln!("model={model} system_prompt_len={} prompt_len={}", system_prompt.len(), prompt.len());
    let result = settings::summary_cache_dir().join(file_name(&format!("{model}\n{system_prompt}\n{prompt}")));
    eprintln!("{}", result.display());
    result
}

/// Locate the label file of a project.
/// Parameters: project_path - project used as the key.
/// Returns: the label file path.
fn feature_path(project_path: &str) -> PathBuf {
    eprintln!("project_path={project_path}");
    let result = settings::state_dir().join("feature-label").join(file_name(project_path.trim()));
    eprintln!("{}", result.display());
    result
}

/// Name the file for a key.
/// Parameters: key - text identifying the entry.
/// Returns: a hashed file name.
fn file_name(key: &str) -> String {
    eprintln!("key_len={}", key.len());
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    let result = format!("{:016x}.txt", hasher.finish());
    eprintln!("{result}");
    result
}

/// Read a file that is recent enough.
/// Parameters: path - file to read; ttl - maximum age.
/// Returns: its trimmed text, or None when missing, empty or too old.
fn read_fresh(path: &Path, ttl: Duration) -> Option<String> {
    eprintln!("path={} ttl={ttl:?}", path.display());
    let modified = fs::metadata(path).and_then(|meta| meta.modified()).ok();
    // A timestamp in the future counts as fresh, as after a clock correction.
    let fresh = modified.is_some_and(|time| time.elapsed().unwrap_or_default() <= ttl);
    let result = fs::read_to_string(path).ok().filter(|_| fresh).map(|text| text.trim().to_string()).filter(|text| !text.is_empty());
    eprintln!("hit={}", result.is_some());
    result
}

/// Replace a file atomically; a failure only costs a later request.
/// Parameters: path - target file; text - content.
/// Returns: None.
fn store(path: &Path, text: &str) {
    eprintln!("path={} text_len={}", path.display(), text.len());
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let written = fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))
        .and_then(|()| fs::File::create(&temporary))
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .and_then(|()| fs::rename(&temporary, path));
    if let Err(err) = written {
        let _ = fs::remove_file(&temporary);
        eprintln!("could not store {}: {err}", path.display());
    }
    eprintln!("None");
}

#[cfg(test)]
mod tests {
    use super::summary_path;

    /// Changing the classifier prompt must invalidate cached answers.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn summary_path_changes_when_system_prompt_changes() {
        eprintln!("parameters=none");
        let first = summary_path("model-a", "prompt-v1", "convert python to rust");
        let second = summary_path("model-a", "prompt-v2", "convert python to rust");
        assert_ne!(first, second);
        eprintln!("None");
    }
}
