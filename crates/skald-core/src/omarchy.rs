//! Omarchy's current theme, whose colours the settings and first-run windows take on Omarchy (D-86).
//!
//! Omarchy keeps the theme in use in `~/.local/state/omarchy/current`: the theme's files in the folder
//! `theme`, its palette among them as `colors.toml`, and beside it `theme.name` and `theme.generation`.
//! `omarchy theme set` removes that folder, moves the new theme's in its place, and then writes the two
//! files, so a change shows in them once the new palette is there.
//!
//! A theme from before `colors.toml` had its own keys gets one written from its Alacritty colours, with
//! `color0` to `color15` in place of the named colours and no `mode`; each missing key falls back to the
//! nearest one the file has. A file without a readable background or foreground is no theme, and the windows
//! keep Skald's own colours.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::TomlError;
use crate::color::Rgb;
use crate::paths::Env;

/// Whether a theme is dark or light, as its `mode` says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Dark,
    Light,
}

/// A theme's palette, with every key filled in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub mode: Mode,
    pub accent: Rgb,
    pub selection: Rgb,
    pub muted: Rgb,
    pub background: Rgb,
    pub dark_background: Rgb,
    pub darker_background: Rgb,
    pub lighter_background: Rgb,
    pub foreground: Rgb,
    pub dark_foreground: Rgb,
    pub light_foreground: Rgb,
    pub bright_foreground: Rgb,
    pub red: Rgb,
    pub yellow: Rgb,
    pub orange: Rgb,
    pub green: Rgb,
    pub cyan: Rgb,
    pub blue: Rgb,
    pub magenta: Rgb,
    pub brown: Rgb,
    pub bright_red: Rgb,
    pub bright_yellow: Rgb,
    pub bright_green: Rgb,
    pub bright_cyan: Rgb,
    pub bright_blue: Rgb,
    pub bright_magenta: Rgb,
}

impl Theme {
    /// Reads a `colors.toml`. A key that is missing, or not a colour, takes the nearest key the file has.
    pub fn from_toml(text: &str) -> Result<Self, TomlError> {
        let table: toml::Table = toml::from_str(text).map_err(TomlError::new)?;
        let first = |keys: &[&str]| {
            keys.iter()
                .find_map(|key| table.get(*key)?.as_str().and_then(Rgb::parse))
        };
        let background = first(&["background", "color0"])
            .ok_or_else(|| TomlError::new("the theme names no background"))?;
        let foreground = first(&["foreground", "color7"])
            .ok_or_else(|| TomlError::new("the theme names no foreground"))?;
        let mode = match table.get("mode").and_then(toml::Value::as_str) {
            Some("dark") => Mode::Dark,
            Some("light") => Mode::Light,
            _ if background.is_dark() => Mode::Dark,
            _ => Mode::Light,
        };
        let dark_background = first(&["dark_background"]).unwrap_or(background);
        let accent = first(&["accent", "blue", "color4"]).unwrap_or(foreground);
        let red = first(&["red", "color1"]).unwrap_or(accent);
        let green = first(&["green", "color2"]).unwrap_or(accent);
        let yellow = first(&["yellow", "color3"]).unwrap_or(accent);
        let blue = first(&["blue", "color4"]).unwrap_or(accent);
        let magenta = first(&["magenta", "color5"]).unwrap_or(red);
        let cyan = first(&["cyan", "color6"]).unwrap_or(blue);
        let orange = first(&["orange"]).unwrap_or(red);
        Ok(Self {
            mode,
            accent,
            selection: first(&["selection", "lighter_background"])
                .unwrap_or(background.mix(foreground, 0.25)),
            muted: first(&["muted", "dark_foreground", "color8"])
                .unwrap_or(background.mix(foreground, 0.4)),
            background,
            dark_background,
            darker_background: first(&["darker_background"]).unwrap_or(dark_background),
            lighter_background: first(&["lighter_background"]).unwrap_or(background),
            foreground,
            dark_foreground: first(&["dark_foreground", "muted", "color8"])
                .unwrap_or(background.mix(foreground, 0.5)),
            light_foreground: first(&["light_foreground"]).unwrap_or(foreground),
            bright_foreground: first(&["bright_foreground", "color15"]).unwrap_or(foreground),
            red,
            yellow,
            orange,
            green,
            cyan,
            blue,
            magenta,
            brown: first(&["brown"]).unwrap_or(orange),
            bright_red: first(&["bright_red", "color9"]).unwrap_or(red),
            bright_yellow: first(&["bright_yellow", "color11"]).unwrap_or(yellow),
            bright_green: first(&["bright_green", "color10"]).unwrap_or(green),
            bright_cyan: first(&["bright_cyan", "color14"]).unwrap_or(cyan),
            bright_blue: first(&["bright_blue", "color12"]).unwrap_or(blue),
            bright_magenta: first(&["bright_magenta", "color13"]).unwrap_or(magenta),
        })
    }

