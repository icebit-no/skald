//! How each theme draws the same states: its type, colours and the way it makes a mark (docs/design.md,
//! Overlay; the drawings of round 2). Runepinne and Smidd jern look the same in light and dark mode; Rund
//! follows the system's appearance and carves in the Viking themes' gold (D-68). System is the system's own
//! look (D-87): on Omarchy a box in the current theme's colours and the monospace font, carving in its accent;
//! on Windows 11 a Fluent flyout in acrylic, carving in the system's accent colour (D-92); on macOS 26 a
//! capsule of Liquid Glass, carving in the system's accent colour (D-93); where Skald has no look of the
//! system's own, it draws as Rund.

use gpui_kit::{FontWeight, Rgba};
use skald_core::color::Rgb;
use skald_core::config::OverlayTheme;
use skald_core::omarchy;

use crate::bars::HIGHEST_BAR;
use crate::geometry::{BAR_WIDTH, H, MIDDLE};
use crate::native;

/// The theme chosen under «Overleggets utseende».
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Choice {
    #[default]
    Runepinne,
    SmiddJern,
    Rund,
    System,
}

impl Choice {
    /// The theme the pill is drawn in, or `None` for Usynlig, which shows nothing. A theme this version
    /// does not know is drawn as the default.
    pub fn of(theme: &OverlayTheme) -> Option<Choice> {
        match theme {
            OverlayTheme::Runepinne | OverlayTheme::Unknown(_) => Some(Choice::Runepinne),
            OverlayTheme::SmiddJern => Some(Choice::SmiddJern),
            OverlayTheme::Rund => Some(Choice::Rund),
            OverlayTheme::System => Some(Choice::System),
            OverlayTheme::Usynlig => None,
        }
    }

    /// How the choice draws: System takes the desktop's look where Skald knows it — Omarchy's theme,
    /// Windows with the accent colour it has now, or macOS with Liquid Glass and its accent colour — and is
    /// Rund elsewhere, macOS before 26 included.
    pub fn drawn(self, desktop: Option<Desktop>) -> Theme {
        match self {
            Choice::Runepinne => Theme::Runepinne,
            Choice::SmiddJern => Theme::SmiddJern,
            Choice::Rund => Theme::Rund,
            Choice::System => match desktop {
                Some(desktop) => Theme::Omarchy(desktop),
                None if cfg!(windows) => Theme::Windows(native::accent()),
                None if native::has_liquid_glass() => Theme::MacOs(native::accent()),
                None => Theme::Rund,
            },
        }
    }
}

/// The system's accent colour as it stands on a dark surface and on a light one. Windows shades it for a
/// control: its lighter shade (Light 2) for a dark surface and its darker one (Dark 1) for a light surface,
/// as Fluent's accent fill takes them. macOS gives `controlAccentColor` as dark and light mode draw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Accent {
    pub on_dark: Rgb,
    pub on_light: Rgb,
}

impl Accent {
    /// macOS's own blue, `controlAccentColor` with the accent left at its default, the same in dark and
    /// light mode on macOS 26, for when it cannot be read.
    // Read only on macOS and in the tests.
    #[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
    pub const MACOS_BLUE: Accent = Accent {
        on_dark: Rgb::from_hex(0x007aff),
        on_light: Rgb::from_hex(0x007aff),
    };
}

impl Default for Accent {
    /// Windows 11's own blue, for when the accent cannot be read.
    fn default() -> Self {
        Self {
            on_dark: Rgb::from_hex(0x4cc2ff),
            on_light: Rgb::from_hex(0x0067c0),
        }
    }
}

/// The desktop whose look System takes: Omarchy's current theme, and the window manager's rounding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Desktop {
    pub theme: omarchy::Theme,
    /// Hyprland's `decoration:rounding`, in points.
    pub rounding: u16,
}

impl Desktop {
    /// The theme with the rounding the window manager last gave.
    pub fn of(theme: omarchy::Theme) -> Self {
        Self {
            theme,
            rounding: native::rounding(),
        }
    }
}

/// A theme as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Theme {
    Runepinne,
    SmiddJern,
    Rund,
    /// System on Omarchy.
    Omarchy(Desktop),
    /// System on Windows, in the accent colour Windows has now.
    Windows(Accent),
    /// System on macOS 26 and later, in Liquid Glass and the accent colour macOS has now.
    MacOs(Accent),
}

pub(crate) struct Style {
    pub family: &'static str,
    pub size: f32,
    /// The elapsed time's size; the theme's size, but where the time is set larger.
    pub time_size: f32,
    pub strong: FontWeight,
    /// The text's baseline, from the pill's top.
    pub baseline: f32,
    /// The time's digits each stand in a slot this wide, so the time never jitters.
    pub digit: f32,
    pub colon: f32,
    /// From the pill's ends to what it shows.
    pub pad: f32,
    pub text: Rgba,
    pub quiet_text: Rgba,
    pub text_shadow: Option<Rgba>,
    /// From the pill's end to the middle of the dot, and to the time.
    pub dot_at: f32,
    pub time_at: f32,
    /// Between the time and the recording bars.
    pub head_gap: f32,
    pub bar_width: f32,
    pub bar: Ink,
    /// A bar the chisel has not reached yet, once the take is carved.
    pub ahead: Ink,
    /// A bar the chisel has passed before the text has arrived: a fresh cut.
    pub passed: Ink,
    pub rune: Ink,
    pub word_divider: Rgba,
    pub ember: Ember,
    pub chisel: Chisel,
    /// The chisel line's top and bottom.
    pub chisel_span: (f32, f32),
    pub plate: Plate,
    /// The hint's keys drawn as key caps, «slipp [Ctrl]», rather than named in words.
    pub keycaps: Option<Keycap>,
    /// An outlined info icon before a message, in this colour.
    pub message_icon: Option<Rgba>,
}

