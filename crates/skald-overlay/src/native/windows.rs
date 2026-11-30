//! The overlay on Windows. GPUI's pop-up is a topmost tool window shown without activation; this adds the
//! rest: clicks go through it to the window below and never activate it, the screen is the one with the
//! window in front, the system's animation setting is read, and System's acrylic is cut to the pill's
//! shape.

use gpui_kit::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{
    DWMNCRP_DISABLED, DWMSBT_NONE, DWMWA_BORDER_COLOR, DWMWA_NCRENDERING_POLICY,
    DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{
    CreateRoundRectRgn, MONITOR_DEFAULTTONEAREST, MonitorFromWindow, SetWindowRgn,
};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW, SPI_GETCLIENTAREAANIMATION,
    SetWindowLongPtrW, SystemParametersInfoW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TRANSPARENT,
};

use super::PillFrame;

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

/// Cuts the window to the pill, so the acrylic behind it takes the capsule's shape. The window is given
/// in points; the region is in the display's pixels.
pub(crate) fn shape_material(window: &Window, pill: PillFrame) {
    let Some(hwnd) = hwnd(window) else {
        return;
    };
    // Safety: the window is GPUI's and alive while borrowed; once set, the region is the system's.
    unsafe {
        let scale = f64::from(GetDpiForWindow(hwnd).max(96)) / 96.0;
        let at = |value: f64| (value * scale).round() as i32;
        let region = CreateRoundRectRgn(
            at(pill.x),
            at(pill.y),
            at(pill.x + pill.width) + 1,
            at(pill.y + pill.height) + 1,
            at(pill.radius * 2.0),
            at(pill.radius * 2.0),
        );
        if !region.is_null() {
            SetWindowRgn(hwnd, region, 1);
        }
    }
}
