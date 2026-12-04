//! Who started Skald, which decides what it shows as it starts (D-106). The user who starts it sees the settings
//! window; the system that starts it at login, and Skald restarting itself while nobody uses it, leave only the
//! item in the menu bar or the notification area. A start that cannot be told is the user's, so the user is
//! never left wondering whether Skald started.
//!
//! The system's start is told by an argument Skald writes into what starts it at login: `--login` in the Run
//! entry on Windows and in the autostart entry on Linux. A Mac's login item takes no arguments; there the launch
//! event's mark tells it (`login::launched_as_login_item`). Skald's own restart into an update gives the new
//! build `--updated` when the user asked for it and `--restarted` when it restarted by itself.

use std::ffi::OsString;

/// How this Skald came to start.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Started {
    /// The user opened it: the Start menu, a shortcut, Finder, Spotlight, a launcher, a terminal. Also any
    /// start that cannot be told.
    #[default]
    ByUser,
    /// The system started it at login.
    AtLogin,
    /// Skald restarted itself into a downloaded update while nobody used it (D-99).
    ByItself,
    /// Skald restarted into a downloaded update because the user asked, with «Start på nytt».
    ToUpdate,
}

/// What a start shows besides the item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shows {
    Nothing,
    /// The settings window on Generelt.
    Settings,
    /// The settings window on Om, so the user sees the version Skald restarted into.
    About,
}

impl Started {
    const ALL: [Started; 4] = [
        Started::ByUser,
        Started::AtLogin,
        Started::ByItself,
        Started::ToUpdate,
    ];

    /// The argument that says how Skald was started; the user's start has none.
    pub(crate) fn argument(self) -> Option<&'static str> {
        match self {
            Started::ByUser => None,
            Started::AtLogin => Some(LOGIN),
            Started::ByItself => Some("--restarted"),
            Started::ToUpdate => Some("--updated"),
        }
    }

    /// The start an argument names, if it names one.
    pub(crate) fn from_argument(argument: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|started| started.argument() == Some(argument))
    }

    pub(crate) fn shows(self) -> Shows {
        match self {
            Started::ByUser => Shows::Settings,
            Started::AtLogin | Started::ByItself => Shows::Nothing,
            Started::ToUpdate => Shows::About,
        }
    }
}

/// The argument the Run entry and the autostart entry give Skald, so it knows the system started it.
pub(crate) const LOGIN: &str = "--login";

/// The options that take the argument after them, which is a path and never a start's argument.
const TAKE_A_PATH: [&str; 3] = ["--dir", "--model", "--vad"];

/// The arguments a restart gives the new build: this one's own, without how this one was started and without the
/// process serial number macOS may add, and then how the new one is started.
pub(crate) fn restart_arguments(
    args: impl IntoIterator<Item = OsString>,
    started: Started,
) -> Vec<OsString> {
    let mut kept = Vec::new();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let text = arg.to_str();
        if text.is_some_and(|text| TAKE_A_PATH.contains(&text)) {
            kept.push(arg);
            kept.extend(args.next());
            continue;
        }
        let said = text.is_some_and(|text| {
            Started::from_argument(text).is_some() || text.starts_with("-psn_")
        });
        if !said {
            kept.push(arg);
        }
    }
    kept.extend(started.argument().map(OsString::from));
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }

    #[test]
    fn only_the_user_s_start_and_the_restart_they_asked_for_show_a_window() {
        assert_eq!(Started::default(), Started::ByUser, "a start not told");
        assert_eq!(Started::ByUser.shows(), Shows::Settings);
        assert_eq!(Started::AtLogin.shows(), Shows::Nothing);
        assert_eq!(Started::ByItself.shows(), Shows::Nothing);
        assert_eq!(Started::ToUpdate.shows(), Shows::About);
    }

    #[test]
    fn each_start_but_the_user_s_has_an_argument_that_names_it_again() {
        assert_eq!(Started::ByUser.argument(), None);
        assert_eq!(Started::AtLogin.argument(), Some("--login"));
        for started in Started::ALL {
            if let Some(argument) = started.argument() {
                assert_eq!(Started::from_argument(argument), Some(started));
            }
        }
        assert_eq!(Started::from_argument("--terminal"), None);
    }

    #[test]
    fn a_restart_keeps_the_options_and_says_anew_how_the_new_build_starts() {
        assert_eq!(
            restart_arguments(arguments(&[]), Started::ToUpdate),
            arguments(&["--updated"])
        );
        assert_eq!(
            restart_arguments(
                arguments(&["--dir", "/tmp/s", "--login", "-v"]),
                Started::ByItself
            ),
            arguments(&["--dir", "/tmp/s", "-v", "--restarted"]),
            "a login start restarted by itself stays quiet, and says why"
        );
        assert_eq!(
            restart_arguments(arguments(&["--restarted", "-psn_0_42"]), Started::ByUser),
            arguments(&[]),
            "the user's start has no argument"
        );
        assert_eq!(
            restart_arguments(arguments(&["--updated", "--verbose"]), Started::AtLogin),
            arguments(&["--verbose", "--login"])
        );
        assert_eq!(
            restart_arguments(
                arguments(&["--dir", "--login", "--model"]),
                Started::ToUpdate
            ),
            arguments(&["--dir", "--login", "--model", "--updated"]),
            "a folder that happens to be named as an argument stays the folder"
        );
    }
}
