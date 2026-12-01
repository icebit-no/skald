//! The windows' colours: the identity's in dark mode (docs/design.md, Identity), and the same roles on light
//! ground in light mode, the linocut printed on paper, so a window follows the system as it switches. The
//! values are the sketch round's direction A, Linosnitt (D-62). On Omarchy the same roles take the current
//! theme's colours instead, held to the same contrast (D-86).

use gpui_kit::{Hsla, Rgba, WindowAppearance};
use skald_core::color::Rgb;
use skald_core::omarchy::Theme;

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

    /// The roles in an Omarchy theme's colours (D-86). Each takes the theme's colour for it as it is where
    /// that holds the role's contrast, and is moved only as far as it must otherwise: toward the theme's
    /// text, or toward black or white when even that falls short. The theme's `mode` decides dark or light.
    pub fn omarchy(theme: &Theme) -> Self {
        let dark = theme.dark();
        let ground = theme.background;
        // A dark theme's lighter background lifts what can be used off the ground, as Skald's own iron
        // does. A light theme's backgrounds are darker than its ground, so there the band and boxes sit a
        // shade darker and the fields are lighter still.
        let (surface, raised) = if dark {
            (
                ground.mix(theme.lighter_background, 0.5),
                theme.lighter_background,
            )
        } else {
            (theme.dark_background, ground.mix(Rgb::WHITE, 0.6))
        };
        let grounds = [ground, surface, raised];
        let text = theme
            .foreground
            .with_contrast(&grounds, TEXT, theme.foreground);
        let readable = |color: Rgb| color.with_contrast(&grounds, TEXT, text);
        let visible = |color: Rgb| color.with_contrast(&grounds, EDGE, text);
        // A step under the text in a theme whose text stands under about 7:1, so it never matches it.
        let quiet_contrast = QUIET.min(text.least_contrast(&grounds) * 0.85).max(TEXT);
        let quiet = theme
            .dark_foreground
            .with_contrast(&grounds, quiet_contrast, text);
        // The line between the ground and the quiet text where it is just readable.
        let faint = ground.with_contrast(&grounds, TEXT, quiet);
        let line = if (LINE.0..=LINE.1).contains(&theme.selection.contrast(ground)) {
            theme.selection
        } else {
            ground.with_contrast(&[ground], LINE.0 + 0.25, text)
        };
        let gold = theme.accent;
        // Gold where it has to be seen as a line or a dot, as the focus ring and the rune echo.
        let gold_line = visible(gold);
        let on_gold = [ground, text]
            .into_iter()
            .max_by(|a, b| a.contrast(gold).total_cmp(&b.contrast(gold)))
            .unwrap_or(text);
        let on_gold = on_gold.with_contrast(&[gold], TEXT, on_gold);
        let selection = if text.contrast(theme.selection) >= TEXT {
            from(theme.selection)
        } else {
            with_alpha(from(gold), 0.35)
        };
        Self {
            dark,
            ground: from(ground),
            surface: from(surface),
            raised: from(raised),
            line: from(line),
            edge: from(visible(theme.muted)),
            text: from(text),
            quiet: from(quiet),
            faint: from(faint),
            gold: from(gold),
            gold_edge: from(gold_line),
            on_gold: from(on_gold),
            link: from(readable(gold)),
            done: from(readable(theme.green)),
            ochre: from(readable(theme.orange)),
            paint: from(theme.orange),
            rune: from(gold_line),
            focus: from(gold_line),
            thumb_off: from(if dark { text } else { raised }),
            selection,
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

/// Text's least contrast on every ground it stands on (WCAG AA).
const TEXT: f32 = 4.5;
/// The edge of what can be used, the focus ring and the rune echo (WCAG AA for non-text).
const EDGE: f32 = 3.0;
/// Secondary text, a step under the text so the faint one has room below it, as in Skald's own palette.
const QUIET: f32 = 6.0;
/// How far a rule may stand from the ground: seen, but ornament, not an edge.
const LINE: (f32, f32) = (1.25, 2.2);

fn from(rgb: Rgb) -> Hsla {
    color(rgb.to_hex())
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

    /// The colour as the palette was given it: every role comes from a colour of whole bytes.
    fn rgb(color: Hsla) -> Rgb {
        let rgba = color.to_rgb();
        let byte = |c: f32| (c * 255.0).round().clamp(0.0, 255.0) as u8;
        Rgb::new(byte(rgba.r), byte(rgba.g), byte(rgba.b))
    }

    /// WCAG's contrast ratio between two opaque colours.
    fn contrast(a: Hsla, b: Hsla) -> f32 {
        rgb(a).contrast(rgb(b))
    }

    /// Text 4.5:1 on every surface it stands on; the edges of controls, the focus ring and the rune echo,
    /// which is ornament and not read, 3:1 (WCAG AA); and text on gold 4.5:1.
    fn assert_the_rules(palette: &Palette, name: &str) {
        for ground in [palette.ground, palette.surface, palette.raised] {
            for (role, text) in [
                ("text", palette.text),
                ("quiet", palette.quiet),
                ("faint", palette.faint),
                ("link", palette.link),
                ("ochre", palette.ochre),
            ] {
                let ratio = contrast(text, ground);
                assert!(ratio >= 4.5, "{name}: {role} at {ratio:.2}:1");
            }
            for (role, edge) in [
                ("edge", palette.edge),
                ("gold edge", palette.gold_edge),
                ("focus", palette.focus),
                ("rune", palette.rune),
            ] {
                let ratio = contrast(edge, ground);
                assert!(ratio >= 3.0, "{name}: {role} at {ratio:.2}:1");
            }
        }
        let on_gold = contrast(palette.on_gold, palette.gold);
        assert!(on_gold >= 4.5, "{name}: text on gold at {on_gold:.2}:1");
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

    #[test]
    fn text_edges_and_focus_have_enough_contrast_in_both_modes() {
        assert_the_rules(&Palette::of(WindowAppearance::Dark), "dark");
        assert_the_rules(&Palette::of(WindowAppearance::Light), "light");
    }

    /// Omarchy's Tokyo Night, Catppuccin Latte and White as /usr/share/omarchy/themes has them, less their
    /// bright colours, so the rules are checked on a machine without Omarchy too: dark, light, and light
    /// in greys only.
    const SAMPLES: [(&str, &str); 3] = [
        (
            "tokyo-night",
            r##"mode = "dark"
accent = "#7aa2f7"
selection = "#292e42"
muted = "#414868"
background = "#1a1b26"
dark_background = "#13141c"
darker_background = "#0e0e14"
lighter_background = "#24283b"
foreground = "#a9b1d6"
dark_foreground = "#565f89"
light_foreground = "#b4bee6"
bright_foreground = "#c0caf5"
red = "#f7768e"
yellow = "#e0af68"
orange = "#eb927b"
green = "#9ece6a"
cyan = "#449dab"
blue = "#7aa2f7"
magenta = "#ad8ee6"
brown = "#75493d"
"##,
        ),
        (
            "catppuccin-latte",
            r##"mode = "light"
accent = "#1e66f5"
selection = "#ccd0da"
muted = "#acb0be"
background = "#eff1f5"
dark_background = "#e3e4e8"
darker_background = "#d7d8dc"
lighter_background = "#dce0e8"
foreground = "#4c4f69"
dark_foreground = "#9ca0b0"
light_foreground = "#5c5f77"
bright_foreground = "#4c4f69"
red = "#d20f39"
yellow = "#df8e1d"
orange = "#d84e2b"
green = "#40a02b"
cyan = "#179299"
blue = "#1e66f5"
magenta = "#ea76cb"
brown = "#6c2715"
"##,
        ),
        (
            "white",
            r##"mode = "light"
accent = "#6e6e6e"
selection = "#c0c0c0"
muted = "#808080"
background = "#ffffff"
dark_background = "#f5f5f5"
darker_background = "#e8e8e8"
lighter_background = "#c0c0c0"
foreground = "#000000"
dark_foreground = "#c0c0c0"
light_foreground = "#000000"
bright_foreground = "#000000"
red = "#2a2a2a"
yellow = "#4a4a4a"
green = "#3a3a3a"
cyan = "#3e3e3e"
blue = "#1a1a1a"
magenta = "#2e2e2e"
"##,
        ),
    ];

    /// Every theme Omarchy ships with a palette, when this machine has Omarchy, and the samples.
    fn omarchy_themes() -> Vec<(String, Theme)> {
        let mut themes: Vec<(String, Theme)> = SAMPLES
            .iter()
            .map(|(name, text)| (format!("sample {name}"), Theme::from_toml(text).unwrap()))
            .collect();
        if let Ok(folders) = std::fs::read_dir("/usr/share/omarchy/themes") {
            let mut found: Vec<_> = folders
                .filter_map(|folder| {
                    let folder = folder.ok()?.path();
                    let text = std::fs::read_to_string(folder.join("colors.toml")).ok()?;
                    let name = folder.file_name()?.to_string_lossy().into_owned();
                    let theme =
                        Theme::from_toml(&text).unwrap_or_else(|error| panic!("{name}: {error}"));
                    Some((name, theme))
                })
                .collect();
            found.sort_by(|a, b| a.0.cmp(&b.0));
            themes.extend(found);
        }
        themes
    }

    #[test]
    fn every_omarchy_theme_keeps_the_rules_and_its_mode() {
        for (name, theme) in omarchy_themes() {
            let palette = Palette::omarchy(&theme);
            assert_eq!(palette.dark, theme.dark(), "{name}");
            assert_the_rules(&palette, &name);
            // Skald's own light palette draws what is done in a gold short of this; a theme's green is
            // held to it.
            for ground in [palette.ground, palette.surface, palette.raised] {
                let done = contrast(palette.done, ground);
                assert!(done >= 4.5, "{name}: done at {done:.2}:1");
            }
            let line = contrast(palette.line, palette.ground);
            assert!(
                (LINE.0..=LINE.1).contains(&line),
                "{name}: a rule at {line:.2}:1"
            );
            assert!(
                contrast(palette.faint, palette.ground) <= contrast(palette.quiet, palette.ground),
                "{name}: faint stands out more than quiet"
            );
            eprintln!(
                "{name:<20} text {:>5.2} quiet {:>5.2} faint {:>5.2} edge {:>5.2} link {:>5.2} \
                 ochre {:>5.2} done {:>5.2} on gold {:>5.2} line {:>4.2}",
                contrast(palette.text, palette.ground),
                contrast(palette.quiet, palette.ground),
                contrast(palette.faint, palette.ground),
                contrast(palette.edge, palette.ground),
                contrast(palette.link, palette.ground),
                contrast(palette.ochre, palette.ground),
                contrast(palette.done, palette.ground),
                contrast(palette.on_gold, palette.gold),
                line,
            );
        }
    }

    #[test]
    fn an_omarchy_theme_keeps_its_own_colours_where_they_hold() {
        let theme = Theme::from_toml(SAMPLES[0].1).unwrap();
        let palette = Palette::omarchy(&theme);
        assert!(palette.dark);
        assert_eq!(palette.ground, color(0x1a1b26));
        assert_eq!(palette.raised, color(0x24283b));
        assert_eq!(palette.text, color(0xa9b1d6));
        assert_eq!(palette.gold, color(0x7aa2f7));
        assert_eq!(palette.link, color(0x7aa2f7));
        assert_eq!(palette.done, color(0x9ece6a));
        assert_eq!(palette.selection, color(0x292e42));
        assert_eq!(palette.line, color(0x292e42));
        assert_eq!(
            palette.on_gold,
            color(0x1a1b26),
            "the ground reads on the accent"
        );
        // The comment grey is 2.5:1 on the ground; quiet text takes it up toward the text.
        assert_ne!(palette.quiet, color(0x565f89));

        let latte = Palette::omarchy(&Theme::from_toml(SAMPLES[1].1).unwrap());
        assert!(!latte.dark);
        assert_eq!(latte.ground, color(0xeff1f5));
        assert_eq!(latte.surface, color(0xe3e4e8));
    }

    #[test]
    fn a_palette_written_from_alacritty_keeps_the_rules_too() {
        // `omarchy-theme-colors-from-alacritty` makes the selection the foreground when the terminal
        // names none, which as a rule or behind selected text would not do.
        let theme = Theme::from_toml(
            "background = \"#282c34\"\nforeground = \"#abb2bf\"\nselection = \"#abb2bf\"\n\
             accent = \"#61afef\"\ncolor1 = \"#e06c75\"\ncolor2 = \"#98c379\"\ncolor8 = \"#545862\"\n",
        )
        .unwrap();
        let palette = Palette::omarchy(&theme);
        assert!(palette.dark);
        assert_the_rules(&palette, "from alacritty");
        assert!(contrast(palette.line, palette.ground) <= LINE.1);
        assert!(palette.selection.a < 1.0, "the accent, see-through");
    }
}
