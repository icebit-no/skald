//! What GPUI leaves to the platform: letting clicks through the window, finding the active screen,
//! reading whether the user asked for reduced motion, and giving the system's material the pill's shape,
//! on Wayland making the window a layer-shell surface, and on Windows the acrylic, the accent colour and
//! the font of System's look there. macOS, Windows and Linux each have theirs; elsewhere these do nothing.

/// The pill's rectangle inside its window, in points from the window's top left, and its corner radius.
#[derive(Clone, Copy, Debug)]
// Only macOS reads these, to size and mask its material view; elsewhere (Windows since D-90) the frame is
// passed but its fields are not read.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) struct PillFrame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub radius: f64,
}

#[cfg(target_os = "macos")]
pub(crate) use macos::*;

#[cfg(target_os = "linux")]
pub(crate) use linux::*;

#[cfg(windows)]
pub(crate) use windows::*;

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
pub(crate) use elsewhere::*;

/// The overlay's kind of window: a pop-up here. Only a Wayland compositor takes it as a layer surface.
#[cfg(not(target_os = "linux"))]
pub(crate) fn window_kind(_bottom: f32) -> gpui_kit::WindowKind {
    gpui_kit::WindowKind::PopUp
}

/// The window manager's corner rounding, which System's desktop look takes: Hyprland's, on Linux. Elsewhere
/// there is no desktop look yet (D-87), and corners are square.
#[cfg(not(target_os = "linux"))]
pub(crate) fn rounding() -> u16 {
    0
}

/// Asks the window manager for its rounding again; on Linux only.
#[cfg(not(target_os = "linux"))]
pub(crate) fn reread_rounding() {}

/// The family the system sets monospace text in: fontconfig's `monospace`, on Linux.
#[cfg(not(target_os = "linux"))]
pub(crate) fn monospace_family() -> &'static str {
    "monospace"
}

/// The system's accent colour, which System carves in on Windows (D-91). Elsewhere System has no Windows
/// look, and this is Windows' own blue.
#[cfg(not(windows))]
pub(crate) fn accent() -> crate::theme::Accent {
    crate::theme::Accent::default()
}

/// The family System on Windows sets its words in: Segoe UI Variable Text, or Segoe UI where it is missing.
#[cfg(not(windows))]
pub(crate) fn system_family() -> &'static str {
    "Segoe UI"
}

/// Gives the window Windows' acrylic in its rounded corners; on Windows only (D-91).
#[cfg(not(windows))]
pub(crate) fn acrylic_frame(_: &gpui_kit::Window) {}

/// Fades the whole window, the acrylic with it; on Windows only (D-91).
#[cfg(not(windows))]
pub(crate) fn set_window_opacity(_: &gpui_kit::Window, _opacity: f32) {}

#[cfg(target_os = "linux")]
mod linux;

#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
mod macos {
    use block2::RcBlock;
    use gpui_kit::Window;
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2::runtime::Bool;
    use objc2_app_kit::{
        NSAutoresizingMaskOptions, NSBezierPath, NSColor, NSImage, NSScreen, NSView,
        NSVisualEffectView, NSWindow, NSWorkspace,
    };
    use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    use super::PillFrame;

    fn ns_window(window: &Window) -> Option<Retained<NSWindow>> {
        // GPUI's own `window_handle` names the window in GPUI; this one is the platform's.
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
            return None;
        };
        // SAFETY: GPUI's AppKit handle points at the live content view of this window, on the main
        // thread, for as long as the window is borrowed.
        let view: &NSView = unsafe { appkit.ns_view.cast::<NSView>().as_ref() };
        view.window()
    }

    /// Mouse events go to whatever is under the pill, and AppKit draws no shadow of its own: the pill's
    /// shadow is drawn with it.
    pub(crate) fn let_clicks_through(window: &Window) {
        if let Some(window) = ns_window(window) {
            window.setIgnoresMouseEvents(true);
            window.setHasShadow(false);
        }
    }

    /// The pop-up panel carries no frame or backdrop of its own, so there is nothing to take off.
    pub(crate) fn no_window_frame(_: &Window, _see_through: bool) {}

    /// The screen with the window that has keyboard focus, where the text will land.
    pub(crate) fn active_display() -> Option<u64> {
        let main_thread = MainThreadMarker::new()?;
        let screen = NSScreen::mainScreen(main_thread)?;
        let number = screen
            .deviceDescription()
            .objectForKey(&NSString::from_str("NSScreenNumber"))?
            .downcast::<NSNumber>()
            .ok()?;
        Some(u64::from(number.unsignedIntValue()))
    }

    pub(crate) fn prefers_reduced_motion() -> bool {
        NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
    }

    /// The blurred background fills the whole window, a rectangle around the pill and its shadow. This
    /// sizes its visual effect view to the pill and masks it to the pill's rounded shape.
    pub(crate) fn shape_material(window: &Window, pill: PillFrame) {
        let Some(window) = ns_window(window) else {
            return;
        };
        let Some(content) = window.contentView() else {
            return;
        };
        let height = content.frame().size.height;
        for view in content.subviews().iter() {
            let Some(material) = view.downcast_ref::<NSVisualEffectView>() else {
                continue;
            };
            // AppKit's y runs up from the bottom of the window.
            let frame = NSRect::new(
                NSPoint::new(pill.x, height - pill.y - pill.height),
                NSSize::new(pill.width, pill.height),
            );
            material.setAutoresizingMask(NSAutoresizingMaskOptions::empty());
            material.setFrame(frame);
            material.setMaskImage(Some(&rounded_mask(pill)));
        }
    }

    fn rounded_mask(pill: PillFrame) -> Retained<NSImage> {
        let radius = pill.radius;
        let draw = RcBlock::new(move |rect: NSRect| -> Bool {
            NSColor::blackColor().setFill();
            NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, radius, radius).fill();
            Bool::YES
        });
        NSImage::imageWithSize_flipped_drawingHandler(
            NSSize::new(pill.width, pill.height),
            false,
            &draw,
        )
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
mod elsewhere {
    use gpui_kit::Window;

    use super::PillFrame;

    pub(crate) fn let_clicks_through(_: &Window) {}

    pub(crate) fn no_window_frame(_: &Window, _see_through: bool) {}

    pub(crate) fn active_display() -> Option<u64> {
        None
    }

    pub(crate) fn prefers_reduced_motion() -> bool {
        false
    }

    pub(crate) fn shape_material(_: &Window, _: PillFrame) {}
}
