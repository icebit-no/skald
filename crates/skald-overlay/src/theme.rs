//! How each theme draws the same states: its type, colours and the way it makes a mark (docs/design.md,
//! Overlay; the drawings of round 2). Runepinne and Smidd jern look the same in light and dark mode;
//! System follows the system's appearance, and carves in the Viking themes' gold (D-68).

use gpui_kit::{FontWeight, Rgba};
use skald_core::config::OverlayTheme;

use crate::geometry::{H, MIDDLE};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Theme {
    #[default]
    Runepinne,
    SmiddJern,
    System,
}

impl Theme {
    /// The theme the pill is drawn in, or `None` for Usynlig, which shows nothing. A theme this version
    /// does not know is drawn as the default.
    pub fn of(theme: &OverlayTheme) -> Option<Theme> {
        match theme {
            OverlayTheme::Runepinne | OverlayTheme::Unknown(_) => Some(Theme::Runepinne),
            OverlayTheme::SmiddJern => Some(Theme::SmiddJern),
            OverlayTheme::System => Some(Theme::System),
            OverlayTheme::Usynlig => None,
        }
    }
}

pub(crate) struct Style {
    pub family: &'static str,
    pub size: f32,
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
    pub bar: Ink,
    /// A bar the chisel has passed before the text has arrived: a fresh cut.
    pub passed: Ink,
    pub rune: Ink,
    pub word_divider: Rgba,
    pub ember: Ember,
    pub chisel: Chisel,
    /// The chisel line's top and bottom.
    pub chisel_span: (f32, f32),
    pub plate: Plate,
}

/// How a mark is laid down.
pub(crate) enum Ink {
    /// In layers, lit from the top left: a cut with its wall, or gold beaten into iron.
    Layered(Vec<InkLayer>),
    /// One flat colour, the bar a rounded bar.
    Flat(Rgba),
}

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
}

pub(crate) enum Chisel {
    /// A bright line with a glow on either side.
    Glow,
    /// A light blade with a dark edge beside it.
    Knife,
    /// A plain line in one colour.
    Line(Rgba),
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
    /// The theme's style; `dark` is the system's appearance, which only System follows.
    pub fn of(theme: Theme, dark: bool) -> Style {
        match theme {
            Theme::Runepinne => runepinne(),
            Theme::SmiddJern => smidd_jern(),
            Theme::System => system(dark),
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
        strong: FontWeight::MEDIUM,
        baseline: MIDDLE + 4.8,
        digit: 7.4,
        colon: 3.6,
        pad: 27.0,
        text: color(0xede4d0, 1.0),
        quiet_text: color(0xc4b697, 1.0),
        text_shadow: Some(color(0x000000, 0.6)),
        bar: cut(0xdcc08a),
        passed: cut(0xf6e1b4),
        rune: cut(0xf6e1b4),
        word_divider: color(0xf6e1b4, 1.0),
        ember: Ember::Glowing {
            burnt_ring: Some(color(0x0c0602, 0.72)),
        },
        chisel: Chisel::Knife,
        chisel_span: (2.5, H - 4.5),
        plate: Plate::Oak,
    }
}

fn smidd_jern() -> Style {
    Style {
        family: ALEGREYA_SANS,
        size: 14.5,
        strong: FontWeight::MEDIUM,
        baseline: MIDDLE + 4.8,
        digit: 7.4,
        colon: 3.6,
        pad: 25.0,
        text: color(0xede4d0, 1.0),
        quiet_text: color(0xb5a98f, 1.0),
        text_shadow: Some(color(0x000000, 0.6)),
        bar: inlay(0xd3a349),
        passed: inlay(GOLD),
        rune: inlay(GOLD),
        word_divider: color(GOLD, 1.0),
        ember: Ember::Glowing { burnt_ring: None },
        chisel: Chisel::Glow,
        chisel_span: (5.0, H - 5.0),
        plate: Plate::Iron,
    }
}

/// macOS: a HUD capsule in the system's material, SF Pro 13 pt and the system's label colours. The chisel
/// line and the bars it has passed are the Viking themes' gold, not the system's accent (D-68). Windows 11
/// and Linux get their own looks in M4 and M5.
fn system(dark: bool) -> Style {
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
        strong: FontWeight::MEDIUM,
        baseline: MIDDLE + 4.6,
        digit: 8.0,
        colon: 3.6,
        pad: 25.0,
        text,
        quiet_text,
        text_shadow: None,
        bar: Ink::Flat(bar),
        passed: Ink::Flat(gold),
        rune: Ink::Flat(gold),
        word_divider: gold,
        ember: Ember::Flat { red },
        chisel: Chisel::Line(gold),
        chisel_span: (10.0, H - 10.0),
        plate: glass,
    }
}

impl Theme {
    /// System has no runes: the chisel line turns the bars it passes to gold.
    pub fn carves_runes(self) -> bool {
        self != Theme::System
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_configured_theme_is_drawn_and_an_unknown_one_as_the_default() {
        assert_eq!(Theme::of(&OverlayTheme::Runepinne), Some(Theme::Runepinne));
        assert_eq!(Theme::of(&OverlayTheme::SmiddJern), Some(Theme::SmiddJern));
        assert_eq!(Theme::of(&OverlayTheme::System), Some(Theme::System));
        assert_eq!(
            Theme::of(&OverlayTheme::Unknown("stein".into())),
            Some(Theme::Runepinne)
        );
        assert_eq!(Theme::of(&OverlayTheme::default()), Some(Theme::default()));
    }

    #[test]
    fn usynlig_is_drawn_in_no_theme() {
        assert_eq!(Theme::of(&OverlayTheme::Usynlig), None);
    }

    #[test]
    fn system_carves_in_gold_in_light_and_dark_mode() {
        for (dark, gold) in [(true, GOLD), (false, GOLD_ON_LIGHT)] {
            let gold = color(gold, 1.0);
            let style = Style::of(Theme::System, dark);
            assert!(matches!(style.chisel, Chisel::Line(line) if line == gold));
            assert!(matches!(style.passed, Ink::Flat(passed) if passed == gold));
        }
    }

    #[test]
    fn systems_gold_stands_out_from_its_glass() {
        // WCAG's 3:1 for a mark that must be seen, against the glass as the preview flattens it.
        for dark in [true, false] {
            let style = Style::of(Theme::System, dark);
            let (Chisel::Line(gold), Plate::Glass { material, tint, .. }) =
                (style.chisel, style.plate)
            else {
                panic!("System draws a line on glass");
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
