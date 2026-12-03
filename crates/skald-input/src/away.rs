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

#[cfg(windows)]
pub fn since_input() -> Option<Duration> {
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut last = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: a LASTINPUTINFO with its size set, as the call requires.
    if unsafe { GetLastInputInfo(&mut last) } == 0 {
        return None;
    }
    // SAFETY: no arguments. Both count milliseconds since the system started, in 32 bits that wrap after
    // 49.7 days, so the difference is taken with the wrap.
    let now = unsafe { GetTickCount() };
    Some(Duration::from_millis(now.wrapping_sub(last.dwTime).into()))
}

/// On Wayland from ext-idle-notify; `None` on a compositor without it, which gets no idle restart (D-99).
#[cfg(target_os = "linux")]
pub fn since_input() -> Option<Duration> {
    crate::linux::idle::since_input()
}

#[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
pub fn since_input() -> Option<Duration> {
    None
}

#[cfg(all(test, any(target_os = "macos", windows)))]
mod tests {
    use super::*;

    #[test]
    fn the_system_tells_how_long_since_the_last_input() {
        assert!(since_input().is_some());
    }
}
