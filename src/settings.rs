//! Settings read from environment variables.

use std::env;
use std::path::PathBuf;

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