/// A key cap in the hint: its face, its edge where it has one, the key's name, and the cap's measures.
#[derive(Clone, Copy)]
pub(crate) struct Keycap {
    pub face: Rgba,
    /// An edge 1 pt wide and 2 pt at the bottom, as Windows draws a key in its shortcut hints; a cap without
    /// one is only filled, as macOS draws a key.
    pub edge: Option<Rgba>,
    pub text: Rgba,
    pub height: f32,
    pub radius: f32,
    /// From the key's name to the cap's side.
    pub pad: f32,
}

/// How a mark is laid down.
#[derive(Clone)]
pub(crate) enum Ink {
    /// In layers, lit from the top left: a cut with its wall, or gold beaten into iron.
    Layered(Vec<InkLayer>),
    /// One flat colour, the bar a rounded bar.
    Flat(Rgba),
    /// One flat colour, the bar square and standing on a line, its height one of eight steps, as the block
    /// characters ▁▂▃▄▅▆▇█ draw a level in a terminal.
    Block(Rgba),
}

#[derive(Clone)]
pub(crate) struct InkLayer {
    pub color: Rgba,
    pub width_factor: f32,
    pub width_added: f32,
    pub dx: f32,
    pub dy: f32,
}

pub(crate) enum Ember {
    /// A glowing coal, on a burnt ring where it sits in wood.
    Glowing { burnt_ring: Option<Rgba> },
    /// A flat dot in the system's red.
    Flat { red: Rgba },
    /// A small square in the theme's red, and a padlock drawn in outline in its accent.
    Square { red: Rgba, lock: Rgba },
    /// A plain round dot in Fluent's critical red, and a padlock drawn in outline with rounded corners in
    /// the accent, as Fluent's icons are drawn.
    Fluent { red: Rgba, lock: Rgba },
    /// A plain round dot in the system's red, and a filled padlock in the accent, as macOS's symbols draw
    /// one.
    Mac { red: Rgba, lock: Rgba },
}

pub(crate) enum Chisel {
    /// A bright line with a glow on either side.
    Glow,
    /// A light blade with a dark edge beside it.
    Knife,
    /// A plain line in one colour.
    Line(Rgba),
    /// A block cursor █ in one colour, filling a carved bar's slot and a little taller than the highest
    /// bar.
    Block(Rgba),
}

pub(crate) enum Plate {
    Oak,
    Iron,
    /// The system's material behind a tint, with a light inner rim and a thin edge.
    Glass {
        /// What the material looks like where it is not behind the pill, as in the settings window's
        /// preview: the HUD material over an ordinary window, flattened to one colour.
        material: Rgba,
        tint: Rgba,
        edge: Rgba,
        rim: Rgba,
    },
    /// A box with a border, as the window manager draws a window, and the app's name set into the top
    /// border at the left, as a terminal program titles a panel. A message draws its border and title in the
    /// quieter colours.
    Box {
        background: Rgba,
        border: Rgba,
        quiet_border: Rgba,
        radius: f32,
        title: Option<Title>,
    },
    /// Windows' acrylic as a flyout has it: the window's own blur, which Windows rounds to its corners, a
    /// tint over it and a hairline stroke inside the edge.
    Acrylic {
        /// What the acrylic looks like where it is not behind the pill, as in the settings window's
        /// preview: flattened to one colour, as Windows draws it with transparency effects off.
        material: Rgba,
        tint: Rgba,
        stroke: Rgba,
        /// The flyout's shadow, drawn only where the pill stands on another window: the overlay's window
        /// is the pill's own size, and Windows gives a pop-up no shadow (D-92).
        shadow: Rgba,
    },
    /// macOS 26's Liquid Glass: a view of AppKit's under the pill, which draws the glass, its rim and its
    /// light and dark mode itself, so the pill draws nothing of the plate over it (D-93).
    LiquidGlass {
        /// What the glass looks like where it is not behind the pill, as in the settings window's
        /// preview: flattened to one colour, with an edge, a light rim along its top and a shadow.
        material: Rgba,
        edge: Rgba,
        rim: Rgba,
        shadow: Rgba,
    },
}

/// The corners Windows 11 rounds a flyout to, and the overlay's window with it.
pub(crate) const ACRYLIC_RADIUS: f32 = 8.0;

/// «skald» in the box's top border.
#[derive(Clone, Copy)]
pub(crate) struct Title {
    pub color: Rgba,
    pub quiet_color: Rgba,
    /// What stands behind the title where it cuts the border.
    pub ground: Rgba,
}

