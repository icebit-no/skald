//! The overlay the app drives: one call per thing that happens in a take, and the window that shows it.
//!
//! The window is a PopUp: on macOS a non-activating panel above other windows, so it never takes focus.
//! It opens when the pill appears and closes once it has faded out, on the active screen each time. It
//! lets clicks through and draws at the display's rate while it shows, focused or not. While Usynlig is
//! chosen the pill shows nothing and the window never opens. System follows the desktop's theme it is
//! handed, Omarchy's current theme, from its next frame (D-87). On Windows System's window is the pill
//! itself, in Windows' acrylic with rounded corners, and the whole window fades (D-92). On macOS 26 System's
//! pill stands on a view of Liquid Glass under GPUI's, and the whole window fades with it (D-93).

use std::time::{Duration, Instant};

use gpui_kit::{
    App, AppContext, Bounds, Context, DisplayId, Entity, IntoElement, ParentElement, Pixels,
    Render, Styled, Window, WindowAppearance, WindowBackgroundAppearance, WindowBounds,
    WindowHandle, WindowKind, WindowOptions, canvas, div, point, px, size,
};
use skald_core::config::{HoldKey, Language, OverlayTheme};
use skald_core::omarchy;

use crate::assets;
use crate::draw::{self, Behind, HeldKey};
use crate::geometry::{ABOVE_BOTTOM, H, SHADOW_ROOM, W};
use crate::native::{self, PillFrame};
use crate::paint::Painter;
use crate::pill::{Motion, Pill};
use crate::theme::{Choice, Desktop, Style, Theme};

/// The pill near the bottom of the active screen.
pub struct Overlay {
    state: Entity<State>,
    window: Option<WindowHandle<PillView>>,
    /// The room the open window holds around the pill for its shadow.
    window_room: f32,
}

struct State {
    pill: Pill,
    /// The theme chosen; `None` while Usynlig is chosen, when the pill shows nothing.
    choice: Option<Choice>,
    /// Omarchy's current theme, whose look System takes.
    desktop: Option<omarchy::Theme>,
    key: HeldKey,
    /// The written standard of the pill's words (D-66).
    language: Language,
    /// Motion asked for by the caller; otherwise the system's setting, read as the pill appears.
    motion_override: Option<Motion>,
    motion: Motion,
    clock: Instant,
    frames: u64,
}

impl State {
    fn now(&self) -> Duration {
        self.clock.elapsed()
    }

    /// The theme the pill is drawn in now, with the window manager's rounding as last asked.
    fn theme(&self) -> Option<Theme> {
        let desktop = self.desktop.map(Desktop::of);
        self.choice.map(|choice| choice.drawn(desktop))
    }
}

impl Overlay {
    /// Loads the Viking themes' type into GPUI and starts hidden.
    pub fn new(theme: &OverlayTheme, cx: &mut App) -> Self {
        assets::load_fonts(cx);
        let state = cx.new(|_| State {
            pill: Pill::default(),
            choice: Choice::of(theme),
            desktop: None,
            key: HeldKey::of(&HoldKey::default()),
            language: Language::default(),
            motion_override: None,
            motion: Motion::Full,
            clock: Instant::now(),
            frames: 0,
        });
        Self {
            state,
            window: None,
            window_room: SHADOW_ROOM,
        }
    }

    /// The theme to draw in. Usynlig takes the pill away at once and closes its window; another theme
    /// shows from the next take on.
    pub fn set_theme(&mut self, theme: &OverlayTheme, cx: &mut App) {
        let choice = Choice::of(theme);
        let theme = self.state.update(cx, |state, cx| {
            state.choice = choice;
            if choice.is_none() {
                state.pill.hide();
            }
            cx.notify();
            state.theme()
        });
        self.redress(theme, cx);
    }

    /// Omarchy's current theme, whose look System takes, or `None` off Omarchy and without a palette Skald
    /// can read, where System draws as Rund (D-87), or on Windows in Windows' own look (D-92). The window
    /// manager's rounding is asked again with it.
    pub fn set_desktop_theme(&mut self, desktop: Option<omarchy::Theme>, cx: &mut App) {
        native::reread_rounding();
        let theme = self.state.update(cx, |state, cx| {
            state.desktop = desktop;
            cx.notify();
            state.theme()
        });
        self.redress(theme, cx);
    }

