//! What the window asks of the app. A change to the configuration is a [`Change`], which the app applies
//! with [`Change::apply`] and then writes to the configuration file; the rest is work only the app can do.

use skald_core::Config;
use skald_core::config::{HoldKey, Language, OverlayTheme, SoundSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Change(Change),
    /// Fetch the model with this id, or go on from where its download stopped; the download checks a file
    /// already there before fetching anything.
    DownloadModel(String),
    /// A model chosen that is not downloaded yet. The app hands it back as
    /// [`SettingsModel::wanted_model`](crate::SettingsModel::wanted_model), its row offers the download, and
    /// once that download is checked the app makes it the model in use, as [`Change::Model`] would.
    WantModel(String),
    StopDownload(String),
    /// «Frigjør minnet»: the model leaves memory, and the next take loads it again (D-111).
    FreeMemory,
    /// «Last inn nå»: the model that left memory is loaded again at once.
    LoadModel,
    /// A sound set just chosen: play its start and then its end, so the user hears it without dictating
    /// (D-69). «Av» plays nothing, but keeps the end of a set chosen a moment before from following.
    PlaySounds(SoundSet),
    /// Wait for the key the user presses to choose the hold key, which comes back as
    /// [`Change::HoldKey`]; `false` stops waiting.
    CaptureHoldKey(bool),
    /// A word corrected in a history entry. The entry is the one that ended at `unix_ms` with the text
    /// `before`, so a take that arrives meanwhile is never the one changed; `History::replace` takes the
    /// three as they are.
    CorrectHistory {
        unix_ms: i64,
        before: String,
        after: String,
    },
    /// «Tøm historikken», asked twice: every text goes, in memory and on disk.
    ClearHistory,
    /// «Start på nytt» under a downloaded release: Skald restarts into it once no take is running (D-99).
    RestartToUpdate,
    /// «Oppdater nå» under a release found with «Oppdater Skald automatisk» off: download, check and stage
    /// it as the switch would, which the app hands back as
    /// [`SettingsModel::update_by_hand`](crate::SettingsModel::update_by_hand) and
    /// [`SettingsModel::updating`](crate::SettingsModel::updating) (D-107).
    UpdateNow,
    /// «Se etter ny versjon nå»: ask GitHub for the newest release at once, with Om's switch
    /// on or off, and hand back what came of it as
    /// [`SettingsModel::checked_by_hand`](crate::SettingsModel::checked_by_hand) (D-105).
    CheckForNewVersion,
}

/// One change to the configuration. Each has a command in `skald` that makes the same change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    HoldKey(HoldKey),
    Language(Language),
    /// Microphone names in the order a take tries them.
    MicrophoneOrder(Vec<String>),
    /// Puts a microphone ahead of the order while it is connected; `None` removes the pin (D-20).
    PinMicrophone(Option<String>),
    /// The speech model's id.
    Model(String),
    OverlayTheme(OverlayTheme),
    CopyToClipboard(bool),
    StartAtLogin(bool),
    /// «Se etter nye versjoner», Om's switch where Skald does not update itself (D-98, D-107). Off turns
    /// `update_automatically` off too.
    CheckForNewVersions(bool),
    /// «Oppdater Skald automatisk», Om's switch where Skald updates itself (D-99, D-107). On turns
    /// `check_for_new_versions` on too.
    UpdateAutomatically(bool),
    /// «Lyd når opptaket starter og slutter» (D-64).
    SoundSet(SoundSet),
    /// How many of the latest texts are kept (D-79).
    HistorySize(u32),
    /// The minutes without a take before the model leaves memory; 0 for never (D-111).
    FreeMemoryAfter(u32),
    /// The sentence at the start of Kenningar; an empty one removes it.
    Sentence(String),
    /// Added last, where the model weighs it most.
    AddWord(String),
    RemoveWord(String),
    /// Adds a correction, or gives the one for the same words a new replacement.
    AddCorrection {
        from: String,
        to: String,
    },
    RemoveCorrection {
        from: String,
    },
    /// The correction for `before` now replaces `from` with `to`: one step, so the file never holds the
    /// configuration with the rule missing.
    EditCorrection {
        before: String,
        from: String,
        to: String,
    },
}

