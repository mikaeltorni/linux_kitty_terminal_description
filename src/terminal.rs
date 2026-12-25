//! Applies a title to the Kitty tab, or to another terminal.

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::process::{Command, Stdio};

const MAX_TITLE_CHARS: usize = 255;

/// Name the current tab, preferring Kitty remote control over an escape sequence.
/// Parameters: title - text to show; window_id - Kitty window, or empty; device - terminal device for the escape sequence, or empty for standard output.
/// Returns: None.
pub fn set_title(title: &str, window_id: &str, device: &str) {
    eprintln!("title_len={} window_id={window_id} device={device}", title.len());
    let title = printable_title(title);
    let dumb = std::env::var("TERM").is_ok_and(|term| term == "dumb");
    if !title.is_empty() && !dumb && !(set_kitty_title(&title, window_id)) {
        write_title_sequence(&title, device);
    }
    eprintln!("None");
}

/// Reduce text to one printable line that fits a title.
/// Parameters: title - raw text.
/// Returns: the shortened text without control or invisible formatting characters.
fn printable_title(title: &str) -> String {
    eprintln!("title_len={}", title.len());
    let invisible = |ch: char| ch.is_control() || matches!(ch, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}');
    let line = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut result: String = line.chars().filter(|ch| !invisible(*ch)).collect();
    if result.chars().count() > MAX_TITLE_CHARS {
        let kept: String = result.chars().take(MAX_TITLE_CHARS - 3).collect();
        result = format!("{}...", kept.trim_end());
    }
    eprintln!("result_len={}", result.len());
    result
}

/// Rename a Kitty tab and window through remote control.
/// Parameters: title - printable title; window_id - Kitty window, or empty.
/// Returns: true when Kitty accepted both names.
fn set_kitty_title(title: &str, window_id: &str) -> bool {
    eprintln!("title_len={} window_id={window_id}", title.len());
    let rename = |action: &str, target: String| {
        let status = Command::new("kitty").args(["@", action, "--match", &target, title]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        status.is_ok_and(|status| status.success())
    };
    let result = !window_id.is_empty() && {
        let tab = rename("set-tab-title", format!("window_id:{window_id}"));
        let window = rename("set-window-title", format!("id:{window_id}"));
        tab && window
    };
    eprintln!("{result}");
    result
}

/// Send the standard title escape sequence.
/// Parameters: title - printable title; device - terminal device, or empty for standard output.
/// Returns: None.
fn write_title_sequence(title: &str, device: &str) {
    eprintln!("title_len={} device={device}", title.len());
    let sequence = format!("\x1b]2;{title}\x07");
    let written = if !device.is_empty() {
        fs::OpenOptions::new().write(true).open(device).and_then(|mut terminal| terminal.write_all(sequence.as_bytes()))
    } else if io::stdout().is_terminal() {
        let mut terminal = io::stdout();
        terminal.write_all(sequence.as_bytes()).and_then(|()| terminal.flush())
    } else {
        Ok(())
    };
    if let Err(err) = written {
        eprintln!("could not write the title: {err}");
    }
    eprintln!("None");
}
