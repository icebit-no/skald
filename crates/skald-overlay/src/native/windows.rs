//! The overlay on Windows. GPUI's pop-up is a topmost tool window shown without activation; this adds the
//! rest: clicks go through it to the window below and never activate it, the screen is the one with the
//! window in front, the system's animation setting is read, and System's look on Windows gets its acrylic
//! in rounded corners, fades with the pill, and takes the accent colour and Segoe UI Variable (D-91).

use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use gpui_kit::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use skald_core::color::Rgb;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{
    DWMNCRP_DISABLED, DWMNCRP_ENABLED, DWMSBT_NONE, DWMWA_BORDER_COLOR, DWMWA_NCRENDERING_POLICY,
    DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND,
    DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RegGetValueW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW, LWA_ALPHA, SPI_GETCLIENTAREAANIMATION,
    SetLayeredWindowAttributes, SetWindowLongPtrW, SystemParametersInfoW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TRANSPARENT,
};

use super::PillFrame;
use crate::theme::Accent;

fn hwnd(window: &Window) -> Option<HWND> {
    // GPUI's own `window_handle` names the window in GPUI; this one is the platform's.
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return None;
    };
    Some(win32.hwnd.get() as HWND)
}

/// Windows passes a click through a window only when it is layered as well as transparent to the mouse.
/// GPUI draws the window through DirectComposition rather than into a bitmap Windows keeps for it, so the
/// layered style decides only where clicks go: no opacity is set, which would have Windows draw a layered
/// bitmap the window does not have. Electron makes its windows ignore the mouse the same way.
pub(crate) fn let_clicks_through(window: &Window) {
    let Some(hwnd) = hwnd(window) else {
        return;
    };
    // Safety: the window is GPUI's and alive while borrowed; only its extended style changes.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let through = (WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) as isize;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | through);
    }
}

/// Takes the window's frame off, and for a see-through theme its system backdrop with it. Windows 11 gives
/// every top-level window a hairline border and rounded corners, and where a theme leaves the window's
/// rectangle whole — the painted themes, rather than the System theme that cuts the window down to the
/// pill with `shape_material` — it also washes the rectangle with the Mica backdrop and lights a line
/// along its top edge. The overlay's window is a see-through rectangle with the pill in the middle and
/// room for its shadow all round, so each of these shows out around the pill. So the border is drawn in
/// no colour and the corners kept square for every theme, and for a `see_through` theme the system
/// backdrop is turned off, which takes the wash and the top line with it, and DWM's drawing of the
/// non-client area is turned off as well (D-81). The attributes are reasserted whenever the window is
/// dressed.
pub(crate) fn no_window_frame(window: &Window, see_through: bool) {
    let Some(hwnd) = hwnd(window) else {
        return;
    };
    // DWM reads 0xFFFFFFFE as «no colour», so the border is not drawn.
    set_attribute(hwnd, DWMWA_BORDER_COLOR, &0xFFFF_FFFEu32);
    set_attribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_DONOTROUND);
    if see_through {
        set_attribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, &DWMSBT_NONE);
        set_attribute(hwnd, DWMWA_NCRENDERING_POLICY, &DWMNCRP_DISABLED);
    }
}

/// Gives System's window on Windows its frame (D-91). The window is the pill's own size and GPUI blurs
/// what is behind it with the accent policy's acrylic, which fills the window's rectangle. Asking DWM to
/// round the window's corners rounds that acrylic with them, to the 8 px of a Windows 11 flyout, which
/// cutting the window with a region never did (D-90). The border is drawn in no colour, since the pill
/// draws its own hairline stroke with the alpha DWM's opaque border colour cannot have, and the system
/// backdrop stays off: on GPUI's pop-up it drew only a flat colour.
pub(crate) fn acrylic_frame(window: &Window) {
    let Some(hwnd) = hwnd(window) else {
        return;
    };
    set_attribute(hwnd, DWMWA_NCRENDERING_POLICY, &DWMNCRP_ENABLED);
    set_attribute(hwnd, DWMWA_BORDER_COLOR, &0xFFFF_FFFEu32);
    set_attribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_ROUND);
    set_attribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, &DWMSBT_NONE);
}