impl Change {
    /// Applies the change and returns whether the configuration changed, so the file is written only then
    /// (D-19).
    pub fn apply(&self, config: &mut Config) -> bool {
        let before = config.clone();
        match self {
            Self::HoldKey(key) => config.hold_key = key.clone(),
            Self::Language(language) => config.language = *language,
            Self::MicrophoneOrder(names) => config.microphones = names.clone(),
            Self::PinMicrophone(name) => config.pinned_microphone = name.clone(),
            Self::Model(id) => config.model = id.clone(),
            Self::OverlayTheme(theme) => config.overlay_theme = theme.clone(),
            Self::CopyToClipboard(on) => config.copy_to_clipboard = *on,
            Self::StartAtLogin(on) => config.start_at_login = *on,
            Self::CheckForNewVersions(on) => config.set_check_for_new_versions(*on),
            Self::UpdateAutomatically(on) => config.set_update_automatically(*on),
            Self::SoundSet(set) => config.set_sound_set(set.clone()),
            Self::HistorySize(size) => config.history_size = *size,
            Self::FreeMemoryAfter(minutes) => config.free_memory_after = *minutes,
            Self::Sentence(sentence) => config.vocabulary.sentence = sentence.trim().to_owned(),
            Self::AddWord(word) => {
                config.vocabulary.add_word(word);
            }
            Self::RemoveWord(word) => {
                config.vocabulary.remove_word(word);
            }
            Self::AddCorrection { from, to } => {
                // Blank words are refused by the tab before they get here.
                let _ = config.corrections.add(from, to);
            }
            Self::RemoveCorrection { from } => {
                config.corrections.remove(from);
            }
            Self::EditCorrection { before, from, to } => {
                let mut corrections = config.corrections.clone();
                corrections.remove(before);
                if corrections.add(from, to).is_ok() {
                    config.corrections = corrections;
                }
            }
        }
        *config != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_says_whether_it_changed_anything() {
        let mut config = Config::default();
        assert!(Change::SoundSet(SoundSet::Off).apply(&mut config));
        assert_eq!(config.sound_set(), SoundSet::Off);
        assert!(
            !Change::SoundSet(SoundSet::Off).apply(&mut config),
            "already off"
        );
        assert!(Change::Language(Language::Nynorsk).apply(&mut config));
        assert!(!Change::AddWord("  ".into()).apply(&mut config));
    }

    #[test]
    fn the_sentence_is_kept_without_spaces_around_it() {
        let mut config = Config::default();
        assert!(Change::Sentence("  Vi merget pull-requesten. ".into()).apply(&mut config));
        assert_eq!(config.vocabulary.sentence, "Vi merget pull-requesten.");
        assert!(Change::Sentence(String::new()).apply(&mut config));
        assert_eq!(config.vocabulary.sentence, "");
    }

    #[test]
    fn editing_a_correction_keeps_it_in_one_step() {
        let mut config = Config::default();
        Change::AddCorrection {
            from: "mercha".into(),
            to: "merget".into(),
        }
        .apply(&mut config);
        assert!(
            Change::EditCorrection {
                before: "mercha".into(),
                from: "merga".into(),
                to: "merget".into(),
            }
            .apply(&mut config)
        );
        assert_eq!(config.corrections.rules.len(), 1);
        assert_eq!(config.corrections.rules[0].from, "merga");

        assert!(
            !Change::EditCorrection {
                before: "merga".into(),
                from: " ".into(),
                to: "merget".into(),
            }
            .apply(&mut config),
            "a rule with nothing to replace is refused and the old one stays"
        );
        assert_eq!(config.corrections.rules[0].from, "merga");
    }

    #[test]
    fn the_pin_is_set_and_removed() {
        let mut config = Config::default();
        assert!(Change::PinMicrophone(Some("Shure MV7".into())).apply(&mut config));
        assert_eq!(config.pinned_microphone.as_deref(), Some("Shure MV7"));
        assert!(Change::PinMicrophone(None).apply(&mut config));
        assert_eq!(config.pinned_microphone, None);
    }
}
