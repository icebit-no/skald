//! What GPUI leaves to the platform: letting clicks through the window, finding the active screen,
//! reading whether the user asked for reduced motion, and giving the system's material the pill's shape,
//! on Wayland making the window a layer-shell surface, on Windows the acrylic, the accent colour and the
//! font of System's look there, and on macOS the Liquid Glass and the accent colour of System's look there.
//! macOS, Windows and Linux each have theirs; elsewhere these do nothing.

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

/// The system's accent colour, which System carves in on Windows (D-92) and macOS (D-93). Elsewhere System
/// has no look that takes it, and this is Windows' own blue.
#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) fn accent() -> crate::theme::Accent {
    crate::theme::Accent::default()
}

/// Whether the system has Liquid Glass, which System stands on on macOS 26 and later (D-93); never off
/// macOS.
#[cfg(not(target_os = "macos"))]
pub(crate) fn has_liquid_glass() -> bool {
    false
}

/// Puts Liquid Glass behind the pill; on macOS only (D-93).
#[cfg(not(target_os = "macos"))]
pub(crate) fn liquid_glass(_: &gpui_kit::Window, _pill: Option<PillFrame>) {}

/// The family System on Windows sets its words in: Segoe UI Variable Text, or Segoe UI where it is missing.
#[cfg(not(windows))]
pub(crate) fn system_family() -> &'static str {
    "Segoe UI"
}

/// Gives the window Windows' acrylic in its rounded corners; on Windows only (D-92).
#[cfg(not(windows))]
pub(crate) fn acrylic_frame(_: &gpui_kit::Window) {}

/// Fades the whole window, the acrylic or the glass with it; on Windows (D-92) and macOS (D-93) only.
#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) fn set_window_opacity(_: &gpui_kit::Window, _opacity: f32) {}

#[cfg(target_os = "linux")]
mod linux;

#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::Cell;
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};

    use block2::RcBlock;
    use gpui_kit::Window;
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, Bool};
    use objc2_app_kit::{
        NSAppearance, NSAppearanceName, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
        NSAutoresizingMaskOptions, NSBezierPath, NSColor, NSColorSpace, NSGlassEffectView,
        NSGlassEffectViewStyle, NSImage, NSScreen, NSView, NSVisualEffectView, NSWindow,
        NSWindowOrderingMode, NSWindowStyleMask, NSWorkspace,
    };
    use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use skald_core::color::Rgb;

    use super::PillFrame;
    use crate::theme::Accent;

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

    /// Makes the overlay's window borderless, for every theme. GPUI opens a window without a title bar as
    /// a titled one with its content under the bar, and AppKit draws a light hairline along the top of a
    /// titled window, which showed across the window's room above the pill. A borderless window draws
    /// nothing but what is drawn in it. It stays a non-activating panel, so it still never takes focus.
    pub(crate) fn no_window_frame(window: &Window, _see_through: bool) {
        let Some(window) = ns_window(window) else {
            return;
        };
        let borderless = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
        if window.styleMask() != borderless {
            window.setStyleMask(borderless);
        }
    }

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

    /// Whether AppKit has Liquid Glass, macOS 26's material: `NSGlassEffectView` exists from macOS 26 on.
    /// Its class is looked up when it is used, so asking on an older macOS is safe.
    pub(crate) fn has_liquid_glass() -> bool {
        static HAS: OnceLock<bool> = OnceLock::new();
        *HAS.get_or_init(|| AnyClass::get(c"NSGlassEffectView").is_some())
    }

    /// Puts a capsule of Liquid Glass behind the pill, in its frame, or takes it away with `None`. The
    /// glass is a view of its own under GPUI's, so the pill draws on it; AppKit gives it its rim and
    /// follows light and dark mode. Nothing happens without Liquid Glass.
    pub(crate) fn liquid_glass(window: &Window, pill: Option<PillFrame>) {
        if !has_liquid_glass() {
            return;
        }
        let Some(main_thread) = MainThreadMarker::new() else {
            return;
        };
        let Some(window) = ns_window(window) else {
            return;
        };
        let Some(content) = window.contentView() else {
            return;
        };
        let glass = content
            .subviews()
            .iter()
            .find_map(|view| view.downcast::<NSGlassEffectView>().ok());
        let Some(pill) = pill else {
            if let Some(glass) = glass {
                glass.removeFromSuperview();
            }
            return;
        };
        let glass = glass.unwrap_or_else(|| {
            let glass = NSGlassEffectView::new(main_thread);
            // Under GPUI's own view, which draws the pill over it.
            content.addSubview_positioned_relativeTo(&glass, NSWindowOrderingMode::Below, None);
            glass
        });
        // AppKit's y runs up from the bottom of the window.
        let height = content.frame().size.height;
        glass.setAutoresizingMask(NSAutoresizingMaskOptions::empty());
        glass.setFrame(NSRect::new(
            NSPoint::new(pill.x, height - pill.y - pill.height),
            NSSize::new(pill.width, pill.height),
        ));
        glass.setCornerRadius(pill.radius);
        // The regular glass, which keeps the words readable over whatever is behind; the clear one lets
        // so much through that white words are lost on a light window.
        glass.setStyle(NSGlassEffectViewStyle::Regular);
    }

    /// How long the accent colour last read is taken as current.
    const ACCENT_FOR: Duration = Duration::from_secs(1);

    /// The system's accent colour, `controlAccentColor`, as dark and light mode draw it, read again once a
    /// second at most, so a pill on screen and the settings window follow a change while Skald runs.
    pub(crate) fn accent() -> Accent {
        static READ: Mutex<Option<(Instant, Accent)>> = Mutex::new(None);
        let mut read = READ.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        match *read {
            Some((at, accent)) if at.elapsed() < ACCENT_FOR => accent,
            _ => {
                let accent = read_accent().unwrap_or(Accent::MACOS_BLUE);
                *read = Some((Instant::now(), accent));
                accent
            }
        }
    }

    fn read_accent() -> Option<Accent> {
        let accent = NSColor::controlAccentColor();
        // SAFETY: AppKit's appearance names, constant strings that live as long as the program.
        let (dark, light) = unsafe { (NSAppearanceNameDarkAqua, NSAppearanceNameAqua) };
        Some(Accent {
            on_dark: resolved(&accent, dark)?,
            on_light: resolved(&accent, light)?,
        })
    }

    /// A dynamic colour as it is drawn in the named appearance, in sRGB.
    fn resolved(color: &NSColor, appearance: &NSAppearanceName) -> Option<Rgb> {
        let appearance = NSAppearance::appearanceNamed(appearance)?;
        let rgb = Cell::new(None);
        let resolve = RcBlock::new(|| {
            let srgb = color.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace());
            rgb.set(srgb.map(|srgb| {
                let channel = |value: f64| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
                Rgb::new(
                    channel(srgb.redComponent()),
                    channel(srgb.greenComponent()),
                    channel(srgb.blueComponent()),
                )
            }));
        });
        appearance.performAsCurrentDrawingAppearance(&resolve);
        rgb.get()
    }

    /// Fades the whole window, the glass behind the pill with what GPUI draws: GPUI's opacity reaches
    /// only its own view.
    pub(crate) fn set_window_opacity(window: &Window, opacity: f32) {
        if let Some(window) = ns_window(window) {
            window.setAlphaValue(f64::from(opacity.clamp(0.0, 1.0)));
        }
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