    /// Gives an open window the background of the theme it now draws in, or closes it for Usynlig, or for a
    /// theme whose window is another size: the pill opens again in it with the next thing that happens.
    fn redress(&mut self, theme: Option<Theme>, cx: &mut App) {
        if let Some(handle) = self.window {
            let theme = theme.filter(|&theme| room(theme) == self.window_room);
            let _ = handle.update(cx, |_, window, _| match theme {
                Some(theme) => dress(window, theme),
                None => window.remove_window(),
            });
            if theme.is_none() {
                self.window = None;
            }
        }
    }

    /// The key held to talk, which the recording hint names.
    pub fn set_hold_key(&mut self, key: &HoldKey, cx: &mut App) {
        let key = HeldKey::of(key);
        self.state.update(cx, |state, cx| {
            state.key = key;
            cx.notify();
        });
    }

    /// The written standard the pill's words are in, bokmål or nynorsk (D-66). A pill on screen is drawn
    /// in it from its next frame.
    pub fn set_language(&mut self, language: Language, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.language = language;
            cx.notify();
        });
    }

    /// Motion regardless of the system's setting, or `None` to follow it.
    pub fn set_motion(&mut self, motion: Option<Motion>, cx: &mut App) {
        self.state
            .update(cx, |state, _| state.motion_override = motion);
    }

    /// A take started: Opptak.
    pub fn record(&mut self, cx: &mut App) {
        self.drive(cx, |pill, now| pill.record(false, now));
    }

    /// A hands-free take started: Håndfritt.
    pub fn record_hands_free(&mut self, cx: &mut App) {
        self.drive(cx, |pill, now| pill.record(true, now));
    }

    /// One level reading of the take, the RMS of 60 ms of audio in dBFS.
    pub fn level(&mut self, dbfs: f32, cx: &mut App) {
        self.drive(cx, |pill, now| pill.level(dbfs, now));
    }

    /// The key was released, or the hands-free take stopped: Rister, until the text or nothing comes.
    pub fn release(&mut self, cx: &mut App) {
        self.drive(cx, |pill, now| pill.release(now));
    }

    /// As [`Overlay::release`] while the model loads: «laster modellen …», until [`Overlay::model_loaded`].
    pub fn release_before_model(&mut self, cx: &mut App) {
        self.drive(cx, |pill, now| pill.release_before_model(now));
    }

    /// The model is loaded: a take that waits for it goes on to Rister.
    pub fn model_loaded(&mut self, cx: &mut App) {
        self.drive(cx, |pill, now| pill.model_loaded(now));
    }

    /// The text arrived and was inserted: the chisel runs out, the runes stand, and the pill leaves.
    pub fn inserted(&mut self, text: &str, cx: &mut App) {
        self.drive(cx, |pill, now| pill.inserted(text, now));
    }

    /// The take ended without text: Hørte ingenting, naming the microphone it listened on.
    pub fn heard_nothing(&mut self, microphone: &str, cx: &mut App) {
        self.drive(cx, |pill, now| pill.heard_nothing(microphone, now));
    }

    /// The text could not be inserted: «Ikke satt inn · ligger i Siste tekster».
    pub fn not_inserted(&mut self, cx: &mut App) {
        self.drive(cx, |pill, now| pill.not_inserted(now));
    }

    /// The window in front runs as administrator and refused the text: «Administratorvindu · ligger i
    /// Siste tekster».
    pub fn administrator_window(&mut self, cx: &mut App) {
        self.drive(cx, |pill, now| pill.administrator_window(now));
    }

    /// The model failed on the take: «Transkriberingen feilet».
    pub fn transcription_failed(&mut self, cx: &mut App) {
        self.drive(cx, |pill, now| pill.transcription_failed(now));
    }

    /// A take armed with no microphone connected: «Ingen mikrofon er koblet til».
    pub fn no_microphone(&mut self, cx: &mut App) {
        self.drive(cx, |pill, now| pill.no_microphone(now));
    }

    /// A take armed on a microphone that could not be opened: «<mikrofon> · kunne ikke åpnes».
    pub fn microphone_not_opened(&mut self, microphone: &str, cx: &mut App) {
        self.drive(cx, |pill, now| pill.microphone_not_opened(microphone, now));
    }

    /// The active microphone changed: Mikrofon byttet, once, after the take on screen if there is one.
    pub fn microphone_changed(&mut self, microphone: &str, cx: &mut App) {
        self.drive(cx, |pill, now| pill.microphone_changed(microphone, now));
    }

    /// The take was cancelled: the pill fades out.
    pub fn cancel(&mut self, cx: &mut App) {
        self.drive(cx, |pill, now| pill.cancel(now));
    }

    /// How many frames the pill has drawn, to measure its frame rate.
    pub fn frames_drawn(&self, cx: &App) -> u64 {
        self.state.read(cx).frames
    }

    fn drive(&mut self, cx: &mut App, change: impl FnOnce(&mut Pill, Duration)) {
        let showing = self.state.update(cx, |state, cx| {
            // Usynlig: the pill stays hidden, so its window never opens.
            if state.choice.is_none() {
                return false;
            }
            let now = state.now();
            change(&mut state.pill, now);
            cx.notify();
            !state.pill.is_hidden()
        });
        if showing {
            self.open(cx);
        }
    }

    fn open(&mut self, cx: &mut App) {
        if let Some(handle) = self.window
            && handle.update(cx, |_, _, _| ()).is_ok()
        {
            return;
        }
        // A theme set since the last take may have brought its own rounding.
        let state = self.state.read(cx);
        if state.choice == Some(Choice::System) && state.desktop.is_some() {
            native::reread_rounding();
        }
        let Some(theme) = self.state.update(cx, |state, _| {
            state.motion = state
                .motion_override
                .unwrap_or(if native::prefers_reduced_motion() {
                    Motion::Reduced
                } else {
                    Motion::Full
                });
            state.theme()
        }) else {
            return;
        };
        let window_room = room(theme);
        let (display_id, bounds) = placement(cx, window_room);
        let kind = native::window_kind(ABOVE_BOTTOM - window_room);
        // A layer surface goes where the compositor puts it.
        let display_id = display_id.filter(|_| kind == WindowKind::PopUp);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            focus: false,
            show: true,
            kind,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            display_id,
            window_background: background(theme),
            // Without focus GPUI draws near 30 frames a second; the pill never has focus.
            inactive_frame_interval: None,
            ..WindowOptions::default()
        };
        let state = self.state.clone();
        let opened = cx.open_window(options, move |window, cx| {
            native::let_clicks_through(window);
            dress(window, theme);
            // AppKit shows the glass as soon as the window is on screen, before the pill's first frame, so
            // the window starts clear and fades in with the pill.
            let window_opacity = matches!(theme, Theme::MacOs(_)).then(|| {
                native::set_window_opacity(window, 0.0);
                0.0
            });
            cx.new(|_| PillView {
                state,
                room: window_room,
                window_opacity,
            })
        });
        match opened {
            Ok(handle) => {
                self.window = Some(handle);
                self.window_room = window_room;
            }
            Err(error) => eprintln!("skald-overlay: the overlay window did not open: {error}"),
        }
    }
}