pub(crate) fn color(rgb: u32, alpha: f32) -> Rgba {
    Rgba {
        r: ((rgb >> 16) & 0xff) as f32 / 255.0,
        g: ((rgb >> 8) & 0xff) as f32 / 255.0,
        b: (rgb & 0xff) as f32 / 255.0,
        a: alpha,
    }
}

pub(crate) const ALEGREYA_SANS: &str = "Alegreya Sans";

/// The identity's gold: what Smidd jern beats into the iron, and what System carves on a dark plate.
const GOLD: u32 = 0xf0c674;
/// Gold on a light plate, where the identity's gold is too light to be seen as a line: the settings
/// window's gold for a line or a dot in light mode (skald-ui's palette).
const GOLD_ON_LIGHT: u32 = 0x8a6417;
const SYSTEM_FONT: &str = ".SystemUIFont";

impl Style {
    /// The theme's style; `dark` is the system's appearance, which Rund and System on Windows and macOS
    /// follow.
    pub fn of(theme: Theme, dark: bool) -> Style {
        match theme {
            Theme::Runepinne => runepinne(),
            Theme::SmiddJern => smidd_jern(),
            Theme::Rund => rund(dark),
            Theme::Omarchy(desktop) => omarchy(&desktop),
            Theme::Windows(accent) => windows(accent, dark),
            Theme::MacOs(accent) => macos(accent, dark),
        }
    }
}

/// A knife cut: a dark wall up to the left, the light wood of the cut beside it.
fn cut(wood: u32) -> Ink {
    Ink::Layered(vec![
        layer(color(0x100803, 0.85), 1.0, 0.35, -0.4, -0.4),
        layer(color(wood, 1.0), 0.82, 0.0, 0.22, 0.22),
    ])
}

/// Gold beaten into iron: a dark groove, the gold, and a highlight along its upper left.
fn inlay(gold: u32) -> Ink {
    Ink::Layered(vec![
        layer(color(0x000000, 0.62), 1.0, 0.9, 0.0, 0.0),
        layer(color(gold, 1.0), 1.0, 0.0, 0.0, 0.0),
        layer(color(0xfff4cd, 0.5), 0.3, 0.0, -0.45, -0.2),
    ])
}

fn layer(color: Rgba, width_factor: f32, width_added: f32, dx: f32, dy: f32) -> InkLayer {
    InkLayer {
        color,
        width_factor,
        width_added,
        dx,
        dy,
    }
}

fn runepinne() -> Style {
    Style {
        family: ALEGREYA_SANS,
        size: 14.5,
        time_size: 14.5,
        strong: FontWeight::MEDIUM,
        baseline: MIDDLE + 4.8,
        digit: 7.4,
        colon: 3.6,
        pad: 27.0,
        text: color(0xede4d0, 1.0),
        quiet_text: color(0xc4b697, 1.0),
        text_shadow: Some(color(0x000000, 0.6)),
        dot_at: 4.5,
        time_at: 15.0,
        head_gap: 8.2,
        bar_width: BAR_WIDTH,
        bar: cut(0xdcc08a),
        ahead: cut(0xdcc08a),
        passed: cut(0xf6e1b4),
        rune: cut(0xf6e1b4),
        word_divider: color(0xf6e1b4, 1.0),
        ember: Ember::Glowing {
            burnt_ring: Some(color(0x0c0602, 0.72)),
        },
        chisel: Chisel::Knife,
        chisel_span: (2.5, H - 4.5),
        plate: Plate::Oak,
        keycaps: None,
        message_icon: None,
    }
}

fn smidd_jern() -> Style {
    Style {
        family: ALEGREYA_SANS,
        size: 14.5,
        time_size: 14.5,
        strong: FontWeight::MEDIUM,
        baseline: MIDDLE + 4.8,
        digit: 7.4,
        colon: 3.6,
        pad: 25.0,
        text: color(0xede4d0, 1.0),
        quiet_text: color(0xb5a98f, 1.0),
        text_shadow: Some(color(0x000000, 0.6)),
        dot_at: 4.5,
        time_at: 15.0,
        head_gap: 8.2,
        bar_width: BAR_WIDTH,
        bar: inlay(0xd3a349),
        ahead: inlay(0xd3a349),
        passed: inlay(GOLD),
        rune: inlay(GOLD),
        word_divider: color(GOLD, 1.0),
        ember: Ember::Glowing { burnt_ring: None },
        chisel: Chisel::Glow,
        chisel_span: (5.0, H - 5.0),
        plate: Plate::Iron,
        keycaps: None,
        message_icon: None,
    }
}

