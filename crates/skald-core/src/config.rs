//! The configuration: everything the settings window and `skald` can change, as one TOML document. Both
//! read it with [`Config::from_toml`] and write it with [`Config::to_toml`], so they change the same file
//! under the same rules.
//!
//! The file changes only when a setting does, never after a take: the command line and a person's editor
//! share it, and a write per take would race both. What a take changes, the history and how often each
//! correction applied, is kept apart from it.
//!
//! # Older and newer files
//!
//! - **A missing key takes its default**, at every level, so a file written by an older Skald loads.
//! - **A key this version does not know is kept**: it is read, has no effect, and is written back as it
//!   was, at the top, in a section and in each correction, so an older Skald that saves its settings does
//!   not delete those of a newer one. Comments are not kept.
//! - **A hold key, theme, sound set or model this version does not know is kept as written**, for the same
//!   reason: [`HoldKey::Unknown`], [`OverlayTheme::Unknown`], [`SoundSet::Unknown`], and the model's id as a
//!   string. So is a number of texts to keep that the window does not offer.
//! - **Updating by itself needs the release check** (D-107): a file read with `check_for_new_versions` off
//!   has `update_automatically` off, whatever it says, so a file an older Skald wrote with the check turned
//!   off keeps every Skald off the network.
//! - **A key keeps its type for good.** A setting that needs another type gets a new key, so a value of the
//!   wrong type is a mistake in the file: loading fails and says which key, rather than putting a default
//!   in place of what the user chose.
//!
//! An empty text is the default configuration.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::TomlError;
use crate::corrections::Corrections;
use crate::history;
pub use crate::hold_key::HoldKey;
use crate::silence::Silence;
use crate::vocabulary::Vocabulary;

/// The id of the model a new configuration uses.
pub const DEFAULT_MODEL: &str = "nb-whisper-large";

/// The minutes without a take that «Frigjør minnet når Skald ikke er brukt på» offers, in the settings
/// window's order; 0 is «Aldri» (D-111).
pub const FREE_MEMORY_AFTER: [u32; 5] = [15, 30, 60, 240, 0];

/// The minutes a new configuration has, and a file older than the key.
pub const DEFAULT_FREE_MEMORY_AFTER: u32 = 60;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub hold_key: HoldKey,
    pub language: Language,
    /// Microphone names in the user's order; the first one connected is used.
    pub microphones: Vec<String>,
    /// The microphone chosen in the menu or with `skald mic use`: it goes ahead of the order while it is
    /// connected, until «Bruk den første som er koblet til» clears it (D-20). Absent from the file when unset.
    pub pinned_microphone: Option<String>,
    /// The speech model's id. Any id is accepted, so a model only a newer Skald offers survives a save.
    pub model: String,
    /// «Kopier også teksten til utklippstavlen»: leave the inserted text on the clipboard instead of
    /// putting the previous clipboard back (D-9).
    pub copy_to_clipboard: bool,
    pub start_at_login: bool,
    /// «Se etter nye versjoner», Om's switch where Skald does not update itself: ask GitHub once a day
    /// whether a newer release is out, and say so in Om and the menu (D-98, D-107). Off, Skald makes no
    /// request by itself, and does not update itself either. Set it with
    /// [`Config::set_check_for_new_versions`].
    pub check_for_new_versions: bool,
    /// «Oppdater Skald automatisk», Om's switch where Skald can replace itself: ask GitHub once a day, download
    /// a newer release and install it when Skald restarts, quits or is idle (D-99, D-107). Off, such a Skald
    /// makes no request by itself. Never on while `check_for_new_versions` is off; set it with
    /// [`Config::set_update_automatically`].
    pub update_automatically: bool,
    /// The key the sounds had before `sound_set`: written from it, true unless the set is off, so an older
    /// Skald honours off, and read only from a file without `sound_set` (D-64). Set with
    /// [`Config::set_sound_set`].
    sounds: bool,
    /// The set whose sounds play, or `off` (D-64). Missing only from a file older than the key, where
    /// `sounds` decides; [`Config::from_toml`] fills it in from there, so it is written from then on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sound_set: Option<SoundSet>,
    /// The set chosen before the sounds were turned off, which turning them on brings back (D-77). Written
    /// only while `sound_set` is `off`, so `sound_set` alone still says what plays to every Skald that reads
    /// it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_sound_set: Option<SoundSet>,
    /// «Overleggets utseende» (D-24, D-65).
    pub overlay_theme: OverlayTheme,
    /// How many of the latest texts are kept: one of [`history::SIZES`], 5 in a file older than the key
    /// (D-79). Any other number is kept as written, and that many texts are kept, at most
    /// [`history::MOST`].
    pub history_size: u32,
    /// «Frigjør minnet når Skald ikke er brukt på»: the minutes without a take after which the speech model
    /// leaves memory, until the next take loads it again; 0 keeps it there (D-111). One of
    /// [`FREE_MEMORY_AFTER`]; any other number is kept as written and counts as that many minutes.
    pub free_memory_after: u32,
    pub vocabulary: Vocabulary,
    pub corrections: Corrections,
    pub silence: Silence,
    #[serde(flatten)]
    unknown: toml::Table,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hold_key: HoldKey::default(),
            language: Language::default(),
            microphones: Vec::new(),
            pinned_microphone: None,
            model: DEFAULT_MODEL.to_owned(),
            copy_to_clipboard: false,
            start_at_login: false,
            check_for_new_versions: true,
            update_automatically: true,
            sounds: true,
            sound_set: Some(SoundSet::default()),
            last_sound_set: None,
            overlay_theme: OverlayTheme::default(),
            history_size: history::DEFAULT_SIZE,
            free_memory_after: DEFAULT_FREE_MEMORY_AFTER,
            vocabulary: Vocabulary::default(),
            corrections: Corrections::default(),
            silence: Silence::default(),
            unknown: toml::Table::new(),
        }
    }
}

