//! When a check is due: a while after Skald starts, so it never delays the start, then a day after the one
//! before, and never while the switch is off. A check the user asks for by hand is not the schedule's to
//! allow, but counts as the day's (D-105).

use std::time::{Duration, SystemTime};

/// The first check waits this long after start.
pub const FIRST_AFTER: Duration = Duration::from_secs(30);

pub const EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// Counted by the wall clock, so a machine asleep through the day checks when it wakes. A clock set back past
/// the last check makes one due, so a wrong clock never stops the checks.
#[derive(Debug, Clone)]
pub struct Schedule {
    started: SystemTime,
    /// When the last check was asked, whatever came of it.
    last: Option<SystemTime>,
}

impl Schedule {
    pub fn new(started: SystemTime) -> Self {
        Self {
            started,
            last: None,
        }
    }

    /// Whether to check at `now`, with the daily check `on` or off: Om's one switch, «Oppdater Skald
    /// automatisk» where Skald updates itself and «Se etter nye versjoner» elsewhere (D-107).
    pub fn due(&self, now: SystemTime, on: bool) -> bool {
        let (since, wait) = match self.last {
            None => (self.started, FIRST_AFTER),
            Some(last) => (last, EVERY),
        };
        on && now
            .duration_since(since)
            .map_or(true, |passed| passed >= wait)
    }

    /// A check was asked at `at`, when due or by hand; the next is due a day later.
    pub fn checked(&mut self, at: SystemTime) {
        self.last = Some(at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: SystemTime = SystemTime::UNIX_EPOCH;

    fn at(seconds: u64) -> SystemTime {
        START + Duration::from_secs(seconds)
    }

    #[test]
    fn the_first_check_waits_a_little_after_start_then_one_a_day() {
        let mut schedule = Schedule::new(START);
        assert!(!schedule.due(at(0), true), "never at start");
        assert!(!schedule.due(at(29), true));
        assert!(schedule.due(at(30), true));
        schedule.checked(at(30));
        assert!(!schedule.due(at(31), true));
        assert!(!schedule.due(at(30 + 24 * 3600 - 1), true));
        assert!(schedule.due(at(30 + 24 * 3600), true));
        assert!(
            schedule.due(at(30 + 3 * 24 * 3600), true),
            "once on waking after days asleep"
        );
    }

    #[test]
    fn the_switch_turned_off_stops_every_check() {
        let mut schedule = Schedule::new(START);
        assert!(!schedule.due(at(30), false));
        assert!(!schedule.due(at(10 * 24 * 3600), false));
        schedule.checked(at(30));
        assert!(!schedule.due(at(10 * 24 * 3600), false));
        assert!(
            schedule.due(at(10 * 24 * 3600), true),
            "turned on again, a check that has waited a day is due at once"
        );
    }

    #[test]
    fn a_check_by_hand_counts_as_the_days_with_the_switch_on_or_off() {
        let mut schedule = Schedule::new(START);
        schedule.checked(at(10));
        assert!(
            !schedule.due(at(30), true),
            "asked by hand before the first, so the first waits a day"
        );
        assert!(schedule.due(at(10 + 24 * 3600), true));

        let mut schedule = Schedule::new(START);
        schedule.checked(at(30));
        schedule.checked(at(5 * 3600));
        assert!(
            !schedule.due(at(30 + 24 * 3600), true),
            "the day counts from the check by hand"
        );
        assert!(schedule.due(at(5 * 3600 + 24 * 3600), true));

        let mut off = Schedule::new(START);
        off.checked(at(100));
        assert!(
            !off.due(at(100 + 24 * 3600), false),
            "the switch still rules the daily check"
        );
        assert!(
            !off.due(at(200), true),
            "turned on right after a check by hand, it does not ask again"
        );
    }

    #[test]
    fn a_clock_set_back_makes_a_check_due() {
        let mut schedule = Schedule::new(at(1000));
        schedule.checked(at(1030));
        assert!(schedule.due(at(500), true));
    }
}
