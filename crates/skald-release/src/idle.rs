//! When Skald may restart by itself into a downloaded update (D-99): only when nobody would notice, so not
//! while a take runs or the user works in one of Skald's windows, and not while the user is at the machine.

use std::time::Duration;

/// How long since the last take, whether held, hands-free, or started by `skald start` or `skald toggle`.
pub const NO_TAKE_FOR: Duration = Duration::from_secs(30 * 60);
/// How long the machine has had no keyboard or mouse input, as the system reports it.
pub const NO_INPUT_FOR: Duration = Duration::from_secs(10 * 60);

/// What the app knows of the moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    /// A take is recording, or its text is not yet inserted.
    pub taking: bool,
    /// Since the last take ended, or since Skald started if none has run.
    pub since_take: Duration,
    /// Since the last keyboard or mouse input; `None` where the system cannot tell, which never counts as
    /// away.
    pub since_input: Option<Duration>,
    /// The settings window or the first-run window is open.
    pub window_open: bool,
    /// A model is downloading or loading.
    pub model_busy: bool,
}

/// Whether a restart now would disturb no one. The overlay shows only during a take and just after it, so
/// half an hour without a take means it is not showing.
pub fn quiet(moment: &Moment) -> bool {
    !moment.taking
        && moment.since_take >= NO_TAKE_FOR
        && moment.since_input.is_some_and(|away| away >= NO_INPUT_FOR)
        && !moment.window_open
        && !moment.model_busy
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiet_moment() -> Moment {
        Moment {
            taking: false,
            since_take: NO_TAKE_FOR,
            since_input: Some(NO_INPUT_FOR),
            window_open: false,
            model_busy: false,
        }
    }

    #[test]
    fn half_an_hour_without_a_take_and_ten_minutes_away_is_quiet() {
        assert!(quiet(&quiet_moment()));
        assert!(quiet(&Moment {
            since_take: Duration::from_secs(5 * 60 * 60),
            since_input: Some(Duration::from_secs(60 * 60)),
            ..quiet_moment()
        }));
    }

    #[test]
    fn anything_the_user_could_notice_holds_the_restart_back() {
        let not = |moment: Moment| assert!(!quiet(&moment), "{moment:?}");
        not(Moment {
            taking: true,
            ..quiet_moment()
        });
        not(Moment {
            since_take: NO_TAKE_FOR - Duration::from_secs(1),
            ..quiet_moment()
        });
        not(Moment {
            since_input: Some(NO_INPUT_FOR - Duration::from_secs(1)),
            ..quiet_moment()
        });
        not(Moment {
            since_input: None,
            ..quiet_moment()
        });
        not(Moment {
            window_open: true,
            ..quiet_moment()
        });
        not(Moment {
            model_busy: true,
            ..quiet_moment()
        });
    }
}
