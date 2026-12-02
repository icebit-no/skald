//! Skald's own side of updating itself (D-99). At start, a staged build that a quit missed takes this one's
//! place and starts in its stead, or what the last update left is deleted. Later, the restart into a staged
//! build, on «Start på nytt» or when Skald is idle; the swap at quit is the shell's.

use std::path::Path;

use skald_release::{Keys, Staged, Target, Version};

use crate::say::{Line, Printer};

/// What the start found.
pub(crate) enum AtStart {
    /// This Skald cannot replace itself, so Om says how to update it by hand.
    Fixed,
    /// It can replace itself, and goes on starting.
    Updatable(Target),
    /// A staged build took this one's place and starts in its stead, so this one ends here.
    Replaced,
}

/// This build's version.
pub(crate) fn running() -> Option<Version> {
    env!("CARGO_PKG_VERSION").parse().ok()
}

/// Before anything else of the app starts.
pub(crate) fn at_start(printer: &Printer) -> AtStart {
    let (Ok(target), Some(running)) = (Target::find(&Keys::built_in()), running()) else {
        return AtStart::Fixed;
    };
    if let Some(staged) = skald_release::pending(&target, &running) {
        match restart(&target, &staged) {
            Ok(()) => return AtStart::Replaced,
            Err(Restart::NotSwapped(reason)) => printer.say(Line::UpdateFailed(reason)),
            // The new build is in place but did not start, so this one runs on; what it would delete
            // is the build it runs from.
            Err(Restart::NotStarted(reason)) => {
                printer.say(Line::UpdateFailed(reason));
                return AtStart::Updatable(target);
            }
        }
    }
    if skald_release::tidy(&target, &running).is_some() {
        printer.say(Line::Updated(running.to_string()));
    }
    AtStart::Updatable(target)
}

/// Why a restart into a staged build did not happen.
#[derive(Debug)]
pub(crate) enum Restart {
    /// Nothing changed; the staged build is still staged.
    NotSwapped(String),
    /// The new build is in place, but it could not be started.
    NotStarted(String),
}

/// Puts the staged build in place and has it started once this process has ended; the caller then ends
/// the app.
pub(crate) fn restart(target: &Target, staged: &Staged) -> Result<(), Restart> {
    skald_release::swap(target, staged).map_err(|error| Restart::NotSwapped(error.to_string()))?;
    relaunch(target.installed()).map_err(|error| Restart::NotStarted(error.to_string()))
}

/// Starts `app` once this process has ended, as the user would open it: in the menu bar, with no window and
/// without taking the focus. The new build cannot start before, since this one holds the instance lock.
#[cfg(target_os = "macos")]
fn relaunch(app: &Path) -> std::io::Result<()> {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    // A minute at most, so a Skald that never ends does not keep the shell waiting for ever.
    let script = r#"i=0
while kill -0 "$1" 2>/dev/null && [ "$i" -lt 600 ]; do sleep 0.1; i=$((i + 1)); done
exec /usr/bin/open -g "$2""#;
    Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .arg("skald-restart")
        .arg(std::process::id().to_string())
        .arg(app)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(|_| ())
}

#[cfg(not(target_os = "macos"))]
fn relaunch(_: &Path) -> std::io::Result<()> {
    Err(std::io::Error::other(
        "Skald does not restart itself on this system",
    ))
}
