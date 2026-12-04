//! Skald's own side of updating itself (D-99). At start, a staged build that a quit missed takes this one's
//! place and starts in its stead, or what the last update left is deleted. Later, the restart into a staged
//! build, on «Start på nytt» or when Skald is idle; the swap at quit is the shell's. The new build is told
//! how it was started, so it shows what that start shows (D-106).

use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};

use skald_release::{Keys, Staged, Target, Version};

use crate::files::{self, LockError};
use crate::say::{Line, Printer};
use crate::start::{self, Started};

/// In the environment of a Skald started by the one before it on Windows and Linux. That one still holds the
/// instance lock as it quits, so the new one waits for it.
const RESTARTED: &str = "SKALD_RESTARTED";

/// How long a restarted Skald waits for the one before it to end.
const WAIT_AT_MOST: Duration = Duration::from_secs(60);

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

/// Before anything else of the app starts. A staged build that takes this one's place starts as this one was
/// started.
pub(crate) fn at_start(printer: &Printer, started: Started) -> AtStart {
    let (Ok(target), Some(running)) = (Target::find(&Keys::built_in()), running()) else {
        return AtStart::Fixed;
    };
    if let Some(staged) = skald_release::pending(&target, &running) {
        match restart(&target, &staged, started) {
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
    if skald_release::tidy(&target, &running) {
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

/// Puts the staged build in place and has it started once this process has ended, as `started` says; the
/// caller then ends the app.
pub(crate) fn restart(target: &Target, staged: &Staged, started: Started) -> Result<(), Restart> {
    skald_release::swap(target, staged).map_err(|error| Restart::NotSwapped(error.to_string()))?;
    let args = start::restart_arguments(std::env::args_os().skip(1), started);
    relaunch(&target.program(), &args).map_err(|error| Restart::NotStarted(error.to_string()))
}

/// Starts `app` once this process has ended, as the user would open it, with `args`, without taking the
/// focus: the new build opens a window only where its start says so. It cannot start before, since this one
/// holds the instance lock.
#[cfg(target_os = "macos")]
fn relaunch(app: &Path, args: &[OsString]) -> std::io::Result<()> {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    // A minute at most, so a Skald that never ends does not keep the shell waiting for ever.
    let script = r#"i=0
while kill -0 "$1" 2>/dev/null && [ "$i" -lt 600 ]; do sleep 0.1; i=$((i + 1)); done
app=$2
shift 2
if [ "$#" -gt 0 ]; then exec /usr/bin/open -g "$app" --args "$@"; fi
exec /usr/bin/open -g "$app""#;
    Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .arg("skald-restart")
        .arg(std::process::id().to_string())
        .arg(app)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(|_| ())
}

/// Starts `program` at once with `args`, detached from this process; it waits for this one to end before it
/// starts.
#[cfg(not(target_os = "macos"))]
fn relaunch(program: &Path, args: &[OsString]) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    let mut command = Command::new(program);
    command
        .args(args)
        .env(RESTARTED, "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // DETACHED_PROCESS and CREATE_NEW_PROCESS_GROUP: no console, and no Ctrl+C meant for this one.
        command.creation_flags(0x0000_0008 | 0x0000_0200);
    }
    command.spawn().map(|_| ())
}

/// In a Skald started by the one before it: waits until that one has let go of the instance lock at `lock`,
/// for a minute at most.
pub(crate) fn wait_for_the_one_before(lock: &Path) {
    if std::env::var_os(RESTARTED).is_none() {
        return;
    }
    let until = Instant::now() + WAIT_AT_MOST;
    while Instant::now() < until {
        match files::lock(lock) {
            Err(LockError::Held) => std::thread::sleep(Duration::from_millis(100)),
            Ok(_) | Err(LockError::Failed(_)) => return,
        }
    }
}
