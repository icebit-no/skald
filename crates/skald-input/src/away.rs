//! How long the machine has had no keyboard or mouse input, which decides whether Skald may restart by itself
//! into a downloaded update (D-99).

use std::time::Duration;

/// Since the last keyboard or mouse input to the machine, as the system reports it; `None` where this
/// system's part cannot tell.
#[cfg(target_os = "macos")]
pub fn since_input() -> Option<Duration> {
    use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};
    // kCGAnyInputEventType: the newest event of any kind, from the user's session.
    let any = CGEventType(u32::MAX);
    let seconds = CGEventSource::seconds_since_last_event_type(
        CGEventSourceStateID::CombinedSessionState,
        any,
    );
    (seconds.is_finite() && seconds >= 0.0).then(|| Duration::from_secs_f64(seconds))
}

#[cfg(not(target_os = "macos"))]
pub fn since_input() -> Option<Duration> {
    None
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn the_mac_tells_how_long_since_the_last_input() {
        assert!(since_input().is_some());
    }
}