/// The room the theme's window holds around the pill for the pill's shadow. System on Windows has none:
/// its window is the pill, since the acrylic fills the whole window (D-92).
fn room(theme: Theme) -> f32 {
    match theme {
        Theme::Windows(_) => 0.0,
        _ => SHADOW_ROOM,
    }
}

/// Where the window goes: centred near the bottom of the active screen's usable area, `room` around the
/// pill.
fn placement(cx: &App, room: f32) -> (Option<DisplayId>, Bounds<Pixels>) {
    let window = size(px(W + 2.0 * room), px(H + 2.0 * room));
    let display = native::active_display()
        .and_then(|id| cx.find_display(DisplayId::new(id)))
        .or_else(|| cx.primary_display());
    let Some(display) = display else {
        return (None, Bounds::centered(None, window, cx));
    };
    let usable = display.visible_bounds();
    let origin = point(
        usable.origin.x + (usable.size.width - window.width) / 2.0,
        usable.origin.y + usable.size.height - px(ABOVE_BOTTOM + H + room),
    );
    (
        Some(display.id()),
        Bounds {
            origin,
            size: window,
        },
    )
}

fn background(theme: Theme) -> WindowBackgroundAppearance {
    match theme {
        // Windows' acrylic cannot be held to the pill's shape — it fills the window's rectangle and ignores
        // the window region — so Rund draws its material as a flat capsule on a see-through window there,
        // the way it does when it stands on another window, rather than blurring what is behind it (D-90).
        #[cfg(windows)]
        Theme::Rund => WindowBackgroundAppearance::Transparent,
        #[cfg(not(windows))]
        Theme::Rund => WindowBackgroundAppearance::Blurred,
        // System on Windows: the window is the pill, so the acrylic filling its rectangle is the plate,
        // and DWM rounds it to the window's corners (D-92).
        Theme::Windows(_) => WindowBackgroundAppearance::Blurred,
        // System on macOS: the glass is a view of its own under GPUI's, on a clear window (D-93).
        Theme::MacOs(_) => WindowBackgroundAppearance::Transparent,
        // System's box on Omarchy is drawn a little see-through; Hyprland blurs what is behind it when
        // the `skald` layer is given blur.
        Theme::Runepinne | Theme::SmiddJern | Theme::Omarchy(_) => {
            WindowBackgroundAppearance::Transparent
        }
    }
}

