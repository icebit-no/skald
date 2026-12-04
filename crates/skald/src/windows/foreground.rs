//! The foreground on Windows. Windows gives it to the process the user just started, not to a process already
//! running, and the one started may pass the right on. A second start of Skald does so before it asks the
//! running Skald to show its window (D-106).

use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};

/// Lets another process bring its window to the foreground once, as the running Skald does next.
pub(crate) fn allow_others() {
    // Safety: takes a process id, here any, and touches no memory of ours.
    unsafe { AllowSetForegroundWindow(ASFW_ANY) };
}