    pub fn dark(&self) -> bool {
        self.mode == Mode::Dark
    }
}

/// Where Omarchy keeps the theme in use. Omarchy's own scripts write `$HOME/.local/state` whatever
/// `XDG_STATE_HOME` says, so this does too; `None` without a home folder.
pub fn current_dir(env: &Env) -> Option<PathBuf> {
    env.home
        .as_ref()
        .map(|home| home.join(".local/state/omarchy/current"))
}

/// A file's modification time and length, which tell a change without reading it.
type FileStamp = (SystemTime, u64);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Stamp {
    /// `theme.generation` and `theme.name`, which change when a theme is set.
    set: [Option<FileStamp>; 2],
    colors: Option<FileStamp>,
}

impl Stamp {
    fn of(dir: &Path) -> Self {
        let stamp = |name: &str| {
            let meta = fs::metadata(dir.join(name)).ok()?;
            Some((
                meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                meta.len(),
            ))
        };
        Self {
            set: [stamp("theme.generation"), stamp("theme.name")],
            colors: stamp("theme/colors.toml"),
        }
    }
}

/// Omarchy's current theme as last read, looked at again on demand: off Omarchy, the folder is not there
/// and there is never a theme.
#[derive(Debug)]
pub struct Watch {
    dir: PathBuf,
    stamp: Stamp,
    /// The palette's text as last read, so the same text again changes nothing.
    text: Option<String>,
    theme: Option<Theme>,
}

impl Watch {
    /// Reads the theme in `dir`, the folder [`current_dir`] names.
    pub fn new(dir: PathBuf) -> Self {
        let mut watch = Self {
            dir,
            stamp: Stamp::default(),
            text: None,
            theme: None,
        };
        watch.changed();
        watch
    }

    pub fn theme(&self) -> Option<&Theme> {
        self.theme.as_ref()
    }

