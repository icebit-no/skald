//! What System's Omarchy look takes from the desktop besides the theme's colours (D-87): Hyprland's corner
//! rounding, asked over Hyprland's socket, and the font fontconfig gives for `monospace`, the one the bar
//! and the terminals are set in. Off Hyprland the corners are square; without fontconfig the family is left
//! to GPUI's fallback.

use std::env;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;

/// How long Hyprland may take to answer before the corners stay as they were.
const ANSWER_WITHIN: Duration = Duration::from_millis(200);

static ROUNDING: Mutex<Option<u16>> = Mutex::new(None);

/// Hyprland's `decoration:rounding` as last asked, asked now the first time.
pub(crate) fn rounding() -> u16 {
    let mut known = ROUNDING.lock().unwrap_or_else(PoisonError::into_inner);
    *known.get_or_insert_with(|| ask_rounding().unwrap_or(0))
}

/// Asks Hyprland again, as when the theme has changed or the pill appears: a theme can set its own rounding.
pub(crate) fn reread_rounding() {
    let asked = ask_rounding();
    let mut known = ROUNDING.lock().unwrap_or_else(PoisonError::into_inner);
    *known = Some(asked.or(*known).unwrap_or(0));
}

/// Hyprland's control socket for this session: `$XDG_RUNTIME_DIR/hypr/<instance>/.socket.sock`.
fn socket() -> Option<PathBuf> {
    let instance = env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?;
    let runtime = env::var_os("XDG_RUNTIME_DIR")?;
    Some(
        PathBuf::from(runtime)
            .join("hypr")
            .join(instance)
            .join(".socket.sock"),
    )
}

fn ask_rounding() -> Option<u16> {
    let mut stream = UnixStream::connect(socket()?).ok()?;
    stream.set_read_timeout(Some(ANSWER_WITHIN)).ok()?;
    stream.set_write_timeout(Some(ANSWER_WITHIN)).ok()?;
    stream.write_all(b"j/getoption decoration:rounding").ok()?;
    let mut answer = String::new();
    stream.read_to_string(&mut answer).ok()?;
    integer_in(&answer)
}

/// The `int` in Hyprland's answer, `{"option": "decoration:rounding", "int": 6, "set": true }`.
fn integer_in(answer: &str) -> Option<u16> {
    let after = answer.split("\"int\":").nth(1)?.trim_start();
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// The family fontconfig gives for `monospace`, asked once.
pub(crate) fn monospace_family() -> &'static str {
    static FAMILY: OnceLock<String> = OnceLock::new();
    FAMILY.get_or_init(|| {
        Command::new("fc-match")
            .args(["--format=%{family[0]}", "monospace"])
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .map(|family| family.trim().to_owned())
            .filter(|family| !family.is_empty())
            .unwrap_or_else(|| "monospace".to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rounding_is_read_from_hyprlands_answer() {
        assert_eq!(
            integer_in(r#"{"option": "decoration:rounding", "int": 6, "set": true }"#),
            Some(6)
        );
        assert_eq!(
            integer_in(r#"{"option":"decoration:rounding","int":0}"#),
            Some(0)
        );
        assert_eq!(integer_in("no such option"), None);
        assert_eq!(integer_in(r#"{"int": -1}"#), None);
    }
}
