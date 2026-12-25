//! Settings read from environment variables.

use std::env;
use std::path::PathBuf;
use std::time::Duration;

/// Resolve the limit for title and commit requests.
/// Parameters: none.
/// Returns: seconds from KTD_OPENROUTER_SUMMARY_TIMEOUT, or 8.
pub fn request_timeout() -> f64 {
    eprintln!("parameters=none");
    let result = positive_seconds("KTD_OPENROUTER_SUMMARY_TIMEOUT", 8.0);
    eprintln!("{result}");
    result
}

/// Resolve the limit for long text generation.
/// Parameters: none.
/// Returns: seconds from KTD_OPENROUTER_GENERATE_TIMEOUT, or 600.
pub fn generate_timeout() -> f64 {
    eprintln!("parameters=none");
    let result = positive_seconds("KTD_OPENROUTER_GENERATE_TIMEOUT", 600.0);
    eprintln!("{result}");
    result
}

/// Read a number from the environment.
/// Parameters: name - variable name.
/// Returns: the finite number, or None when unset or invalid.
fn number(name: &str) -> Option<f64> {
    eprintln!("name={name}");
    let result = env::var(name).ok().and_then(|raw| raw.trim().parse::<f64>().ok()).filter(|value| value.is_finite());
    eprintln!("{result:?}");
    result
}

/// Read a positive duration from the environment.
/// Parameters: name - variable name; default - seconds used for unset, invalid or non-positive values.
/// Returns: seconds.
fn positive_seconds(name: &str, default: f64) -> f64 {
    eprintln!("name={name} default={default}");
    let result = number(name).filter(|value| *value > 0.0).unwrap_or(default);
    eprintln!("{result}");
    result
}

/// Expand a leading "~/" to the home directory.
/// Parameters: path - path text.
/// Returns: the expanded path.
pub fn expand_home(path: &str) -> PathBuf {
    eprintln!("path={path}");
    let result = match (path.strip_prefix("~/"), env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(path),
    };
    eprintln!("{}", result.display());
    result
}

/// Resolve how long model answers stay cached.
/// Parameters: none.
/// Returns: the lifetime from KTD_OPENROUTER_SUMMARY_CACHE_TTL or six hours, and None when caching is disabled.
pub fn summary_cache_ttl() -> Option<Duration> {
    eprintln!("parameters=none");
    let seconds = number("KTD_OPENROUTER_SUMMARY_CACHE_TTL").unwrap_or(6.0 * 60.0 * 60.0);
    let result = Duration::try_from_secs_f64(seconds).ok().filter(|ttl| !ttl.is_zero());
    eprintln!("{result:?}");
    result
}

/// Resolve the directory holding saved labels.
/// Parameters: none.
/// Returns: KTD_STATE_DIR or the default state directory.
pub fn state_dir() -> PathBuf {
    eprintln!("parameters=none");
    let result = directory("KTD_STATE_DIR").unwrap_or_else(|| expand_home("~/.local/state/linux-kitty-terminal-description"));
    eprintln!("{}", result.display());
    result
}

/// Resolve the directory holding cached model answers.
/// Parameters: none.
/// Returns: KTD_OPENROUTER_SUMMARY_CACHE_DIR or a folder in the state directory.
pub fn summary_cache_dir() -> PathBuf {
    eprintln!("parameters=none");
    let result = directory("KTD_OPENROUTER_SUMMARY_CACHE_DIR").unwrap_or_else(|| state_dir().join("summary-cache"));
    eprintln!("{}", result.display());
    result
}

/// Read a directory from the environment.
/// Parameters: name - variable name.
/// Returns: the expanded path, or None when unset or blank.
fn directory(name: &str) -> Option<PathBuf> {
    eprintln!("name={name}");
    let result = env::var(name).ok().filter(|value| !value.trim().is_empty()).map(|value| expand_home(value.trim()));
    eprintln!("{result:?}");
    result
}