impl Config {
    pub fn from_toml(text: &str) -> Result<Self, TomlError> {
        let mut config: Self =
            toml::from_str(text).map_err(|error| TomlError::reading(&error, text))?;
        config.sound_set = Some(config.sound_set());
        config.update_automatically &= config.check_for_new_versions;
        Ok(config)
    }

    /// Turns «Se etter nye versjoner» on or off. Off turns `update_automatically` off too, since updating by
    /// itself needs the check (D-107).
    pub fn set_check_for_new_versions(&mut self, on: bool) {
        self.check_for_new_versions = on;
        self.update_automatically &= on;
    }

    /// Turns «Oppdater Skald automatisk» on or off. On turns `check_for_new_versions` on too, since updating
    /// by itself needs the check (D-107).
    pub fn set_update_automatically(&mut self, on: bool) {
        self.update_automatically = on;
        self.check_for_new_versions |= on;
    }

    /// Whether Skald asks GitHub once a day by itself (D-107). Where it `updates_itself`, that is «Oppdater
    /// Skald automatisk», Om's switch there; elsewhere «Se etter nye versjoner», Om's switch there.
    pub fn checks_daily(&self, updates_itself: bool) -> bool {
        if updates_itself {
            self.updates_by_itself()
        } else {
            self.check_for_new_versions
        }
    }

    /// Whether a Skald that can replace itself downloads the release its daily check finds (D-99): both keys
    /// on, which reading the file and the setters keep in step.
    pub fn updates_by_itself(&self) -> bool {
        self.update_automatically && self.check_for_new_versions
    }

    /// How long Skald goes without a take before the speech model leaves memory; `None` for never (D-111).
    pub fn frees_memory_after(&self) -> Option<Duration> {
        (self.free_memory_after > 0)
            .then(|| Duration::from_secs(u64::from(self.free_memory_after) * 60))
    }

    /// The sound set chosen, as written: a set only a newer Skald knows stays [`SoundSet::Unknown`]. A file
    /// older than `sound_set` has the system's sounds, or none where `sounds` is false.
    pub fn sound_set(&self) -> SoundSet {
        self.sound_set.clone().unwrap_or(if self.sounds {
            SoundSet::System
        } else {
            SoundSet::Off
        })
    }

    /// The set whose sounds play: the one chosen, or for a set this version does not know, the system's, or
    /// none where `sounds` is false. Never [`SoundSet::Unknown`].
    pub fn played_sound_set(&self) -> SoundSet {
        match self.sound_set() {
            SoundSet::Unknown(_) if self.sounds => SoundSet::System,
            SoundSet::Unknown(_) => SoundSet::Off,
            set => set,
        }
    }

    /// Chooses the sound set, and `sounds` with it, so an older Skald honours off. Turning the sounds off
    /// keeps the set chosen before, for [`Config::sound_set_to_bring_back`].
    pub fn set_sound_set(&mut self, set: SoundSet) {
        let before = self.sound_set();
        self.sounds = set != SoundSet::Off;
        if set == SoundSet::Off {
            if before != SoundSet::Off {
                self.last_sound_set = Some(before);
            }
        } else {
            self.last_sound_set = None;
        }
        self.sound_set = Some(set);
    }

    /// Whether any sound plays: what «Spill av lyd når opptaket starter og slutter» shows (D-77).
    pub fn sounds_on(&self) -> bool {
        self.played_sound_set() != SoundSet::Off
    }

