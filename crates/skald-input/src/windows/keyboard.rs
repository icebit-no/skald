//! What the keyboard holds down, and the paste keystroke.

use std::mem::size_of;

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC,
    MapVirtualKeyW, SendInput, VIRTUAL_KEY, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_RCONTROL,
    VK_RMENU, VK_RSHIFT, VK_RWIN, VK_V,
};

use handy_keys::Modifiers;

use crate::hold::KeySample;
use crate::hotkey::HoldKey;

const SHIFT: [VIRTUAL_KEY; 2] = [VK_LSHIFT, VK_RSHIFT];
const CONTROL: [VIRTUAL_KEY; 2] = [VK_LCONTROL, VK_RCONTROL];
const ALT: [VIRTUAL_KEY; 2] = [VK_LMENU, VK_RMENU];
const WINDOWS: [VIRTUAL_KEY; 2] = [VK_LWIN, VK_RWIN];

/// Every modifier, by side; fn is not one of them, since a laptop needs it to reach a function key.
const ALL_MODIFIERS: Modifiers = Modifiers::CMD_LEFT
    .union(Modifiers::CMD_RIGHT)
    .union(Modifiers::CTRL_LEFT)
    .union(Modifiers::CTRL_RIGHT)
    .union(Modifiers::SHIFT_LEFT)
    .union(Modifiers::SHIFT_RIGHT)
    .union(Modifiers::OPT_LEFT)
    .union(Modifiers::OPT_RIGHT);

/// The keyboard's state for the hold machine, read from the key events rather than `GetAsyncKeyState`.
///
/// `GetAsyncKeyState`, read while handy-keys' hook handles an event, does not match the event in hand: for
/// a modifier it lags a transition and reads the opposite state, and for a function key the hook holds back
/// from apps it never updates at all, so a press reads as up and a take never arms or ends. The events are
/// right either way, so `held` — the modifiers by side as the latest event had them — and `key_down` — a
/// function key's own events' word — decide it (D-80), as a function key is decided on macOS, which has no
/// hardware flag for one either.
pub(crate) fn sample(hold_key: HoldKey, held: Modifiers, key_down: bool) -> KeySample {
    // fn never reaches Windows; the keyboard handles it itself.
    if hold_key == HoldKey::Fn {
        return KeySample {
            hold_key_down: false,
            other_modifiers_down: false,
        };
    }
    let Some(hold) = hold_key.modifier() else {
        // A function key: its own events say whether it is down, and any modifier beside it is another key.
        return KeySample {
            hold_key_down: key_down,
            other_modifiers_down: held.intersects(ALL_MODIFIERS),
        };
    };
    // A modifier. AltGr is right Alt with a left Ctrl beside it, so that left Ctrl does not count as another
    // modifier while right Option is the hold key.
    let mut others = ALL_MODIFIERS.difference(hold);
    if hold_key == HoldKey::RightOption {
        others = others.difference(Modifiers::CTRL_LEFT);
    }
    KeySample {
        hold_key_down: held.contains(hold),
        other_modifiers_down: held.intersects(others),
    }
}

/// Whether Shift, Ctrl, Alt or the Windows key is down, on either side.
pub(crate) fn modifiers_down() -> bool {
    [SHIFT, CONTROL, ALT, WINDOWS]
        .iter()
        .flatten()
        .any(|key| is_down(*key))
}

fn is_down(key: VIRTUAL_KEY) -> bool {
    // Safety: takes any key code and only reads the key state.
    let state = unsafe { GetAsyncKeyState(i32::from(key)) };
    // The high bit says the key is down now; the low bit is about earlier presses.
    state < 0
}

