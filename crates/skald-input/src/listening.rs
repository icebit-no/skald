//! What a hold listener reports, whichever way it learns of the hold key.

use std::fmt;

use crate::hold::{HoldEvent, KeySample, Taking};
use crate::hotkey::HoldKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListenerEvent {
    /// The hold key is listened for.
    Ready,
    /// The hold key is not listened for, and why. The listener keeps trying and reports
    /// [`ListenerEvent::Ready`] once it can listen again.
    Unavailable(Unavailable),
    Hold(HoldEvent),
    /// What a remote press given a tag made of the hold, so the caller can follow the take it started or
    /// stopped.
    Remote {
        event: HoldEvent,
        tag: u64,
    },
    /// What the listener saw on the way to a hold, so a log can show where a press that started no take
    /// was lost.
    Seen(Seen),
    /// The key pressed to choose the hold key, after [`HoldListener::capture`](crate::HoldListener::capture);
    /// none when Esc gave up, or where the desktop holds the key and there is none to press.
    Captured(Option<HoldKey>),
    /// What came of registering the hold key and the hands-free chord with the GlobalShortcuts portal, on
    /// Linux; reported once, a moment after the first listener starts.
    Shortcuts(Shortcuts),
}

/// What came of registering the shortcuts `hold` and `hands-free` with the GlobalShortcuts portal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shortcuts {
    /// The portal holds both, under Skald's name (`app.icebit.skald:hold`) when `named`, or under none
    /// (`:hold`) where a portal older than xdg-desktop-portal 1.21 would not take the name and needs none.
    Registered { named: bool },
    /// The desktop has no GlobalShortcuts portal, and why; its key bindings are the way in.
    NoPortal(String),
    /// The portal is there but turned the shortcuts down, and why. `unnamed` is why it would not take
    /// Skald's name, when it would not; `desktop_entry` is whether `app.icebit.skald.desktop`, which the
    /// portal knows Skald by, is where it looks.
    Refused {
        reason: String,
        unnamed: Option<String>,
        desktop_entry: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seen {
    /// The first key event since the listener started listening: the key's or modifier's name, and
    /// whether it went down.
    FirstKey { key: String, down: bool },
    /// An event said the hold key went down or up; `sample` is the hold key and the other modifiers as
    /// read then, from the hardware's modifier flags and the side the events give, which decides it.
    HoldKey { down: bool, sample: KeySample },
    /// The system's record of this process's event taps, a moment after the listener started listening,
    /// and whether the system lets this process listen to the keyboard.
    Taps {
        taps: Vec<Tap>,
        keyboard_allowed: bool,
    },
}

/// One event tap as the system records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tap {
    pub enabled: bool,
    /// Only listens, rather than being able to hold an event back.
    pub listen_only: bool,
    /// The longest an event has waited on the tap, in microseconds.
    pub max_latency_us: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unavailable {
    /// macOS Accessibility is not granted, or was revoked.
    NoAccessibility,
    /// The key listener could not start or stopped, for the reason given.
    ListenerFailed(String),
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unavailable::NoAccessibility => f.write_str("Accessibility is not granted"),
            Unavailable::ListenerFailed(reason) => write!(f, "the key listener failed: {reason}"),
        }
    }
}

/// What a remote press did to the hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteAnswer {
    /// The press changed the hold, rather than finding it as the press asks.
    pub changed: bool,
    /// The take once the press is carried out.
    pub taking: Taking,
}

/// Why a remote press, or a key binding's, reached no listener.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressRefused {
    NotListening,
}

impl fmt::Display for PressRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PressRefused::NotListening => "no hold listener runs",
        })
    }
}

impl std::error::Error for PressRefused {}