/// The window's background for the theme: clear, or the system's material in the pill's shape. A glass
/// view System on macOS put behind the pill goes when another theme is chosen.
fn dress(window: &mut Window, theme: Theme) {
    if let Theme::Windows(_) = theme {
        native::acrylic_frame(window);
        window.set_background_appearance(background(theme));
        return;
    }
    // On Windows every other theme draws on a see-through window — the painted ones, Omarchy, and Rund
    // too, which draws a flat material capsule rather than blurring behind it (D-90). On macOS and Linux
    // this is ignored; only there does Rund keep a blurred backdrop that fills the window.
    #[cfg(windows)]
    let see_through = true;
    #[cfg(not(windows))]
    let see_through = theme != Theme::Rund;
    native::no_window_frame(window, see_through);
    window.set_background_appearance(background(theme));
    let pill = PillFrame {
        x: f64::from(SHADOW_ROOM),
        y: f64::from(SHADOW_ROOM),
        width: f64::from(W),
        height: f64::from(H),
        radius: f64::from(H / 2.0),
    };
    if theme == Theme::Rund {
        native::shape_material(window, pill);
    }
    native::liquid_glass(window, matches!(theme, Theme::MacOs(_)).then_some(pill));
}

struct PillView {
    state: Entity<State>,
    /// The room the window holds around the pill.
    room: f32,
    /// The opacity last given the whole window, for System on Windows and macOS, which fades the window
    /// rather than what GPUI draws in it.
    window_opacity: Option<f32>,
}

impl Render for PillView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scale = window.scale_factor();
        let frame = self.state.update(cx, |state, _| {
            let now = state.now();
            state.pill.advance(now);
            let theme = state.theme().filter(|_| !state.pill.is_hidden())?;
            state.frames += 1;
            Some((
                state.pill.clone(),
                now,
                state.motion,
                theme,
                state.key,
                state.language,
            ))
        });
        let Some((pill, now, motion, theme, key, language)) = frame else {
            window.remove_window();
            return div().into_any_element();
        };
        window.request_animation_frame();
        let face = assets::face(theme, scale, cx);
        let style = Style::of(theme, is_dark(window.appearance()));
        let mut opacity = pill.scene(now, motion).opacity;
        // Windows' acrylic and macOS's glass are the window's, so the whole window fades and what is drawn
        // in it does not.
        let window_material = matches!(theme, Theme::Windows(_) | Theme::MacOs(_));
        if window_material {
            if self.window_opacity != Some(opacity) {
                native::set_window_opacity(window, opacity);
                self.window_opacity = Some(opacity);
            }
            opacity = 1.0;
        } else if self.window_opacity.take().is_some() {
            // Another theme was chosen while the pill showed: the window stands whole again.
            native::set_window_opacity(window, 1.0);
        }
        let room = self.room;
        let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, cx: &mut App| {
            let origin = bounds.origin + point(px(room), px(room));
            let mut painter = Painter::new(window, cx, origin);
            let scene = pill.scene(now, motion);
            let message = draw::message_share(&scene);
            // On Windows Rund draws its material as a flat capsule, since the window carries no blurred
            // backdrop there (D-90); elsewhere, and for System's acrylic on Windows (D-92), the window's
            // own material stands behind it.
            let behind = if cfg!(windows) && !window_material {
                Behind::Window
            } else {
                Behind::Material
            };
            draw::plate(&mut painter, &style, face.as_ref(), behind, message);
            let runes = theme.carves_runes();
            draw::states(&mut painter, &scene, &style, runes, key, language);
        };
        div()
            .size_full()
            .opacity(opacity)
            .child(canvas(|_, _, _| (), paint).size_full())
            .into_any_element()
    }
}

/// Whether the window is drawn in dark mode.
pub(crate) fn is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}