    /// The theme again when another has been set or its palette has changed since the last look:
    /// `Some(None)` when there is no longer a palette Skald can read, and `None` when nothing changed. Two
    /// small files are looked at, and the palette is read only when one of them has changed.
    pub fn changed(&mut self) -> Option<Option<Theme>> {
        let stamp = Stamp::of(&self.dir);
        if stamp == self.stamp {
            return None;
        }
        let set = stamp.set != self.stamp.set;
        self.stamp = stamp;
        let text = fs::read_to_string(self.dir.join("theme/colors.toml")).ok();
        // `omarchy theme set` removes the theme's folder before the new one takes its place, and only
        // then writes the generation, so a palette gone meanwhile keeps the colours in use.
        if text.is_none() && !set && self.theme.is_some() {
            return None;
        }
        if text == self.text {
            return None;
        }
        let theme = text.as_deref().and_then(|text| Theme::from_toml(text).ok());
        self.text = text;
        if theme == self.theme {
            return None;
        }
        self.theme = theme;
        Some(theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Omarchy's Tokyo Night, as /usr/share/omarchy/themes/tokyo-night/colors.toml has it.
    const TOKYO_NIGHT: &str = r##"mode = "dark"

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

bright_red = "#ff7a93"
bright_yellow = "#ff9e64"
bright_green = "#b9f27c"
bright_cyan = "#0db9d7"
bright_blue = "#7da6ff"
bright_magenta = "#bb9af7"
"##;

    #[test]
    fn a_theme_reads_every_key() {
        let theme = Theme::from_toml(TOKYO_NIGHT).unwrap();
        assert_eq!(theme.mode, Mode::Dark);
        assert!(theme.dark());
        assert_eq!(theme.background, Rgb::from_hex(0x1a1b26));
        assert_eq!(theme.foreground, Rgb::from_hex(0xa9b1d6));
        assert_eq!(theme.accent, Rgb::from_hex(0x7aa2f7));
        assert_eq!(theme.selection, Rgb::from_hex(0x292e42));
        assert_eq!(theme.dark_foreground, Rgb::from_hex(0x565f89));
        assert_eq!(theme.orange, Rgb::from_hex(0xeb927b));
        assert_eq!(theme.bright_magenta, Rgb::from_hex(0xbb9af7));
    }

    #[test]
    fn a_missing_key_takes_the_nearest_one() {
        // As Omarchy's White, which has no orange and no brown.
        let theme = Theme::from_toml(
            "mode = \"light\"\nbackground = \"#ffffff\"\nforeground = \"#000000\"\nred = \"#2a2a2a\"\n",
        )
        .unwrap();
        assert_eq!(theme.mode, Mode::Light);
        assert_eq!(theme.orange, theme.red);
        assert_eq!(theme.brown, theme.red);
        assert_eq!(theme.accent, theme.foreground, "no accent and no blue");
        assert_eq!(theme.dark_background, theme.background);
        assert_eq!(theme.bright_red, theme.red);
        assert_eq!(theme.light_foreground, theme.foreground);
    }

    #[test]
    fn a_palette_written_from_alacritty_reads_its_numbered_colours() {
        // What `omarchy-theme-colors-from-alacritty` writes for a theme older than colors.toml's keys.
        let theme = Theme::from_toml(
            r##"accent = "#7aa2f7"
selection = "#c0caf5"
background = "#1a1b26"
foreground = "#c0caf5"
color0 = "#1a1b26"
color1 = "#f7768e"
color2 = "#9ece6a"
color3 = "#e0af68"
color4 = "#7aa2f7"
color5 = "#bb9af7"
color6 = "#7dcfff"
color7 = "#c0caf5"
color8 = "#414868"
color9 = "#ff899d"
"##,
        )
        .unwrap();
        assert_eq!(theme.mode, Mode::Dark, "told by the background");
        assert_eq!(theme.red, Rgb::from_hex(0xf7768e));
        assert_eq!(theme.green, Rgb::from_hex(0x9ece6a));
        assert_eq!(theme.cyan, Rgb::from_hex(0x7dcfff));
        assert_eq!(theme.dark_foreground, Rgb::from_hex(0x414868));
        assert_eq!(theme.bright_red, Rgb::from_hex(0xff899d));
        assert_eq!(theme.bright_green, theme.green);
    }

    #[test]
    fn a_palette_without_a_background_or_foreground_is_no_theme() {
        assert!(Theme::from_toml("foreground = \"#ffffff\"\n").is_err());
        assert!(Theme::from_toml("background = \"#000000\"\n").is_err());
        assert!(Theme::from_toml("background = \"black\"\nforeground = \"#fff\"\n").is_err());
        assert!(Theme::from_toml("background = \"#000\"\nforeground = ").is_err());
        let unknown_mode = Theme::from_toml(
            "mode = \"dim\"\nbackground = \"#fafafa\"\nforeground = \"#212121\"\n",
        );
        assert_eq!(unknown_mode.unwrap().mode, Mode::Light);
        let wrong_colour = Theme::from_toml(
            "background = \"#000\"\nforeground = \"#fff\"\naccent = \"blue\"\nblue = \"#00f\"\n",
        );
        assert_eq!(wrong_colour.unwrap().accent, Rgb::from_hex(0x0000ff));
    }

    #[test]
    fn omarchys_folder_is_under_home_whatever_xdg_says() {
        let env = Env {
            home: Some(PathBuf::from("/home/a")),
            xdg_state_home: Some(PathBuf::from("/elsewhere")),
            ..Env::default()
        };
        assert_eq!(
            current_dir(&env),
            Some(PathBuf::from("/home/a/.local/state/omarchy/current"))
        );
        assert_eq!(current_dir(&Env::default()), None);
    }

    /// A fresh folder of its own for one test, removed when dropped.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("skald-omarchy-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        /// What `omarchy theme set` does: the theme's folder replaced, then the generation and the name.
        fn set(&self, name: &str, colors: Option<&str>) {
            let theme = self.0.join("theme");
            let _ = fs::remove_dir_all(&theme);
            fs::create_dir_all(&theme).unwrap();
            if let Some(colors) = colors {
                fs::write(theme.join("colors.toml"), colors).unwrap();
            }
            let generation = format!("{name}-{:?}\n", SystemTime::now());
            fs::write(self.0.join("theme.generation"), generation).unwrap();
            fs::write(self.0.join("theme.name"), format!("{name}\n")).unwrap();
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const LIGHT: &str = "mode = \"light\"\nbackground = \"#eff1f5\"\nforeground = \"#4c4f69\"\n";

    #[test]
    fn off_omarchy_there_is_never_a_theme() {
        let scratch = Scratch::new("none");
        let mut watch = Watch::new(scratch.0.join("missing"));
        assert_eq!(watch.theme(), None);
        assert_eq!(watch.changed(), None);
    }

    #[test]
    fn a_theme_set_is_read_once_and_a_theme_without_a_palette_is_none() {
        let scratch = Scratch::new("set");
        scratch.set("tokyo-night", Some(TOKYO_NIGHT));
        let mut watch = Watch::new(scratch.0.clone());
        let tokyo = Theme::from_toml(TOKYO_NIGHT).unwrap();
        assert_eq!(watch.theme(), Some(&tokyo));
        assert_eq!(watch.changed(), None, "unchanged");

        scratch.set("catppuccin-latte", Some(LIGHT));
        let latte = Theme::from_toml(LIGHT).unwrap();
        assert_eq!(watch.changed(), Some(Some(latte)));
        assert_eq!(watch.changed(), None, "read once");

        scratch.set("catppuccin-latte", Some(LIGHT));
        assert_eq!(watch.changed(), None, "the same theme set again");

        scratch.set("osaka-jade", None);
        assert_eq!(watch.changed(), Some(None));
        assert_eq!(watch.theme(), None);

        scratch.set("tokyo-night", Some(TOKYO_NIGHT));
        assert_eq!(watch.changed(), Some(Some(tokyo)));
    }

    #[test]
    fn a_palette_gone_while_a_theme_is_set_keeps_the_colours_until_the_new_one_is_there() {
        let scratch = Scratch::new("swap");
        scratch.set("tokyo-night", Some(TOKYO_NIGHT));
        let mut watch = Watch::new(scratch.0.clone());
        fs::remove_dir_all(scratch.0.join("theme")).unwrap();
        assert_eq!(watch.changed(), None, "between the removal and the move");
        assert!(watch.theme().is_some());

        fs::create_dir_all(scratch.0.join("theme")).unwrap();
        fs::write(scratch.0.join("theme/colors.toml"), LIGHT).unwrap();
        let latte = Theme::from_toml(LIGHT).unwrap();
        assert_eq!(watch.changed(), Some(Some(latte)), "before the generation");
        scratch.set("catppuccin-latte", Some(LIGHT));
        assert_eq!(watch.changed(), None);
    }

    #[test]
    fn a_palette_that_cannot_be_read_is_no_theme() {
        let scratch = Scratch::new("broken");
        scratch.set("broken", Some("mode = \"dark\"\nbackground = "));
        let mut watch = Watch::new(scratch.0.clone());
        assert_eq!(watch.theme(), None);
        scratch.set("tokyo-night", Some(TOKYO_NIGHT));
        assert!(watch.changed().unwrap().is_some());
        scratch.set("broken", Some("background = \"#000\"\n"));
        assert_eq!(watch.changed(), Some(None));
    }
}
