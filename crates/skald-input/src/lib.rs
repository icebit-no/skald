//! The hold-to-talk key, the hands-free chord and insertion: arming, cancelling and the watchdog, and
//! pasting the text where the cursor is.
//!
//! [`HoldListener`] reports [`HoldEvent`]s for the hold key and for the chord that starts and stops a
//! hands-free take, ⌃⌘X on macOS and Ctrl+Win+X on Windows; [`Inserter`] pastes a take's text and puts the
//! previous clipboard back. The rules of a hold live in [`HoldMachine`], free of any platform. A press
//! from outside the keyboard reaches the running listener through [`remote`]: on macOS and Windows it
//! starts and stops a hands-free take beside the keys. On Linux the desktop's key bindings report the hold
//! key and the hands-free chord that way, and the text goes in through Wayland's clipboard and a virtual
//! keyboard.
//!
//! Known limit: on macOS, ⌘V is sent as the key in V's place on a QWERTY keyboard, which the Norwegian
//! layout shares. On a layout that moves V, such as Dvorak, it is another shortcut. Windows sends Ctrl+V by
//! its virtual key, which every layout reads as Ctrl+V.

mod away;
mod hold;
// Its crate-private parts serve the macOS and Windows listener only.
#[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
mod hotkey;
#[cfg_attr(
    not(any(target_os = "macos", target_os = "linux", windows)),
    allow(dead_code)
)]
mod insert;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(target_os = "macos", windows))]
mod listener;
mod listening;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

pub use away::since_input;
pub use hold::{ARM_AFTER, HoldEvent, HoldMachine, KeySample, Remote, Taking, WATCHDOG_EVERY};
pub use hotkey::HoldKey;
#[cfg(any(target_os = "macos", windows))]
pub use insert::Inserter;
pub use insert::{InsertError, InsertOptions, Inserted};
#[cfg(target_os = "linux")]
pub use linux::access::{
    accessibility_granted, open_accessibility_settings, request_accessibility,
};
#[cfg(target_os = "linux")]
pub use linux::insert::Inserter;
#[cfg(target_os = "linux")]
pub use linux::listener::{HoldListener, remote};
#[cfg(any(target_os = "macos", windows))]
pub use listener::{HoldListener, remote};
pub use listening::{ListenerEvent, PressRefused, RemoteAnswer, Seen, Shortcuts, Tap, Unavailable};
#[cfg(target_os = "macos")]
pub use macos::access::{
    accessibility_granted, open_accessibility_settings, request_accessibility,
};
#[cfg(windows)]
pub use windows::access::{
    accessibility_granted, open_accessibility_settings, request_accessibility,
};

/// No hold listener runs on this system, so a press from outside the keyboard reaches nothing.
#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
pub fn remote(_remote: Remote, _tag: Option<u64>) -> Result<RemoteAnswer, PressRefused> {
    Err(PressRefused::NotListening)
}
