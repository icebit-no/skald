//! `skald.com`: the console program beside `skald.exe` on Windows (D-110). `skald.exe` is a windowed program, so
//! no console opens beside the app; but PowerShell and cmd start a windowed program without waiting for it and
//! without its output or exit code unless a pipe is read. A command typed as `skald …` finds `skald.com` first,
//! as PATHEXT puts `.COM` before `.EXE`, and this program runs `skald.exe` with the same arguments and standard
//! handles, waits for it and ends with its exit code. Started as the app, with no command, it does not wait, so
//! the terminal is not held while Skald runs.
//!
//! On macOS and Linux there is one binary, and this one does nothing.

#[cfg(windows)]
fn main() {
    use std::ffi::OsString;
    use std::process::Command;

    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let exe = match std::env::current_exe() {
        Ok(path) => path.with_file_name("skald.exe"),
        Err(error) => {
            eprintln!("Finner ikke ut hvor skald.com ligger: {error}");
            std::process::exit(1);
        }
    };
    // Ctrl-C goes to every process on the console. skald.exe handles it, or the system ends it, and this
    // process ends with whatever skald.exe ends with.
    // Safety: no handler, and TRUE, has the process ignore Ctrl-C; it touches nothing else.
    unsafe { windows_sys::Win32::System::Console::SetConsoleCtrlHandler(None, 1) };
    let mut child = match Command::new(&exe).args(&args).spawn() {
        Ok(child) => child,
        Err(error) => {
            eprintln!("Kan ikke starte {}: {error}", exe.display());
            std::process::exit(1);
        }
    };
    if starts_the_app(&args) {
        return;
    }
    match child.wait() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(error) => {
            eprintln!("Mistet {}: {error}", exe.display());
            std::process::exit(1);
        }
    }
}

#[cfg(not(windows))]
fn main() {}

/// Whether skald.exe, given these arguments, starts the app with its windows: no command, no `--terminal`, no
/// help and no version. It reads them as `skald`'s own `cli::parse` does, as far as telling the app apart; an
/// argument it reads wrong only makes this process wait, or not, and changes nothing skald.exe does.
#[cfg_attr(not(windows), allow(dead_code))]
fn starts_the_app(args: &[std::ffi::OsString]) -> bool {
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--dir" | "--model" | "--vad") => {
                args.next();
            }
            Some("--terminal" | "-h" | "--help" | "-V" | "--version") => return false,
            Some(flag) if flag.starts_with('-') => {}
            _ => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::starts_the_app;

    fn app(args: &[&str]) -> bool {
        starts_the_app(&args.iter().map(Into::into).collect::<Vec<_>>())
    }

    #[test]
    fn the_app_is_told_from_a_command() {
        assert!(app(&[]));
        assert!(app(&["--verbose"]));
        assert!(app(&["--login"]));
        assert!(app(&["--dir", "C:\\s", "--model", "m.gguf"]));
        assert!(!app(&["--terminal"]));
        assert!(!app(&["--version"]));
        assert!(!app(&["-h"]));
        assert!(!app(&["skill", "install"]));
        assert!(!app(&["--json", "last"]));
        assert!(!app(&["--dir", "C:\\s", "status"]));
        // The folder after --dir is its value, not a command.
        assert!(app(&["--dir", "status"]));
    }
}