/// Rund: a HUD capsule in the system's material, the system's font at 13 pt and its label colours, drawn as
/// macOS draws a HUD. The chisel line and the bars it has passed are the Viking themes' gold, not the
/// system's accent (D-68). It was System's look until each system got its own (D-87).
fn rund(dark: bool) -> Style {
    let (text, quiet_text, bar, gold, red, glass) = if dark {
        (
            color(0xffffff, 0.88),
            color(0xffffff, 0.58),
            color(0xffffff, 0.62),
            color(GOLD, 1.0),
            color(0xff453a, 1.0),
            Plate::Glass {
                material: color(0x1e1e20, 0.94),
                tint: color(0x222224, 0.68),
                edge: color(0x000000, 0.55),
                rim: color(0xffffff, 0.17),
            },
        )
    } else {
        (
            color(0x000000, 0.85),
            color(0x000000, 0.52),
            color(0x000000, 0.5),
            color(GOLD_ON_LIGHT, 1.0),
            color(0xff3b30, 1.0),
            Plate::Glass {
                material: color(0xe4e4e6, 0.94),
                tint: color(0xf6f6f6, 0.72),
                edge: color(0x000000, 0.2),
                rim: color(0xffffff, 0.6),
            },
        )
    };
    Style {
        family: SYSTEM_FONT,
        size: 13.0,
        time_size: 13.0,
        strong: FontWeight::MEDIUM,
        baseline: MIDDLE + 4.6,
        digit: 8.0,
        colon: 3.6,
        pad: 25.0,
        text,
        quiet_text,
        text_shadow: None,
        dot_at: 4.5,
        time_at: 15.0,
        head_gap: 8.2,
        bar_width: BAR_WIDTH,
        bar: Ink::Flat(bar),
        ahead: Ink::Flat(bar),
        passed: Ink::Flat(gold),
        rune: Ink::Flat(gold),
        word_divider: gold,
        ember: Ember::Flat { red },
        chisel: Chisel::Line(gold),
        chisel_span: (10.0, H - 10.0),
        plate: glass,
        keycaps: None,
        message_icon: None,
    }
}

/// System on Omarchy (D-87): a box with Hyprland's rounding, a 2 pt border in the theme's accent and its
/// background a little see-through, so Hyprland's blur for the `skald` layer shows behind it; the
/// monospace font the bar and the terminals use; the level as block characters in the text's colour, carved
/// in the accent behind a block cursor, with the bars still ahead in the theme's muted colour. The words
/// take the theme's foreground, and the quiet ones its dark foreground made readable on the background.
fn omarchy(desktop: &Desktop) -> Style {
    let theme = &desktop.theme;
    let ground = theme.background;
    let rgba = |rgb: Rgb, alpha: f32| color(rgb.to_hex(), alpha);
    let text = theme
        .foreground
        .with_contrast(&[ground], 4.5, theme.foreground);
    let quiet = theme.dark_foreground.with_contrast(&[ground], 4.5, text);
    // What has to be seen as a mark: the border, the carved bars, the cursor, the padlock and the dot.
    let seen = |rgb: Rgb| rgba(rgb.with_contrast(&[ground], 3.0, text), 1.0);
    let accent = seen(theme.accent);
    let background = rgba(ground, if theme.dark() { 0.92 } else { 0.94 });
    Style {
        family: native::monospace_family(),
        size: 12.5,
        time_size: 12.5,
        strong: FontWeight::NORMAL,
        baseline: MIDDLE + 4.4,
        // A monospace font gives every figure, and the colon, 0.6 em.
        digit: 7.5,
        colon: 7.5,
        pad: 18.0,
        text: rgba(text, 1.0),
        quiet_text: rgba(quiet, 1.0),
        text_shadow: None,
        dot_at: 3.8,
        time_at: 20.0,
        head_gap: 12.5,
        bar_width: 4.0,
        bar: Ink::Block(rgba(text, 1.0)),
        ahead: Ink::Block(rgba(theme.muted, 1.0)),
        passed: Ink::Block(accent),
        rune: Ink::Block(accent),
        word_divider: accent,
        ember: Ember::Square {
            red: seen(theme.red),
            lock: accent,
        },
        chisel: Chisel::Block(accent),
        // The cursor stands on the bars' line and reaches a little above the highest bar.
        chisel_span: (MIDDLE - HIGHEST_BAR / 2.0 - 2.0, MIDDLE + HIGHEST_BAR / 2.0),
        plate: Plate::Box {
            background,
            border: accent,
            quiet_border: rgba(theme.muted, 1.0),
            radius: f32::from(desktop.rounding),
            title: Some(Title {
                color: accent,
                quiet_color: rgba(quiet, 1.0),
                ground: background,
            }),
        },
        keycaps: None,
        message_icon: None,
    }
}

/// Windows' acrylic tint over the window's blur, in dark and light mode.
const ACRYLIC_TINT_DARK: Rgba = Rgba {
    r: 40.0 / 255.0,
    g: 40.0 / 255.0,
    b: 40.0 / 255.0,
    a: 0.78,
};
const ACRYLIC_TINT_LIGHT: Rgba = Rgba {
    r: 243.0 / 255.0,
    g: 243.0 / 255.0,
    b: 243.0 / 255.0,
    a: 0.82,
};
/// Fluent's acrylic fallback, what Windows draws with transparency effects off: the settings window's
/// preview flattens the acrylic to it.
const ACRYLIC_FALLBACK_DARK: u32 = 0x2c2c2c;
const ACRYLIC_FALLBACK_LIGHT: u32 = 0xf9f9f9;