    /// The set turning the sounds on chooses: the one chosen before they were turned off, or the system's
    /// where none was. While the sounds are on, the set chosen.
    pub fn sound_set_to_bring_back(&self) -> SoundSet {
        match self.sound_set() {
            SoundSet::Off => self
                .last_sound_set
                .clone()
                .filter(|set| *set != SoundSet::Off)
                .unwrap_or_default(),
            set => set,
        }
    }

    /// Writes every setting, the defaults included, so the file shows what can be set.
    pub fn to_toml(&self) -> Result<String, TomlError> {
        toml::to_string(self).map_err(TomlError::new)
    }
}

/// How the overlay looks; the states and their texts are the same in every theme that shows them (D-24).
/// Usynlig shows none of them (D-65). Usynlig was called Gjennomsiktig (D-68); Rund is the look System had
/// until each system got its own (D-87), and was called Kjedelig before that, so `kjedelig` is read as Rund.
/// The old words are still read.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum OverlayTheme {
    /// `runepinne`
    #[default]
    Runepinne,
    /// `smidd-jern`
    SmiddJern,
    /// `rund`, read from `kjedelig` too: a capsule in the system's material, the look System had before
    /// D-87.
    Rund,
    /// `system`: each system's own look; on Omarchy the current theme's (D-87).
    System,
    /// `usynlig`, read from `gjennomsiktig` and nynorsk `usynleg` too: the overlay shows nothing; the
    /// sounds and the menu bar item's dots tell the state.
    Usynlig,
    /// A theme this version does not know, written by a newer Skald, kept as written; drawn as the default.
    Unknown(String),
}

impl From<String> for OverlayTheme {
    fn from(name: String) -> Self {
        match name.as_str() {
            "runepinne" => Self::Runepinne,
            "smidd-jern" => Self::SmiddJern,
            "rund" | "kjedelig" => Self::Rund,
            "system" => Self::System,
            "usynlig" | "usynleg" | "gjennomsiktig" => Self::Usynlig,
            _ => Self::Unknown(name),
        }
    }
}

impl OverlayTheme {
    /// The theme's name as a user reads it, in `language` (D-66): the same in both standards, but Usynlig,
    /// which is Usynleg in nynorsk. A theme from a newer Skald is drawn as Runepinne and named so.
    pub fn label_in(&self, language: Language) -> &'static str {
        match self {
            Self::Runepinne | Self::Unknown(_) => language.pick("Runepinne", "Runepinne"),
            Self::SmiddJern => language.pick("Smidd jern", "Smidd jern"),
            Self::Rund => language.pick("Rund", "Rund"),
            Self::System => language.pick("System", "System"),
            Self::Usynlig => language.pick("Usynlig", "Usynleg"),
        }
    }
}

impl From<OverlayTheme> for String {
    fn from(theme: OverlayTheme) -> Self {
        match theme {
            OverlayTheme::Runepinne => "runepinne".to_owned(),
            OverlayTheme::SmiddJern => "smidd-jern".to_owned(),
            OverlayTheme::Rund => "rund".to_owned(),
            OverlayTheme::System => "system".to_owned(),
            OverlayTheme::Usynlig => "usynlig".to_owned(),
            OverlayTheme::Unknown(name) => name,
        }
    }
}

/// The sounds as a take starts and ends: none, the system's, or one of Skald's own sets (D-64).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum SoundSet {
    /// `off`
    Off,
    /// `system`: the system's own sounds, Tink and Pop on macOS.
    #[default]
    System,
    /// `runepinne`
    Runepinne,
    /// `smidd-jern`
    SmiddJern,
    /// `tromme`
    Tromme,
    /// A set this version does not know, written by a newer Skald or one this version no longer has, as
    /// `lur` (D-69), kept as written; it plays as [`Config::played_sound_set`] says.
    Unknown(String),
}

impl SoundSet {
    /// Every set this version knows, in the settings window's order.
    pub const ALL: [SoundSet; 5] = [
        SoundSet::Off,
        SoundSet::System,
        SoundSet::Runepinne,
        SoundSet::SmiddJern,
        SoundSet::Tromme,
    ];

    /// The name the file writes.
    pub fn name(&self) -> &str {
        match self {
            Self::Off => "off",
            Self::System => "system",
            Self::Runepinne => "runepinne",
            Self::SmiddJern => "smidd-jern",
            Self::Tromme => "tromme",
            Self::Unknown(name) => name,
        }
    }
}

impl From<String> for SoundSet {
    fn from(name: String) -> Self {
        match Self::ALL.into_iter().find(|set| set.name() == name) {
            Some(set) => set,
            None => Self::Unknown(name),
        }
    }
}

impl From<SoundSet> for String {
    fn from(set: SoundSet) -> Self {
        set.name().to_owned()
    }
}

/// The written standard of the text, and of the windows, the menu and the overlay: Norwegian only (D-6,
/// D-66).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// `bokmal`; `bokmål` is read as well.
    #[default]
    #[serde(alias = "bokmål")]
    Bokmal,
    Nynorsk,
}

