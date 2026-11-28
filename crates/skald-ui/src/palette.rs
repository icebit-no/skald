//! The windows' colours: the identity's in dark mode (docs/design.md, Identity), and the same roles on light
//! ground in light mode, the linocut printed on paper, so a window follows the system as it switches. The
//! values are the sketch round's direction A, Linosnitt (D-62).

use gpui_kit::{Hsla, Rgba, WindowAppearance};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub ground: Hsla,
    pub surface: Hsla,
    /// Fields, buttons and the track of a progress bar.
    pub raised: Hsla,
    /// Rules and the lines between rows: ornament, not the edge of anything that can be used.
    pub line: Hsla,
    /// The edge of a field, button, switch or box that can be used, at least 3:1 against the ground.
    pub edge: Hsla,
    pub text: Hsla,
    pub quiet: Hsla,
    /// What cannot be chosen or done now.
    pub faint: Hsla,
    /// Buttons and what is chosen, as a fill; never text on light ground.
    pub gold: Hsla,
    /// The edge of a gold fill, and gold where it has to be seen as a line or a dot.
    pub gold_edge: Hsla,
    pub on_gold: Hsla,
    pub link: Hsla,
    /// What is done, as a tick or a word on the ground.
    pub done: Hsla,
    /// A warning or an error.
    pub ochre: Hsla,
    /// The paint in the chosen tab's rune.
    pub paint: Hsla,
    /// The rune echo beside a heading.
    pub rune: Hsla,
    /// The ring around what has the keyboard's focus.
    pub focus: Hsla,
    /// A switch's knob while it is off.
    pub thumb_off: Hsla,
    pub selection: Hsla,
}

impl Palette {
    pub fn of(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::light(),
        }
    }

    fn dark() -> Self {
        Self {
            dark: true,
            ground: color(0x12100d),  // soot
            surface: color(0x1b1813), // hearth
            raised: color(0x25211b),  // iron
            line: color(0x3a3329),    // seam
            edge: color(0x7d7363),
            text: color(0xede4d0),  // bone
            quiet: color(0xab9f88), // ash
            faint: color(0x948972),
            gold: color(0xd9a94e),
            gold_edge: color(0xf0c674),
            on_gold: color(0x1a1408),
            link: color(0xf0c674),
            done: color(0xd9a94e),
            // The lighter ochre stands out on dark ground.
            ochre: color(0xe2664e),
            paint: color(0xe2664e),
            rune: color(0xd9a94e),
            focus: color(0xf0c674),
            thumb_off: color(0xede4d0),
            selection: with_alpha(color(0xd9a94e), 0.35),
        }
    }

    /// The identity names no light ground; these are its bone and soot turned around, with the darker
    /// ochre, which reads on light ground. Gold stays a fill: as a line, a dot or text it takes a dark
    /// bronze.
    fn light() -> Self {
        Self {
            dark: false,
            ground: color(0xf3eee3),
            surface: color(0xfaf7f0),
            raised: color(0xffffff),
            line: color(0xd9cfbb),
            edge: color(0x8c8068),
            text: color(0x12100d),
            quiet: color(0x655b49),
            faint: color(0x766b58),
            gold: color(0xd9a94e),
            gold_edge: color(0x8a6417),
            on_gold: color(0x1a1408),
            // Gold is too light to read as text on light ground: links take soot, and what is done a
            // darker gold.
            link: color(0x12100d),
            done: color(0x9a6f1f),
            // The identity's darker ochre is 4.4:1 on this ground, a shade short for warnings in small
            // text; the rune's paint keeps it.
            ochre: color(0xbb3d2a),
            paint: color(0xc2412d),
            rune: color(0x9a6f14),
            focus: color(0x12100d),
            thumb_off: color(0xffffff),
            selection: with_alpha(color(0xd9a94e), 0.5),
        }
    }
}

fn color(rgb: u32) -> Hsla {
    Rgba {
        r: ((rgb >> 16) & 0xff) as f32 / 255.0,
        g: ((rgb >> 8) & 0xff) as f32 / 255.0,
        b: (rgb & 0xff) as f32 / 255.0,
        a: 1.0,
    }
    .into()
}

pub fn with_alpha(mut color: Hsla, alpha: f32) -> Hsla {
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG's contrast ratio between two opaque colours.
    fn contrast(a: Hsla, b: Hsla) -> f32 {
        fn luminance(color: Hsla) -> f32 {
            let rgba = color.to_rgb();
            let channel = |c: f32| {
                if c <= 0.03928 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(rgba.r) + 0.7152 * channel(rgba.g) + 0.0722 * channel(rgba.b)
        }
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn dark_mode_takes_the_identitys_colours() {
        let dark = Palette::of(WindowAppearance::Dark);
        assert!(dark.dark);
        assert_eq!(dark.ground, color(0x12100d));
        assert_eq!(dark.text, color(0xede4d0));
        assert_eq!(Palette::of(WindowAppearance::VibrantDark), dark);
    }

    #[test]
    fn light_mode_turns_ground_and_text_around() {
        let light = Palette::of(WindowAppearance::Light);
        assert!(!light.dark);
        assert_eq!(light.text, color(0x12100d));
        assert_eq!(light.gold, Palette::of(WindowAppearance::Dark).gold);
        assert_eq!(with_alpha(light.gold, 0.5).a, 0.5);
    }

    /// Text 4.5:1 on every surface it stands on; the edges of controls, the focus ring and the rune echo,
    /// which is ornament and not read, 3:1 (WCAG AA).
    #[test]
    fn text_edges_and_focus_have_enough_contrast_in_both_modes() {
        for palette in [
            Palette::of(WindowAppearance::Dark),
            Palette::of(WindowAppearance::Light),
        ] {
            for ground in [palette.ground, palette.surface, palette.raised] {
                for (name, text) in [
                    ("text", palette.text),
                    ("quiet", palette.quiet),
                    ("faint", palette.faint),
                    ("link", palette.link),
                    ("ochre", palette.ochre),
                ] {
                    let ratio = contrast(text, ground);
                    assert!(
                        ratio >= 4.5,
                        "{name} at {ratio:.2}:1, dark: {}",
                        palette.dark
                    );
                }
                for (name, edge) in [
                    ("edge", palette.edge),
                    ("gold edge", palette.gold_edge),
                    ("focus", palette.focus),
                    ("rune", palette.rune),
                ] {
                    let ratio = contrast(edge, ground);
                    assert!(
                        ratio >= 3.0,
                        "{name} at {ratio:.2}:1, dark: {}",
                        palette.dark
                    );
                }
            }
            let on_gold = contrast(palette.on_gold, palette.gold);
            assert!(on_gold >= 4.5, "text on gold at {on_gold:.2}:1");
        }
    }
}