/// Sends Ctrl+V to the focused window: left Ctrl down, V down and up, left Ctrl up, in one call so no
/// other input comes between them. Apps read the shortcut by its virtual key, so it is Ctrl+V on every
/// layout.
///
/// The system drops the keystrokes without saying so when the window runs with more rights than Skald,
/// so a true answer means only that they were sent.
pub(crate) fn send_paste() -> bool {
    let inputs = [
        key(VK_LCONTROL, false),
        key(VK_V, false),
        key(VK_V, true),
        key(VK_LCONTROL, true),
    ];
    // Safety: a valid array of keyboard inputs, with its length and the size of one input.
    let sent = unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            size_of::<INPUT>() as i32,
        )
    };
    sent as usize == inputs.len()
}

fn key(key: VIRTUAL_KEY, up: bool) -> INPUT {
    // Safety: maps a key code to its scan code; nothing is read or written through pointers.
    let scan = unsafe { MapVirtualKeyW(u32::from(key), MAPVK_VK_TO_VSC) };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                wScan: scan as u16,
                dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: KeySample = KeySample {
        hold_key_down: false,
        other_modifiers_down: false,
    };
    const ALONE: KeySample = KeySample {
        hold_key_down: true,
        other_modifiers_down: false,
    };
    const WITH_OTHERS: KeySample = KeySample {
        hold_key_down: true,
        other_modifiers_down: true,
    };

    #[test]
    fn a_modifier_is_down_by_the_event_s_own_side() {
        assert_eq!(
            sample(HoldKey::RightControl, Modifiers::CTRL_RIGHT, false),
            ALONE
        );
        assert_eq!(sample(HoldKey::RightControl, Modifiers::empty(), false), UP);
        // The release, read from the event, ends the take, whatever GetAsyncKeyState would have said.
        assert_eq!(
            sample(HoldKey::LeftShift, Modifiers::SHIFT_LEFT, false),
            ALONE
        );
        assert_eq!(sample(HoldKey::LeftShift, Modifiers::empty(), false), UP);
    }

    #[test]
    fn the_twin_on_the_other_side_is_another_modifier() {
        assert_eq!(
            sample(HoldKey::RightControl, Modifiers::CTRL_LEFT, false),
            KeySample {
                hold_key_down: false,
                other_modifiers_down: true,
            }
        );
        assert_eq!(
            sample(
                HoldKey::RightControl,
                Modifiers::CTRL_RIGHT.union(Modifiers::CTRL_LEFT),
                false,
            ),
            WITH_OTHERS,
        );
    }

    #[test]
    fn another_kind_of_modifier_held_with_it_counts() {
        assert_eq!(
            sample(
                HoldKey::RightControl,
                Modifiers::CTRL_RIGHT.union(Modifiers::SHIFT_LEFT),
                false,
            ),
            WITH_OTHERS,
        );
    }

    #[test]
    fn a_function_key_is_down_by_its_own_event_not_the_modifiers() {
        assert_eq!(
            sample(HoldKey::Function(8), Modifiers::empty(), true),
            ALONE
        );
        assert_eq!(sample(HoldKey::Function(8), Modifiers::empty(), false), UP);
        // fn held to reach it is not another modifier.
        assert_eq!(sample(HoldKey::Function(8), Modifiers::FN, true), ALONE);
        // another modifier held with it is.
        assert_eq!(
            sample(HoldKey::Function(8), Modifiers::SHIFT_RIGHT, true),
            WITH_OTHERS,
        );
    }

    #[test]
    fn fn_never_reaches_windows_and_reads_as_up() {
        assert_eq!(sample(HoldKey::Fn, Modifiers::FN, true), UP);
    }

    #[test]
    fn right_option_ignores_the_left_ctrl_that_altgr_sends() {
        assert_eq!(
            sample(
                HoldKey::RightOption,
                Modifiers::OPT_RIGHT.union(Modifiers::CTRL_LEFT),
                false,
            ),
            ALONE,
        );
        // A real right Ctrl held with it is still another modifier.
        assert_eq!(
            sample(
                HoldKey::RightOption,
                Modifiers::OPT_RIGHT.union(Modifiers::CTRL_RIGHT),
                false,
            ),
            WITH_OTHERS,
        );
    }
}