impl Language {
    /// Of a text written in both standards, the one this language reads (D-66). Every text the windows,
    /// the menu and the overlay show is written as a pair where it is used, so none can lack its nynorsk
    /// form:
    ///
    /// ```
    /// # use skald_core::config::Language;
    /// let language = Language::Nynorsk;
    /// assert_eq!(language.pick("Innstillinger …", "Innstillingar …"), "Innstillingar …");
    /// ```
    ///
    /// A text built from parts picks whole sentences, with the parts set into each, since word order and
    /// endings differ between the two.
    pub fn pick<T>(self, bokmal: T, nynorsk: T) -> T {
        match self {
            Self::Bokmal => bokmal,
            Self::Nynorsk => nynorsk,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_pin_and_the_theme_round_trip_and_an_unset_pin_is_left_out() {
        let config = Config {
            pinned_microphone: Some("HyperX QuadCast".to_owned()),
            overlay_theme: OverlayTheme::SmiddJern,
            ..Config::default()
        };
        let text = config.to_toml().unwrap();
        assert!(text.contains("pinned_microphone = \"HyperX QuadCast\""));
        assert!(text.contains("overlay_theme = \"smidd-jern\""));
        assert_eq!(Config::from_toml(&text).unwrap(), config);
        assert!(
            !Config::default()
                .to_toml()
                .unwrap()
                .contains("pinned_microphone")
        );
    }

    #[test]
    fn a_theme_is_named_alike_in_both_standards_but_usynlig() {
        let named = |theme: OverlayTheme| {
            (
                theme.label_in(Language::Bokmal),
                theme.label_in(Language::Nynorsk),
            )
        };
        assert_eq!(named(OverlayTheme::Runepinne), ("Runepinne", "Runepinne"));
        assert_eq!(named(OverlayTheme::SmiddJern), ("Smidd jern", "Smidd jern"));
        assert_eq!(named(OverlayTheme::Rund), ("Rund", "Rund"));
        assert_eq!(named(OverlayTheme::System), ("System", "System"));
        assert_eq!(named(OverlayTheme::Usynlig), ("Usynlig", "Usynleg"));
        assert_eq!(
            named(OverlayTheme::Unknown("nordlys".into())),
            ("Runepinne", "Runepinne"),
            "drawn as the default, so named as it"
        );
    }

    #[test]
    fn a_pair_of_texts_gives_the_one_the_language_reads() {
        assert_eq!(Language::Bokmal.pick("ikke", "ikkje"), "ikke");
        assert_eq!(Language::Nynorsk.pick("ikke", "ikkje"), "ikkje");
        let key = "⌘";
        let said = |language: Language| {
            language.pick(
                format!("Hold {key} for å snakke"),
                format!("Hald {key} for å snakke"),
            )
        };
        assert_eq!(said(Language::Nynorsk), "Hald ⌘ for å snakke");
        assert_eq!(said(Language::default()), "Hold ⌘ for å snakke");
    }

    #[test]
    fn every_theme_round_trips_by_its_name() {
        for (theme, name) in [
            (OverlayTheme::Runepinne, "runepinne"),
            (OverlayTheme::SmiddJern, "smidd-jern"),
            (OverlayTheme::Rund, "rund"),
            (OverlayTheme::System, "system"),
            (OverlayTheme::Usynlig, "usynlig"),
        ] {
            let config = Config {
                overlay_theme: theme,
                ..Config::default()
            };
            let text = config.to_toml().unwrap();
            assert!(
                text.contains(&format!("overlay_theme = \"{name}\"")),
                "{text}"
            );
            assert_eq!(Config::from_toml(&text).unwrap(), config);
        }
    }

    #[test]
    fn the_old_theme_names_are_read_and_the_next_save_writes_the_new_ones() {
        for (old, theme, new) in [
            // Kjedelig named the capsule that is Rund now, not each system's own look (D-87).
            ("kjedelig", OverlayTheme::Rund, "rund"),
            ("gjennomsiktig", OverlayTheme::Usynlig, "usynlig"),
            ("usynleg", OverlayTheme::Usynlig, "usynlig"),
        ] {
            let config = Config::from_toml(&format!("overlay_theme = \"{old}\"")).unwrap();
            assert_eq!(config.overlay_theme, theme, "{old}");
            let text = config.to_toml().unwrap();
            assert!(
                text.contains(&format!("overlay_theme = \"{new}\"")),
                "{text}"
            );
            assert!(!text.contains(old), "{text}");
        }
    }

    #[test]
    fn a_theme_from_a_newer_skald_is_kept_as_written() {
        let config = Config::from_toml("overlay_theme = \"nordlys\"").unwrap();
        assert_eq!(
            config.overlay_theme,
            OverlayTheme::Unknown("nordlys".to_owned())
        );
        assert!(
            config
                .to_toml()
                .unwrap()
                .contains("overlay_theme = \"nordlys\"")
        );
    }

    #[test]
    fn an_empty_file_is_the_default() {
        assert_eq!(Config::from_toml("").unwrap(), Config::default());
    }

    #[test]
    fn the_default_has_no_words_of_anyone() {
        let config = Config::default();
        assert!(config.vocabulary.sentence.is_empty());
        assert!(config.vocabulary.words.is_empty());
        assert!(config.corrections.rules.is_empty());
        assert!(config.microphones.is_empty());
        assert!(!config.copy_to_clipboard);
        assert_eq!(config.sound_set(), SoundSet::System);
        assert!(config.sounds);
        assert_eq!(config.language, Language::Bokmal);
        assert_eq!(config.model, DEFAULT_MODEL);
        assert_eq!(config.history_size, 5);
    }

    #[test]
    fn the_time_before_memory_is_freed_round_trips_and_an_older_file_has_an_hour() {
        for minutes in FREE_MEMORY_AFTER {
            let config = Config {
                free_memory_after: minutes,
                ..Config::default()
            };
            let text = config.to_toml().unwrap();
            assert!(
                text.lines()
                    .any(|line| line == format!("free_memory_after = {minutes}")),
                "{text}"
            );
            assert_eq!(Config::from_toml(&text).unwrap(), config);
        }
        let older = Config::from_toml("history_size = 3").unwrap();
        assert_eq!(older.free_memory_after, 60);
        assert_eq!(older.frees_memory_after(), Some(Duration::from_secs(3600)));
        let by_hand = Config::from_toml("free_memory_after = 90").unwrap();
        assert_eq!(
            by_hand.frees_memory_after(),
            Some(Duration::from_secs(5400)),
            "a number the window does not offer counts as it stands"
        );
        let never = Config::from_toml("free_memory_after = 0").unwrap();
        assert_eq!(never.frees_memory_after(), None);
    }

    #[test]
    fn the_number_of_texts_round_trips_and_an_older_file_keeps_five() {
        for size in history::SIZES {
            let config = Config {
                history_size: size,
                ..Config::default()
            };
            let text = config.to_toml().unwrap();
            assert!(
                text.lines()
                    .any(|line| line == format!("history_size = {size}")),
                "{text}"
            );
            assert_eq!(Config::from_toml(&text).unwrap(), config);
        }
        assert_eq!(
            Config::from_toml("language = \"nynorsk\"")
                .unwrap()
                .history_size,
            5
        );
    }

    #[test]
    fn a_number_of_texts_the_window_does_not_offer_is_kept_as_written() {
        let config = Config::from_toml("history_size = 7").unwrap();
        assert_eq!(config.history_size, 7);
        assert!(config.to_toml().unwrap().contains("history_size = 7\n"));

        for wrong in ["history_size = -1", "history_size = \"fem\""] {
            let error = Config::from_toml(wrong).unwrap_err().to_string();
            assert!(error.contains("history_size"), "{wrong}: {error}");
        }
    }

    #[test]
    fn the_default_hold_key_follows_the_platform() {
        let expected = if cfg!(target_os = "macos") {
            HoldKey::RightCommand
        } else {
            HoldKey::RightControl
        };
        assert_eq!(HoldKey::default(), expected);
    }

    #[test]
    fn round_trips_every_setting() {
        let mut config = Config {
            hold_key: HoldKey::RightControl,
            language: Language::Nynorsk,
            microphones: vec!["Shure MV7".into(), "MacBook Pro-mikrofon".into()],
            model: "nb-asr-bokfink".into(),
            copy_to_clipboard: true,
            start_at_login: true,
            check_for_new_versions: false,
            update_automatically: false,
            ..Config::default()
        };
        config.set_sound_set(SoundSet::SmiddJern);
        config.vocabulary.sentence = "Vi merget pull-requesten i går.".into();
        config.vocabulary.add_word("PostgreSQL");
        config
            .corrections
            .add("Post gres SQL", "PostgreSQL")
            .unwrap();
        config.corrections.add("mercha", "merget").unwrap();
        config.silence.known_phrases.push("Å ja".into());

        let toml = config.to_toml().unwrap();
        assert_eq!(Config::from_toml(&toml).unwrap(), config, "{toml}");
    }

    #[test]
    fn writes_a_readable_file() {
        let mut config = Config {
            hold_key: HoldKey::RightCommand,
            ..Config::default()
        };
        config.vocabulary.sentence = "Vi merget pull-requesten.".into();
        config.vocabulary.add_word("PostgreSQL");
        config.corrections.add("mercha", "merget").unwrap();
        let toml = config.to_toml().unwrap();
        for line in [
            r#"hold_key = "right-command""#,
            r#"language = "bokmal""#,
            r#"model = "nb-whisper-large""#,
            "copy_to_clipboard = false",
            "check_for_new_versions = true",
            "update_automatically = true",
            "[vocabulary]",
            r#"sentence = "Vi merget pull-requesten.""#,
            "[[corrections]]",
            r#"from = "mercha""#,
            "[silence]",
            "known_phrase_max_speech_ms = 350",
        ] {
            assert!(
                toml.lines().any(|l| l == line),
                "{line:?} missing from:\n{toml}"
            );
        }
    }

    #[test]
    fn an_old_file_missing_keys_loads_with_defaults() {
        let config = Config::from_toml(
            r#"
            language = "nynorsk"

            [vocabulary]
            words = ["PostgreSQL"]

            [[corrections]]
            from = "mercha"
            to = "merget"
            "#,
        )
        .unwrap();
        assert_eq!(config.language, Language::Nynorsk);
        assert_eq!(config.hold_key, HoldKey::default());
        assert_eq!(config.model, DEFAULT_MODEL);
        assert_eq!(config.sound_set(), SoundSet::System);
        assert!(
            config.check_for_new_versions,
            "a file older than the key checks, as a new one does"
        );
        assert!(
            config.update_automatically,
            "a file older than the key updates itself, as a new one does"
        );
        assert_eq!(config.vocabulary.sentence, "");
        assert_eq!(config.vocabulary.words, ["PostgreSQL"]);
        assert_eq!(config.corrections.rules[0].to, "merget");
        assert_eq!(config.silence, Silence::default());
    }

    #[test]
    fn the_daily_check_follows_the_switch_om_shows_for_how_skald_was_installed() {
        let mut config = Config::default();
        assert!(
            config.checks_daily(true),
            "on by default where Skald updates itself"
        );
        assert!(
            config.checks_daily(false),
            "and where a package manager does"
        );
        assert!(config.updates_by_itself());

        config.set_update_automatically(false);
        assert!(
            !config.checks_daily(true),
            "«Oppdater Skald automatisk» off: never on the network by itself"
        );
        assert!(
            config.checks_daily(false),
            "a package manager's Skald goes by «Se etter nye versjoner» alone"
        );
        assert!(config.check_for_new_versions);

        let mut config = Config::default();
        config.set_check_for_new_versions(false);
        assert!(!config.checks_daily(false));
        assert!(
            !config.checks_daily(true),
            "the check off keeps a Skald that updates itself off the network too"
        );
        assert!(!config.updates_by_itself());
    }

    #[test]
    fn updating_by_itself_needs_the_check_so_the_two_keys_move_together_one_way() {
        let mut config = Config::default();
        config.set_check_for_new_versions(false);
        assert!(
            !config.update_automatically,
            "the check off turns updating off"
        );
        config.set_check_for_new_versions(true);
        assert!(
            !config.update_automatically,
            "the check on leaves updating as it is"
        );
        config.set_update_automatically(true);
        assert!(config.update_automatically && config.check_for_new_versions);
        assert!(config.checks_daily(true));

        let mut config = Config::default();
        config.set_check_for_new_versions(false);
        config.set_update_automatically(true);
        assert!(
            config.check_for_new_versions,
            "updating on turns the check on, so the switch Om shows reads on"
        );
        config.set_update_automatically(false);
        assert!(
            config.check_for_new_versions,
            "updating off leaves the check as it is"
        );
    }

    #[test]
    fn a_file_with_the_check_off_keeps_skald_off_the_network_whatever_it_says_of_updating() {
        // As 0.1.3 wrote it after «Se etter nye versjoner» was turned off: «Oppdater Skald automatisk» was
        // greyed and stayed on.
        let config =
            Config::from_toml("check_for_new_versions = false\nupdate_automatically = true\n")
                .unwrap();
        assert!(
            !config.update_automatically,
            "reads as Om's switch shows it"
        );
        assert!(!config.checks_daily(true));
        assert!(!config.checks_daily(false));
        let written = config.to_toml().unwrap();
        assert!(
            written
                .lines()
                .any(|line| line == "update_automatically = false"),
            "{written}"
        );

        let on = Config::from_toml("check_for_new_versions = true\nupdate_automatically = false\n")
            .unwrap();
        assert!(
            !on.update_automatically && on.check_for_new_versions,
            "updating turned off with the check on is kept"
        );
        assert!(!on.checks_daily(true));
        assert!(on.checks_daily(false));
    }

    #[test]
    fn a_new_file_with_unknown_keys_loads_and_keeps_them() {
        let text = r#"
            language = "nynorsk"
            future_flag = true
            future_choice = "kanskje"

            [vocabulary]
            words = ["PostgreSQL"]
            weights = [1, 2]

            [[corrections]]
            from = "mercha"
            to = "merget"
            enabled = false

            [silence]
            no_speech_threshold = 0.6

            [overlay]
            position = "top"
            since = 2027-01-01T08:00:00Z
            nested = { a = 1, b = ["x", "ø"] }
        "#;
        let config = Config::from_toml(text).unwrap();
        assert_eq!(config.language, Language::Nynorsk);
        assert_eq!(
            config.corrections.apply("mercha").text,
            "merget",
            "an unknown key changes nothing here"
        );

        let written = config.to_toml().unwrap();
        let reread = Config::from_toml(&written).unwrap();
        assert_eq!(reread, config, "{written}");

        let table: toml::Table = toml::from_str(&written).unwrap();
        assert_eq!(table["future_flag"].as_bool(), Some(true));
        assert_eq!(table["future_choice"].as_str(), Some("kanskje"));
        assert_eq!(table["vocabulary"]["weights"].as_array().unwrap().len(), 2);
        assert_eq!(table["corrections"][0]["enabled"].as_bool(), Some(false));
        assert_eq!(
            table["silence"]["no_speech_threshold"].as_float(),
            Some(0.6)
        );
        assert_eq!(table["overlay"]["position"].as_str(), Some("top"));
        assert!(table["overlay"]["since"].is_datetime());
        assert_eq!(table["overlay"]["nested"]["b"][1].as_str(), Some("ø"));
    }

    #[test]
    fn an_unknown_hold_key_is_kept_as_written() {
        let config = Config::from_toml(r#"hold_key = "right-hyper""#).unwrap();
        assert_eq!(config.hold_key, HoldKey::Unknown("right-hyper".into()));
        assert!(
            config
                .to_toml()
                .unwrap()
                .contains(r#"hold_key = "right-hyper""#)
        );
    }

    #[test]
    fn a_file_older_than_sound_set_keeps_its_sounds_on_or_off() {
        for (text, set) in [
            ("", SoundSet::System),
            ("sounds = true", SoundSet::System),
            ("sounds = false", SoundSet::Off),
        ] {
            let config = Config::from_toml(text).unwrap();
            assert_eq!(config.sound_set(), set, "{text:?}");
            assert_eq!(config.played_sound_set(), set, "{text:?}");
            let written = config.to_toml().unwrap();
            assert!(
                written.contains(&format!("sound_set = \"{}\"", set.name())),
                "{written}"
            );
        }
    }

    #[test]
    fn sound_set_decides_and_sounds_is_written_from_it() {
        for set in SoundSet::ALL {
            let mut config = Config::default();
            config.set_sound_set(set.clone());
            let written = config.to_toml().unwrap();
            let on = set != SoundSet::Off;
            assert!(written.contains(&format!("sounds = {on}\n")), "{written}");
            assert!(
                written.contains(&format!("sound_set = \"{}\"\n", set.name())),
                "{written}"
            );
            let read = Config::from_toml(&written).unwrap();
            assert_eq!(read.sound_set(), set);
            assert_eq!(read, config);
        }

        // A file a person edited: the set is read, whatever `sounds` says.
        let config = Config::from_toml("sounds = false\nsound_set = \"tromme\"").unwrap();
        assert_eq!(config.played_sound_set(), SoundSet::Tromme);
        let config = Config::from_toml("sounds = true\nsound_set = \"off\"").unwrap();
        assert_eq!(config.played_sound_set(), SoundSet::Off);
    }

    #[test]
    fn turning_the_sounds_off_keeps_the_set_for_turning_them_on() {
        let mut config = Config::default();
        config.set_sound_set(SoundSet::Tromme);
        assert!(config.sounds_on());
        assert_eq!(config.sound_set_to_bring_back(), SoundSet::Tromme);
        assert!(
            !config.to_toml().unwrap().contains("last_sound_set"),
            "nothing to keep while the sounds are on"
        );

        config.set_sound_set(SoundSet::Off);
        assert!(!config.sounds_on());
        let written = config.to_toml().unwrap();
        assert!(written.contains("sound_set = \"off\"\n"), "{written}");
        assert!(written.contains("sounds = false\n"), "{written}");
        assert!(
            written.contains("last_sound_set = \"tromme\"\n"),
            "{written}"
        );
        let read = Config::from_toml(&written).unwrap();
        assert_eq!(read.sound_set(), SoundSet::Off, "off to every Skald");
        assert_eq!(read.played_sound_set(), SoundSet::Off);
        assert_eq!(read.sound_set_to_bring_back(), SoundSet::Tromme);

        config.set_sound_set(SoundSet::Off);
        assert_eq!(
            config.sound_set_to_bring_back(),
            SoundSet::Tromme,
            "off again keeps the set"
        );
        config.set_sound_set(SoundSet::Runepinne);
        assert!(!config.to_toml().unwrap().contains("last_sound_set"));
    }

    #[test]
    fn sounds_turned_on_where_no_set_was_kept_bring_the_systems() {
        for text in [
            "sounds = false",
            "sounds = false\nsound_set = \"off\"",
            "sound_set = \"off\"\nlast_sound_set = \"off\"",
        ] {
            let config = Config::from_toml(text).unwrap();
            assert!(!config.sounds_on(), "{text:?}");
            assert_eq!(
                config.sound_set_to_bring_back(),
                SoundSet::System,
                "{text:?}"
            );
        }
        // Kept as written, and played as the system's while the sounds are on.
        let mut config = Config::from_toml("sound_set = \"bukkehorn\"").unwrap();
        assert!(config.sounds_on());
        config.set_sound_set(SoundSet::Off);
        assert_eq!(
            config.sound_set_to_bring_back(),
            SoundSet::Unknown("bukkehorn".into())
        );
    }

    #[test]
    fn a_sound_set_from_a_newer_skald_is_kept_and_plays_as_sounds_says() {
        let config = Config::from_toml("sounds = true\nsound_set = \"bukkehorn\"").unwrap();
        assert_eq!(config.sound_set(), SoundSet::Unknown("bukkehorn".into()));
        assert_eq!(config.played_sound_set(), SoundSet::System);
        let written = config.to_toml().unwrap();
        assert!(written.contains("sound_set = \"bukkehorn\""), "{written}");
        assert!(written.contains("sounds = true"), "{written}");

        let config = Config::from_toml("sounds = false\nsound_set = \"bukkehorn\"").unwrap();
        assert_eq!(config.played_sound_set(), SoundSet::Off);
    }

    #[test]
    fn lur_is_kept_as_written_and_plays_the_systems_sounds() {
        // Lur was a set until D-69; a file that still names it is kept for an older Skald that has it.
        let config = Config::from_toml("sounds = true\nsound_set = \"lur\"").unwrap();
        assert_eq!(config.sound_set(), SoundSet::Unknown("lur".into()));
        assert_eq!(config.played_sound_set(), SoundSet::System);
        assert!(
            config.to_toml().unwrap().contains("sound_set = \"lur\""),
            "written back as it was"
        );
    }

    #[test]
    fn each_sound_set_reads_back_as_its_name() {
        for set in SoundSet::ALL {
            assert_eq!(SoundSet::from(set.name().to_owned()), set);
        }
        assert_eq!(
            SoundSet::from("Tromme".to_owned()),
            SoundSet::Unknown("Tromme".into()),
            "names are written in lower case"
        );
    }

    #[test]
    fn reads_bokmål_with_its_å() {
        let config = Config::from_toml(r#"language = "bokmål""#).unwrap();
        assert_eq!(config.language, Language::Bokmal);
    }

    #[test]
    fn a_value_of_the_wrong_type_fails_and_names_the_key() {
        let error = Config::from_toml("sounds = \"ja\"")
            .unwrap_err()
            .to_string();
        assert!(error.contains("sounds"), "{error}");

        let error = Config::from_toml(r#"language = "svensk""#)
            .unwrap_err()
            .to_string();
        assert!(error.contains("svensk"), "{error}");
    }

    #[test]
    fn a_correction_needs_from_and_to() {
        assert!(Config::from_toml("[[corrections]]\nfrom = \"mercha\"\n").is_err());
    }

    #[test]
    fn the_sections_work_once_loaded() {
        let config = Config::from_toml(
            r#"
            [vocabulary]
            sentence = "Vi merget pull-requesten."
            words = ["Skald", "PostgreSQL"]

            [[corrections]]
            from = "Post gres SQL"
            to = "PostgreSQL"
            "#,
        )
        .unwrap();
        assert_eq!(
            config.vocabulary.prompt().text(),
            "Vi merget pull-requesten. Skald, PostgreSQL."
        );
        assert_eq!(
            config.corrections.apply("Post gres SQL kjører.").text,
            "PostgreSQL kjører."
        );
        assert!(
            config
                .silence
                .is_known_phrase("Den satt.", Duration::from_millis(300))
        );
    }

    #[test]
    fn a_file_that_does_not_parse_names_the_line_it_stopped_at() {
        let text = "language = \"nynorsk\"\n\noverlay_theme = \"rund\"\nhold_key = \n";
        let error = Config::from_toml(text).unwrap_err();
        assert_eq!(error.line(), Some(4), "{error}");
        let error = Config::from_toml("language = \"svensk\"\n").unwrap_err();
        assert_eq!(error.line(), Some(1), "{error}");
        assert_eq!(Config::default().to_toml().err(), None);
    }
}