/// System on Windows 11 (D-92): a flyout in acrylic with 8 pt corners and a hairline stroke, set in Segoe UI
/// Variable Text, the time at 15 pt and the rest at 13. Words in Fluent's primary and secondary text
/// colours, the dot in its critical red, the bars in the secondary colour with rounded ends. The chisel
/// line, the bars it has passed and the hands-free padlock are the system's accent colour, its lighter shade
/// on the dark plate and its darker on the light one, moved only as far as it must be to be seen on the
/// plate; the bars still ahead are in Fluent's disabled text colour. The hint's keys are key caps, and a
/// message has an info icon before it.
fn windows(accent: Accent, dark: bool) -> Style {
    let (text, quiet, ahead, red, plate_rgb, cap_face, cap_edge) = if dark {
        (
            color(0xffffff, 1.0),
            color(0xffffff, 0.786),
            color(0xffffff, 0.363),
            color(0xff99a4, 1.0),
            ACRYLIC_FALLBACK_DARK,
            color(0xffffff, 0.06),
            color(0xffffff, 0.14),
        )
    } else {
        (
            color(0x000000, 0.896),
            color(0x000000, 0.606),
            color(0x000000, 0.361),
            color(0xc42b1c, 1.0),
            ACRYLIC_FALLBACK_LIGHT,
            color(0xffffff, 1.0),
            color(0x000000, 0.14),
        )
    };
    let plate = Rgb::from_hex(plate_rgb);
    let shade = if dark {
        accent.on_dark
    } else {
        accent.on_light
    };
    // An accent too close to the plate, such as a pale yellow on a light one, is moved toward the text
    // until it is seen.
    let toward = if dark { Rgb::WHITE } else { Rgb::BLACK };
    let accent = color(shade.with_contrast(&[plate], 3.0, toward).to_hex(), 1.0);
    let (tint, stroke, shadow) = if dark {
        (ACRYLIC_TINT_DARK, color(0xffffff, 0.09), color(0, 0.26))
    } else {
        (ACRYLIC_TINT_LIGHT, color(0x000000, 0.07), color(0, 0.14))
    };
    Style {
        family: native::system_family(),
        size: 13.0,
        time_size: 15.0,
        strong: FontWeight::NORMAL,
        baseline: MIDDLE + 4.6,
        // Segoe UI's figures are 0.55 em at 15 pt; the colon is narrow.
        digit: 8.4,
        colon: 4.2,
        pad: 20.0,
        text,
        quiet_text: quiet,
        text_shadow: None,
        dot_at: 5.0,
        time_at: 18.0,
        head_gap: 10.0,
        bar_width: BAR_WIDTH,
        bar: Ink::Flat(quiet),
        ahead: Ink::Flat(ahead),
        passed: Ink::Flat(accent),
        rune: Ink::Flat(accent),
        word_divider: accent,
        ember: Ember::Fluent { red, lock: accent },
        chisel: Chisel::Line(accent),
        // The line stands a little above and below the highest bar.
        chisel_span: (
            MIDDLE - HIGHEST_BAR / 2.0 - 5.0,
            MIDDLE + HIGHEST_BAR / 2.0 + 5.0,
        ),
        plate: Plate::Acrylic {
            material: color(plate_rgb, 1.0),
            tint,
            stroke,
            shadow,
        },
        keycaps: Some(Keycap {
            face: cap_face,
            edge: Some(cap_edge),
            text,
            height: 21.0,
            radius: 4.0,
            pad: 6.0,
        }),
        message_icon: Some(quiet),
    }
}

/// Liquid Glass flattened to one colour, as it looks over an ordinary window in dark and light mode: what
/// the settings window's preview shows, and what the accent is measured against.
const LIQUID_GLASS_DARK: u32 = 0x2c2c2e;
const LIQUID_GLASS_LIGHT: u32 = 0xf2f2f4;

/// System on macOS 26 (D-93): a capsule of Liquid Glass, set in SF Pro Text at 13 pt medium as Rund is.
/// Words in the system's label colours (`labelColor`, `secondaryLabelColor`) and the dot in `systemRed`,
/// each as macOS 26 gives it; the bars 3 pt wide with rounded ends in the secondary label colour. The
/// chisel line, the bars it has passed and the hands-free padlock are the system's accent colour as the
/// mode draws it, moved only as far as it must be to be seen on the glass; the bars still ahead are in
/// `tertiaryLabelColor`. The hint's keys stand in small filled caps, «slipp [⌘]» and «[⌃⌘X] stopper».
fn macos(accent: Accent, dark: bool) -> Style {
    let (text, quiet, ahead, red, glass, cap) = if dark {
        (
            color(0xffffff, 0.85),
            color(0xffffff, 0.55),
            color(0xffffff, 0.25),
            color(0xff4245, 1.0),
            LIQUID_GLASS_DARK,
            color(0xffffff, 0.14),
        )
    } else {
        (
            color(0x000000, 0.85),
            color(0x000000, 0.5),
            color(0x000000, 0.26),
            color(0xff383c, 1.0),
            LIQUID_GLASS_LIGHT,
            color(0x000000, 0.07),
        )
    };
    let (edge, rim, shadow) = if dark {
        (color(0xffffff, 0.2), color(0xffffff, 0.42), color(0, 0.3))
    } else {
        (color(0x000000, 0.1), color(0xffffff, 0.9), color(0, 0.14))
    };
    let shade = if dark {
        accent.on_dark
    } else {
        accent.on_light
    };
    // An accent too close to the glass, such as yellow on light glass, is moved toward the words until it
    // is seen.
    let toward = if dark { Rgb::WHITE } else { Rgb::BLACK };
    let accent = color(
        shade
            .with_contrast(&[Rgb::from_hex(glass)], 3.0, toward)
            .to_hex(),
        1.0,
    );
    Style {
        family: SYSTEM_FONT,
        size: 13.0,
        time_size: 13.0,
        strong: FontWeight::MEDIUM,
        baseline: MIDDLE + 4.6,
        digit: 8.0,
        colon: 3.6,
        pad: 25.0,
        text,
        quiet_text: quiet,
        text_shadow: None,
        dot_at: 4.5,
        time_at: 15.0,
        head_gap: 8.2,
        bar_width: BAR_WIDTH,
        bar: Ink::Flat(quiet),
        ahead: Ink::Flat(ahead),
        passed: Ink::Flat(accent),
        rune: Ink::Flat(accent),
        word_divider: accent,
        ember: Ember::Mac { red, lock: accent },
        chisel: Chisel::Line(accent),
        // The line stands a little above and below the highest bar.
        chisel_span: (
            MIDDLE - HIGHEST_BAR / 2.0 - 5.0,
            MIDDLE + HIGHEST_BAR / 2.0 + 5.0,
        ),
        plate: Plate::LiquidGlass {
            material: color(glass, 1.0),
            edge,
            rim,
            shadow,
        },
        keycaps: Some(Keycap {
            face: cap,
            edge: None,
            text,
            height: 17.0,
            radius: 5.0,
            pad: 5.0,
        }),
        message_icon: None,
    }
}