/// Fades the whole window with the pill, the acrylic behind it as well as what GPUI draws, through the
/// layered style `let_clicks_through` gives the window: the acrylic is the window's, so GPUI's own opacity
/// cannot reach it.
pub(crate) fn set_window_opacity(window: &Window, opacity: f32) {
    let Some(hwnd) = hwnd(window) else {
        return;
    };
    let alpha = (opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
    // Safety: the window is GPUI's, alive while borrowed, and layered; only its opacity changes.
    unsafe {
        SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
    }
}

/// How long the accent colour last read is taken as current.
const ACCENT_FOR: Duration = Duration::from_secs(1);

/// The system's accent colour as Windows shades it, read again once a second at most, so a pill on screen
/// and the settings window follow a change while Skald runs.
pub(crate) fn accent() -> Accent {
    static READ: Mutex<Option<(Instant, Accent)>> = Mutex::new(None);
    let mut read = READ.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    match *read {
        Some((at, accent)) if at.elapsed() < ACCENT_FOR => accent,
        _ => {
            let accent = read_accent().unwrap_or_default();
            *read = Some((Instant::now(), accent));
            accent
        }
    }
}

/// The accent's shades from `AccentPalette`, the eight colours Windows derives from the accent and
/// `UISettings` hands out: Light 3, Light 2, Light 1, the accent, Dark 1, Dark 2, Dark 3 and one unused, each
/// four bytes, red first.
fn read_accent() -> Option<Accent> {
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent");
    let value = wide("AccentPalette");
    let mut palette = [0u8; 32];
    let mut size = palette.len() as u32;
    // Safety: NUL-terminated names and an out buffer of the size given.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_BINARY,
            null_mut(),
            palette.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if read != 0 || size < 20 {
        return None;
    }
    let shade = |index: usize| {
        Rgb::new(
            palette[index * 4],
            palette[index * 4 + 1],
            palette[index * 4 + 2],
        )
    };
    Some(Accent {
        on_dark: shade(1),
        on_light: shade(4),
    })
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// Segoe UI Variable Text, Windows 11's interface font, where it is installed, else Segoe UI.
pub(crate) fn system_family() -> &'static str {
    static FAMILY: OnceLock<&'static str> = OnceLock::new();
    FAMILY.get_or_init(|| {
        let fonts = std::env::var_os("WINDIR")
            .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
            .join("Fonts");
        if fonts.join("SegUIVar.ttf").exists() {
            "Segoe UI Variable Text"
        } else {
            "Segoe UI"
        }
    })
}

/// Sets one DWM window attribute from a value, passing its address and length in bytes as the call wants.
/// The window must be live, as it is here: its handle was just taken.
fn set_attribute<T>(hwnd: HWND, attribute: i32, value: &T) {
    // Safety: the handle is a live window's, and each attribute set here takes a value of this type and
    // size; the call copies the value and keeps no pointer.
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            attribute as u32,
            (value as *const T).cast(),
            size_of::<T>() as u32,
        );
    }
}

/// The screen with the window in front, where the text will land. GPUI names a screen on Windows by its
/// monitor handle.
pub(crate) fn active_display() -> Option<u64> {
    // Safety: takes nothing, or a window handle the system just gave, and only reads.
    unsafe {
        let front = GetForegroundWindow();
        if front.is_null() {
            return None;
        }
        let monitor = MonitorFromWindow(front, MONITOR_DEFAULTTONEAREST);
        (!monitor.is_null()).then_some(monitor as u64)
    }
}

/// «Animation effects» turned off in Windows' accessibility settings.
pub(crate) fn prefers_reduced_motion() -> bool {
    let mut animates = 1i32;
    // Safety: the call writes one BOOL into the value given.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut animates as *mut i32).cast(),
            0,
        )
    };
    read != 0 && animates == 0
}

/// Nothing to cut on Windows: Rund draws its material as a flat capsule on a see-through window (D-90), so
/// the pill's own drawing gives the shape. Windows' acrylic ignores the window region, so cutting the window
/// never shaped it anyway. macOS masks its material view here instead.
pub(crate) fn shape_material(_window: &Window, _pill: PillFrame) {}