impl Theme {
    /// Only the Viking themes carve runes; Rund and System turn the bars the chisel passes to their gold or
    /// accent.
    pub fn carves_runes(self) -> bool {
        matches!(self, Theme::Runepinne | Theme::SmiddJern)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn the_configured_theme_is_drawn_and_an_unknown_one_as_the_default() {
        assert_eq!(
            Choice::of(&OverlayTheme::Runepinne),
            Some(Choice::Runepinne)
        );
        assert_eq!(
            Choice::of(&OverlayTheme::SmiddJern),
            Some(Choice::SmiddJern)
        );
        assert_eq!(Choice::of(&OverlayTheme::Rund), Some(Choice::Rund));
        assert_eq!(Choice::of(&OverlayTheme::System), Some(Choice::System));
        assert_eq!(
            Choice::of(&OverlayTheme::Unknown("stein".into())),
            Some(Choice::Runepinne)
        );
        assert_eq!(
            Choice::of(&OverlayTheme::default()),
            Some(Choice::default())
        );
    }

    #[test]
    fn usynlig_is_drawn_in_no_theme() {
        assert_eq!(Choice::of(&OverlayTheme::Usynlig), None);
    }

    /// Omarchy's Tokyo Night, less its bright colours.
    pub(crate) fn tokyo_night() -> omarchy::Theme {
        omarchy::Theme::from_toml(
            r##"mode = "dark"
accent = "#7aa2f7"
selection = "#292e42"
muted = "#414868"
background = "#1a1b26"
dark_background = "#13141c"
foreground = "#a9b1d6"
dark_foreground = "#565f89"
red = "#f7768e"
green = "#9ece6a"
"##,
        )
        .unwrap()
    }

    #[test]
    fn system_takes_the_desktops_look_where_there_is_one_and_is_rund_elsewhere() {
        let desktop = Desktop {
            theme: tokyo_night(),
            rounding: 6,
        };
        // Windows' look, macOS's with Liquid Glass, and Rund on macOS before 26 and on Linux off Omarchy.
        let elsewhere = if cfg!(windows) {
            Theme::Windows(native::accent())
        } else if native::has_liquid_glass() {
            Theme::MacOs(native::accent())
        } else {
            Theme::Rund
        };
        assert_eq!(Choice::System.drawn(None), elsewhere);
        assert!(native::has_liquid_glass() || !matches!(elsewhere, Theme::MacOs(_)));
        assert_eq!(Choice::System.drawn(Some(desktop)), Theme::Omarchy(desktop));
        assert_eq!(
            Choice::Rund.drawn(None),
            Theme::Rund,
            "Rund stays on Windows and macOS"
        );
        assert!(!Theme::Windows(Accent::default()).carves_runes());
        assert!(!Theme::MacOs(Accent::MACOS_BLUE).carves_runes());
        assert_eq!(Choice::Rund.drawn(Some(desktop)), Theme::Rund, "Rund stays");
        assert_eq!(Choice::Runepinne.drawn(Some(desktop)), Theme::Runepinne);
        assert!(!Theme::Rund.carves_runes() && !Theme::Omarchy(desktop).carves_runes());
        assert!(Theme::Runepinne.carves_runes() && Theme::SmiddJern.carves_runes());
    }

    #[test]
    fn system_on_omarchy_is_a_box_in_the_theme_carving_in_its_accent() {
        let accent = color(0x7aa2f7, 1.0);
        let style = Style::of(
            Theme::Omarchy(Desktop {
                theme: tokyo_night(),
                rounding: 6,
            }),
            false,
        );
        let Plate::Box {
            background,
            border,
            quiet_border,
            radius,
            title,
        } = style.plate
        else {
            panic!("a box");
        };
        assert_eq!(radius, 6.0, "Hyprland's rounding");
        assert_eq!(border, accent);
        assert_eq!(
            quiet_border,
            color(0x414868, 1.0),
            "a message's border is muted"
        );
        assert_eq!(background, color(0x1a1b26, 0.92));
        assert!(title.is_some());
        assert!(matches!(style.chisel, Chisel::Block(cursor) if cursor == accent));
        assert!(matches!(style.passed, Ink::Block(passed) if passed == accent));
        assert!(matches!(style.bar, Ink::Block(bar) if bar == color(0xa9b1d6, 1.0)));
        assert!(matches!(style.ahead, Ink::Block(ahead) if ahead == color(0x414868, 1.0)));
        assert!(matches!(style.ember, Ember::Square { red, lock }
            if red == color(0xf7768e, 1.0) && lock == accent));
        assert_eq!(style.text, color(0xa9b1d6, 1.0));
        // The comment grey is 2.5:1 on the background; the quiet words take it up to 4.5:1.
        assert_ne!(style.quiet_text, color(0x565f89, 1.0));
        assert!(contrast(style.quiet_text, color(0x1a1b26, 1.0)) >= 4.49);
    }

    /// Every theme Omarchy ships with a palette, when this machine has Omarchy, and Tokyo Night.
    fn omarchy_themes() -> Vec<(String, omarchy::Theme)> {
        let mut themes = vec![("sample tokyo-night".to_owned(), tokyo_night())];
        if let Ok(folders) = std::fs::read_dir("/usr/share/omarchy/themes") {
            for folder in folders.flatten() {
                let path = folder.path();
                if let Ok(text) = std::fs::read_to_string(path.join("colors.toml")) {
                    let name = path.file_name().unwrap().to_string_lossy().into_owned();
                    themes.push((name, omarchy::Theme::from_toml(&text).unwrap()));
                }
            }
        }
        themes
    }

    #[test]
    fn every_omarchy_theme_draws_words_that_read_and_marks_that_are_seen() {
        for (name, theme) in omarchy_themes() {
            let style = Style::of(Theme::Omarchy(Desktop { theme, rounding: 0 }), false);
            let ground = color(theme.background.to_hex(), 1.0);
            for (role, words) in [("text", style.text), ("quiet", style.quiet_text)] {
                let ratio = contrast(words, ground);
                assert!(ratio >= 4.45, "{name}: {role} at {ratio:.2}:1");
            }
            let (Chisel::Block(cursor), Ink::Block(passed), Ember::Square { red, lock }) =
                (style.chisel, style.passed, style.ember)
            else {
                panic!("{name}: System draws blocks on Omarchy");
            };
            for (role, mark) in [
                ("cursor", cursor),
                ("carved", passed),
                ("dot", red),
                ("lock", lock),
            ] {
                let ratio = contrast(mark, ground);
                assert!(ratio >= 2.95, "{name}: {role} at {ratio:.2}:1");
            }
        }
    }

    #[test]
    fn system_on_windows_carves_in_the_accents_shade_for_the_mode() {
        let accent = Accent::default();
        for (dark, shade) in [(true, accent.on_dark), (false, accent.on_light)] {
            let shade = color(shade.to_hex(), 1.0);
            let style = Style::of(Theme::Windows(accent), dark);
            assert!(matches!(style.chisel, Chisel::Line(line) if line == shade));
            assert!(matches!(style.passed, Ink::Flat(passed) if passed == shade));
            assert!(matches!(style.ember, Ember::Fluent { lock, .. } if lock == shade));
            assert!(style.keycaps.is_some() && style.message_icon.is_some());
            assert_eq!((style.size, style.time_size), (13.0, 15.0));
            assert!(matches!(style.plate, Plate::Acrylic { .. }));
        }
    }

    #[test]
    fn a_pale_accent_is_moved_until_it_is_seen_on_the_plate() {
        // Windows' pale yellow accent, its shades as AccentPalette gives them.
        let accent = Accent {
            on_dark: Rgb::from_hex(0xfff4a3),
            on_light: Rgb::from_hex(0xffe600),
        };
        for dark in [true, false] {
            let style = Style::of(Theme::Windows(accent), dark);
            let (Chisel::Line(line), Plate::Acrylic { material, .. }) = (style.chisel, style.plate)
            else {
                panic!("a line on acrylic");
            };
            let ratio = contrast(line, material);
            assert!(ratio >= 2.95, "{ratio:.2}:1, dark: {dark}");
        }
    }

    #[test]
    fn system_on_windows_words_read_on_its_acrylic() {
        for dark in [true, false] {
            let style = Style::of(Theme::Windows(Accent::default()), dark);
            let Plate::Acrylic { material, .. } = style.plate else {
                panic!("acrylic");
            };
            for (role, words) in [("text", style.text), ("quiet", style.quiet_text)] {
                let ratio = contrast(over(words, material), material);
                assert!(ratio >= 4.5, "{role} at {ratio:.2}:1, dark: {dark}");
            }
            let Ember::Fluent { red, .. } = style.ember else {
                panic!("a Fluent dot");
            };
            assert!(contrast(red, material) >= 3.0, "the dot, dark: {dark}");
        }
    }

    #[test]
    fn system_on_macos_carves_in_the_accent_and_draws_the_rest_in_label_colours() {
        let accent = Accent::MACOS_BLUE;
        for (dark, shade, text) in [
            (true, accent.on_dark, color(0xffffff, 0.85)),
            (false, accent.on_light, color(0x000000, 0.85)),
        ] {
            let shade = color(shade.to_hex(), 1.0);
            let style = Style::of(Theme::MacOs(accent), dark);
            assert!(matches!(style.chisel, Chisel::Line(line) if line == shade));
            assert!(matches!(style.passed, Ink::Flat(passed) if passed == shade));
            assert!(matches!(style.ember, Ember::Mac { lock, .. } if lock == shade));
            assert_eq!(style.text, text, "labelColor");
            assert!(matches!(style.bar, Ink::Flat(bar) if bar == style.quiet_text));
            assert_eq!((style.size, style.time_size), (13.0, 13.0));
            assert_eq!(style.family, SYSTEM_FONT);
            assert!(matches!(style.plate, Plate::LiquidGlass { .. }));
            assert!(style.keycaps.is_some_and(|caps| caps.edge.is_none()));
            assert!(style.message_icon.is_none());
        }
    }

    #[test]
    fn an_accent_lost_on_the_glass_is_moved_until_it_is_seen() {
        // macOS's yellow accent; graphite, a grey, stands out from the glass already.
        let yellow = Rgb::from_hex(0xffc600);
        let accent = Accent {
            on_dark: yellow,
            on_light: yellow,
        };
        for dark in [true, false] {
            let style = Style::of(Theme::MacOs(accent), dark);
            let (Chisel::Line(line), Plate::LiquidGlass { material, .. }) =
                (style.chisel, style.plate)
            else {
                panic!("a line on glass");
            };
            let ratio = contrast(line, material);
            assert!(ratio >= 2.95, "{ratio:.2}:1, dark: {dark}");
        }
        // Yellow already stands out on dark glass, so it stays as it is there.
        let dark = Style::of(Theme::MacOs(accent), true);
        assert!(matches!(dark.chisel, Chisel::Line(line) if line == color(0xffc600, 1.0)));
    }

    #[test]
    fn system_on_macos_words_and_dot_read_on_its_glass() {
        for dark in [true, false] {
            let style = Style::of(Theme::MacOs(Accent::MACOS_BLUE), dark);
            let Plate::LiquidGlass { material, .. } = style.plate else {
                panic!("glass");
            };
            // The quiet words are `secondaryLabelColor` as macOS draws it, 3.9:1 on light glass as on its
            // own light windows; they are held to 3:1, the words to 4.5:1.
            for (role, words, least) in
                [("text", style.text, 4.5), ("quiet", style.quiet_text, 3.0)]
            {
                let ratio = contrast(over(words, material), material);
                assert!(ratio >= least, "{role} at {ratio:.2}:1, dark: {dark}");
            }
            let Ember::Mac { red, lock } = style.ember else {
                panic!("a macOS dot");
            };
            assert!(contrast(red, material) >= 3.0, "the dot, dark: {dark}");
            assert!(contrast(lock, material) >= 3.0, "the padlock, dark: {dark}");
        }
    }

    #[test]
    fn rund_carves_in_gold_in_light_and_dark_mode() {
        for (dark, gold) in [(true, GOLD), (false, GOLD_ON_LIGHT)] {
            let gold = color(gold, 1.0);
            let style = Style::of(Theme::Rund, dark);
            assert!(matches!(style.chisel, Chisel::Line(line) if line == gold));
            assert!(matches!(style.passed, Ink::Flat(passed) if passed == gold));
        }
    }

    #[test]
    fn runds_gold_stands_out_from_its_glass() {
        // WCAG's 3:1 for a mark that must be seen, against the glass as the preview flattens it.
        for dark in [true, false] {
            let style = Style::of(Theme::Rund, dark);
            let (Chisel::Line(gold), Plate::Glass { material, tint, .. }) =
                (style.chisel, style.plate)
            else {
                panic!("Rund draws a line on glass");
            };
            let glass = over(tint, over(material, color(0x808080, 1.0)));
            let ratio = contrast(gold, glass);
            assert!(ratio >= 3.0, "{ratio:.2}:1, dark: {dark}");
        }
    }

    fn over(top: Rgba, below: Rgba) -> Rgba {
        let mix = |a: f32, b: f32| a * top.a + b * (1.0 - top.a);
        Rgba {
            r: mix(top.r, below.r),
            g: mix(top.g, below.g),
            b: mix(top.b, below.b),
            a: 1.0,
        }
    }

    fn contrast(a: Rgba, b: Rgba) -> f32 {
        let luminance = |c: Rgba| {
            let linear = |v: f32| {
                if v <= 0.040_45 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
        };
        let (l1, l2) = (luminance(a), luminance(b));
        (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
    }

    #[test]
    fn colours_are_read_from_hex() {
        let c = color(0xd9a94e, 0.5);
        assert_eq!((c.r * 255.0).round(), 217.0);
        assert_eq!((c.g * 255.0).round(), 169.0);
        assert_eq!((c.b * 255.0).round(), 78.0);
        assert_eq!(c.a, 0.5);
    }
}
