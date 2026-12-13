//! The app's screen as data: what the overlay is asked to show and for which take, what the menu bar item
//! shows, and what the settings window is handed. The GPUI side (`shell`) only carries this out, so every
//! rule here is tested without a screen.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;

use skald_audio::CaptureError;
use skald_control::protocol::VersionCheck;
use skald_core::Config;
use skald_core::config::{HoldKey, Language, OverlayTheme};
use skald_core::memory::{Memory, ModelInMemory};
use skald_core::state::State;
use skald_firstrun::{MicrophoneProblem, TestDictation, TestFailure};
use skald_models::MODELS;
use skald_release::{Install, Release, Version};
use skald_settings::{
    Change, CheckByHand, HyprlandConfig, ModelState, SettingsModel, TokenCounter, Updating,
};
use skald_tray::{Action as TrayAction, Activity, Microphone, TrayModel};

use crate::events::{Ending, Event, MicrophoneList};
use crate::files::ConfigError;

/// One call to skald-overlay's `Overlay`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Pill {
    Record {
        hands_free: bool,
    },
    Level(f32),
    Release,
    /// As [`Pill::Release`], while the model loads or is out of memory.
    ReleaseBeforeModel,
    ModelLoaded,
    Inserted(String),
    HeardNothing(String),
    NotInserted,
    AdministratorWindow,
    TranscriptionFailed,
    NoMicrophone,
    MicrophoneNotOpened(String),
    MicrophoneChanged(String),
    Cancel,
}

/// What an event changed besides the overlay.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Changed {
    pub(crate) pills: Vec<Pill>,
    /// The overlay's theme.
    pub(crate) theme: bool,
    /// The key held to talk, which the overlay's hint names.
    pub(crate) hold_key: bool,
    /// The written standard, which the overlay's words and the first-run window are in (D-66); the
    /// menu and the settings window follow it through their own models.
    pub(crate) language: bool,
    /// Anything the settings window shows.
    pub(crate) settings: bool,
    /// The daily check was turned on or off: Om's one switch, «Oppdater Skald automatisk» where Skald updates
    /// itself and «Se etter nye versjoner» elsewhere (D-98, D-107).
    pub(crate) release_check: bool,
    /// Updating by itself was turned on or off (D-99).
    pub(crate) self_update: bool,
}

#[derive(Debug)]
pub(crate) struct Screen {
    config: Arc<Config>,
    state: State,
    microphones: MicrophoneList,
    /// Whether the model lies in memory; a take that ends before it does waits for it (D-111).
    model: ModelInMemory,
    /// The memory the model computes in, as last asked.
    memory: Option<Memory>,
    /// The model being loaded, which the settings window says is loading.
    loading_model: Option<String>,
    /// What the loaded model computes on, which Om shows.
    compute: Option<skald_engine::Compute>,
    /// The take the overlay shows: the latest that started, until it ends.
    on_screen: Option<u64>,
    recording: bool,
    /// Takes ended and waiting for their text.
    carving: usize,
    /// The settings window waits for the key the user presses to choose the hold key.
    capturing_hold_key: bool,
    /// The language Hyprland's configuration is written in, for the hold key's lines in the settings
    /// window on Linux (D-84).
    hyprland: HyprlandConfig,
    /// This build's version, which a release must be newer than to be offered; `None` only for a version
    /// that is not semver, which Cargo does not build.
    build: Option<Version>,
    /// How this Skald was installed, which Om's notice says how to update by.
    install: Install,
    /// A release newer than this build, which Om and the menu tell of, while the daily check is on
    /// (D-98), or since the user found it by hand with the switch off (D-105).
    new_release: Option<Release>,
    /// The release was found by hand while the switch was off, so Om and the menu tell of it all the same
    /// until the switch is turned on and off (D-105).
    release_by_hand: bool,
    /// What came of «Se etter ny versjon nå», which Om says beside the button until the window closes
    /// (D-105).
    checked_by_hand: Option<CheckByHand>,
    /// How far Skald has come updating itself; `None` where it cannot replace itself (D-99).
    updating: Option<Updating>,
    /// «Oppdater nå» was clicked, so Skald downloads the release it knows of with the switch off, until it
    /// quits (D-107).
    update_by_hand: bool,
    /// The configuration file as last found, while it cannot be read; the settings window says so.
    broken_config: Option<ConfigError>,
}

impl Default for Screen {
    fn default() -> Self {
        Self {
            config: Arc::new(Config::default()),
            state: State::default(),
            microphones: MicrophoneList::default(),
            model: ModelInMemory::default(),
            memory: None,
            loading_model: None,
            compute: None,
            on_screen: None,
            recording: false,
            carving: 0,
            capturing_hold_key: false,
            hyprland: HyprlandConfig::default(),
            build: env!("CARGO_PKG_VERSION").parse().ok(),
            install: Install::Other,
            new_release: None,
            release_by_hand: false,
            checked_by_hand: None,
            updating: None,
            update_by_hand: false,
            broken_config: None,
        }
    }
}

impl Screen {
    /// The screen as the app starts, with what of the machine it shows read once: how this Skald was
    /// installed, and on Linux the language Hyprland's configuration is written in.
    pub(crate) fn at_start() -> Self {
        Self {
            #[cfg(target_os = "linux")]
            hyprland: crate::linux::hyprland::config(),
            install: Install::find(),
            ..Self::default()
        }
    }

    /// Skald asks GitHub once a day by itself: Om's one switch is on, the one that rules here (D-107).
    pub(crate) fn checks_daily(&self) -> bool {
        self.config.checks_daily(self.updating.is_some())
    }

    /// This Skald can replace itself where it lies (D-99).
    pub(crate) fn can_update_itself(&mut self) {
        self.updating = Some(Updating::Idle);
    }

    /// Where Skald can replace itself: how far it has come.
    pub(crate) fn updating(&self) -> Option<&Updating> {
        self.updating.as_ref()
    }

    /// Takes how far Skald has come updating itself; nothing where it cannot replace itself.
    pub(crate) fn set_updating(&mut self, updating: Updating) -> Changed {
        let Some(now) = &mut self.updating else {
            return Changed::default();
        };
        let changed = *now != updating;
        *now = updating;
        Changed {
            settings: changed,
            ..Changed::default()
        }
    }

    /// Skald downloads the newer release it knows of: it can replace itself, and «Oppdater Skald automatisk»
    /// is on or «Oppdater nå» was clicked (D-99, D-107).
    pub(crate) fn downloads(&self) -> bool {
        self.updating.is_some() && (self.config.updates_by_itself() || self.update_by_hand)
    }

    /// «Oppdater nå» was clicked: the release known is downloaded with the switch off, and a turn of the
    /// switch does not stop it (D-107). Nothing where Skald cannot replace itself.
    pub(crate) fn update_now(&mut self) -> Changed {
        let changed = self.updating.is_some() && !self.update_by_hand;
        self.update_by_hand |= self.updating.is_some();
        Changed {
            settings: changed,
            ..Changed::default()
        }
    }

    pub(crate) fn new_release(&self) -> Option<&Release> {
        self.new_release.as_ref()
    }

    /// A take is recording, or its text is not yet inserted.
    pub(crate) fn taking(&self) -> bool {
        self.recording || self.carving > 0
    }

    pub(crate) fn loading_model(&self) -> bool {
        self.loading_model.is_some()
    }

    /// Takes the newest release GitHub names. It is kept only when it is newer than this build, and the
    /// switch is on or the user asked `by_hand` (D-105); otherwise none is known. Returns what changed, and
    /// whether it is a newer release not known before, which the terminal tells of once.
    pub(crate) fn release_found(&mut self, release: Release, by_hand: bool) -> (Changed, bool) {
        let newer = (self.checks_daily() || by_hand)
            && self
                .build
                .as_ref()
                .is_some_and(|build| release.is_newer_than(build));
        let known = newer.then_some(release);
        let found_by_hand = known.is_some() && !self.checks_daily();
        let news = known.is_some() && known != self.new_release;
        let changed = Changed {
            settings: known != self.new_release || found_by_hand != self.release_by_hand,
            ..Changed::default()
        };
        self.new_release = known;
        self.release_by_hand = found_by_hand;
        (changed, news)
    }

    /// «Se etter ny versjon nå» was clicked, or `skald version check` run: greyed until GitHub answers.
    pub(crate) fn asking_by_hand(&mut self) -> Changed {
        self.answered_by_hand(CheckByHand::Asking)
    }

    /// What came of the check asked for by hand once GitHub has `answered` with a release Skald could
    /// read, or not: the release [`Screen::release_found`] just kept, or none.
    pub(crate) fn answered_by_hand_with(&mut self, answered: bool) -> Changed {
        let answer = match (&self.new_release, answered) {
            (_, false) => CheckByHand::NoAnswer,
            (Some(release), true) => CheckByHand::Newer(release.version.clone()),
            (None, true) => CheckByHand::Newest,
        };
        self.answered_by_hand(answer)
    }

    fn answered_by_hand(&mut self, answer: CheckByHand) -> Changed {
        let changed = self.checked_by_hand.as_ref() != Some(&answer);
        self.checked_by_hand = Some(answer);
        Changed {
            settings: changed,
            ..Changed::default()
        }
    }

    /// The settings window opens anew, without what the last check by hand said; one still asking stays.
    pub(crate) fn forget_answer_by_hand(&mut self) {
        if self.checked_by_hand != Some(CheckByHand::Asking) {
            self.checked_by_hand = None;
        }
    }

    /// What a check came to, as `skald version check` answers: the release known and how far Skald has come
    /// downloading it.
    pub(crate) fn version_check(&self) -> VersionCheck {
        crate::check::answer(
            self.new_release.as_ref(),
            self.install,
            self.updating.as_ref(),
        )
    }

    pub(crate) fn theme(&self) -> &OverlayTheme {
        &self.config.overlay_theme
    }

    pub(crate) fn hold_key(&self) -> &HoldKey {
        &self.config.hold_key
    }

    pub(crate) fn language(&self) -> Language {
        self.config.language
    }

    pub(crate) fn apply(&mut self, event: Event) -> Changed {
        let mut changed = Changed::default();
        match event {
            Event::Recording { take, hands_free } => {
                self.on_screen = Some(take);
                self.recording = true;
                changed.pills.push(Pill::Record { hands_free });
            }
            Event::Level(dbfs) => {
                if self.recording {
                    changed.pills.push(Pill::Level(dbfs));
                }
            }
            Event::Carving { take } => {
                self.recording = false;
                self.carving += 1;
                if self.on_screen == Some(take) {
                    changed.pills.push(if self.model == ModelInMemory::Loaded {
                        Pill::Release
                    } else {
                        Pill::ReleaseBeforeModel
                    });
                }
            }
            Event::Cancelled { take } => {
                self.recording = false;
                if self.on_screen.take_if(|shown| *shown == take).is_some() {
                    changed.pills.push(Pill::Cancel);
                }
            }
            Event::NoMicrophone => {
                self.on_screen = None;
                changed.pills.push(Pill::NoMicrophone);
            }
            Event::MicrophoneNotOpened { microphone, .. } => {
                self.on_screen = None;
                changed.pills.push(Pill::MicrophoneNotOpened(microphone));
            }
            Event::Ended { take, ending } => {
                self.carving = self.carving.saturating_sub(1);
                if self.on_screen.take_if(|shown| *shown == take).is_some() {
                    changed.pills.push(match ending {
                        // The overlay never says the text was inserted, so a text given back carves
                        // the same.
                        Ending::Inserted(text) | Ending::Answered(text) => Pill::Inserted(text),
                        Ending::HeardNothing { microphone } => Pill::HeardNothing(microphone),
                        Ending::NotInserted(_) => Pill::NotInserted,
                        Ending::AdministratorWindow(_) => Pill::AdministratorWindow,
                        Ending::Failed(_) => Pill::TranscriptionFailed,
                    });
                }
            }
            Event::MicrophoneChanged(name) => changed.pills.push(Pill::MicrophoneChanged(name)),
            Event::Microphones(list) => {
                changed.settings = list != self.microphones;
                self.microphones = list;
            }
            Event::State(state) => {
                changed.settings = state != self.state;
                self.state = state;
            }
            Event::ModelLoading(model) => {
                self.model = ModelInMemory::Loading;
                self.loading_model = Some(model);
                changed.settings = true;
            }
            Event::ModelLoaded(compute) => {
                self.model = ModelInMemory::Loaded;
                self.loading_model = None;
                self.compute = Some(compute);
                changed.settings = true;
                if self.carving > 0 {
                    changed.pills.push(Pill::ModelLoaded);
                }
            }
            Event::ModelFreed => {
                self.model = ModelInMemory::Freed;
                self.loading_model = None;
                changed.settings = true;
            }
            Event::Settings(config) => return self.set_config(config),
            Event::ConfigBroken(error) => {
                changed.settings = self.broken_config.as_ref() != Some(&error);
                self.broken_config = Some(error);
            }
            Event::HoldKeyCaptured(_) => {
                self.capturing_hold_key = false;
                changed.settings = true;
            }
            Event::Stopped => {}
        }
        changed
    }

    /// Takes the settings in use, as read by the loop or as just written by the app; either way the file
    /// was read, so the settings window stops saying it cannot be.
    pub(crate) fn set_config(&mut self, config: Arc<Config>) -> Changed {
        let mended = self.broken_config.take().is_some();
        let updates_itself = self.updating.is_some();
        let checks_daily = config.checks_daily(updates_itself);
        let changed = Changed {
            pills: Vec::new(),
            theme: config.overlay_theme != self.config.overlay_theme,
            hold_key: config.hold_key != self.config.hold_key,
            language: config.language != self.config.language,
            settings: config != self.config || mended,
            release_check: checks_daily != self.config.checks_daily(updates_itself),
            self_update: config.updates_by_itself() != self.config.updates_by_itself(),
        };
        // Turned off, Om and the menu stop telling of a release at once. One found by hand while the switch
        // was off stays through other changes (D-105).
        if changed.release_check && !checks_daily {
            self.new_release = None;
            self.release_by_hand = false;
        }
        self.config = config;
        changed
    }

    /// Takes what the system said of the memory the model computes in; nothing is shown again unless a number
    /// of it reads otherwise.
    pub(crate) fn set_memory(&mut self, memory: Option<Memory>) -> Changed {
        let same = match (&self.memory, &memory) {
            (Some(shown), Some(now)) => shown.reads_as(now),
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.memory = memory;
        }
        Changed {
            settings: !same,
            ..Changed::default()
        }
    }

    pub(crate) fn tray(&self) -> TrayModel {
        let pinned = self
            .config
            .pinned_microphone
            .clone()
            .filter(|name| !name.trim().is_empty());
        let mut microphones: Vec<Microphone> = self
            .microphones
            .connected
            .iter()
            .map(|name| Microphone {
                id: name.clone(),
                name: name.clone(),
                connected: true,
            })
            .collect();
        if let Some(name) = pinned
            .as_ref()
            .filter(|name| !self.microphones.connected.contains(name))
        {
            microphones.push(Microphone {
                id: name.clone(),
                name: name.clone(),
                connected: false,
            });
        }
        TrayModel {
            activity: if self.recording {
                Activity::Recording
            } else if self.carving > 0 {
                Activity::Transcribing
            } else {
                Activity::Idle
            },
            model: self.model,
            memory: self.memory,
            hold_key: self.config.hold_key.clone(),
            language: self.config.language,
            microphones,
            in_use: self.microphones.in_use.clone(),
            pinned,
            latest_texts: self
                .state
                .history
                .entries()
                .iter()
                .map(|entry| entry.text.clone())
                .collect(),
            new_version: self
                .new_release
                .as_ref()
                .map(|release| release.version.to_string()),
            restart_version: match &self.updating {
                Some(Updating::Ready(version)) => Some(version.to_string()),
                _ => None,
            },
        }
    }

    /// What the settings window shows, with what of each model is on disk or arriving, the model chosen
    /// there that waits for its download, and the meter's counter while a model is loaded to count with.
    pub(crate) fn settings(
        &self,
        models: BTreeMap<String, ModelState>,
        wanted_model: Option<String>,
        tokens: Option<TokenCounter>,
    ) -> SettingsModel {
        SettingsModel {
            config: (*self.config).clone(),
            state: self.state.clone(),
            microphones: skald_settings::Microphones {
                connected: self.microphones.connected.clone(),
                in_use: self.microphones.in_use.clone(),
            },
            models,
            wanted_model,
            loading_model: self.loading_model.clone(),
            model_in_memory: self.model,
            memory: self.memory,
            tokens: tokens.filter(|_| self.model == ModelInMemory::Loaded),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            new_release: self.new_release.clone(),
            release_by_hand: self.release_by_hand,
            checked_by_hand: self.checked_by_hand.clone(),
            install: self.install,
            updating: self.updating.clone(),
            update_by_hand: self.update_by_hand,
            compute: self.compute.map(|compute| match compute {
                skald_engine::Compute::Metal => skald_settings::Compute::Metal,
                skald_engine::Compute::Vulkan => skald_settings::Compute::Vulkan,
                skald_engine::Compute::Cpu => skald_settings::Compute::Cpu,
            }),
            capturing_hold_key: self.capturing_hold_key,
            desktop_holds_key: cfg!(target_os = "linux"),
            hyprland: self.hyprland,
            broken_config: self
                .broken_config
                .as_ref()
                .map(|error| skald_settings::BrokenConfig {
                    path: error.path.clone(),
                    line: error.line,
                }),
        }
    }

    /// The settings window starts or stops waiting for the key the user presses to choose the hold key.
    pub(crate) fn capture_hold_key(&mut self, on: bool) {
        self.capturing_hold_key = on;
    }
}

/// The change to the configuration a menu entry makes, the same one the settings window and `skald`
/// make; `None` for an entry that changes no setting.
pub(crate) fn change_for(action: &TrayAction) -> Option<Change> {
    match action {
        TrayAction::PinMicrophone(name) => Some(Change::PinMicrophone(Some(name.clone()))),
        TrayAction::UnpinMicrophone => Some(Change::PinMicrophone(None)),
        TrayAction::SetLanguage(language) => Some(Change::Language(*language)),
        TrayAction::CopyText(_)
        | TrayAction::FreeMemory
        | TrayAction::LoadModel
        | TrayAction::OpenSettings
        | TrayAction::OpenAbout
        | TrayAction::RestartToUpdate
        | TrayAction::Quit => None,
    }
}

/// What the first run's test shows after an event of the loop it started; `None` for an event that does
/// not change it.
pub(crate) fn test_dictation(event: &Event) -> Option<TestDictation> {
    Some(match event {
        Event::ModelLoaded(_) | Event::Cancelled { .. } => TestDictation::Listening,
        Event::Recording { .. } => TestDictation::Recording,
        Event::Carving { .. } => TestDictation::Transcribing,
        Event::NoMicrophone => TestDictation::Failed(TestFailure::NoMicrophone),
        Event::MicrophoneNotOpened { microphone, error } => {
            TestDictation::Failed(TestFailure::MicrophoneNotOpened {
                microphone: microphone.clone(),
                why: match error {
                    CaptureError::NotConnected => MicrophoneProblem::NotConnected,
                    CaptureError::PermissionDenied => MicrophoneProblem::PermissionDenied,
                    CaptureError::Busy => MicrophoneProblem::Busy,
                    CaptureError::UnsupportedFormat(detail) => {
                        MicrophoneProblem::UnsupportedFormat(detail.clone())
                    }
                    CaptureError::System(detail) => MicrophoneProblem::System(detail.clone()),
                },
            })
        }
        Event::Ended { ending, .. } => match ending {
            Ending::Inserted(text)
            | Ending::NotInserted(text)
            | Ending::AdministratorWindow(text)
            | Ending::Answered(text) => TestDictation::Heard { text: text.clone() },
            Ending::HeardNothing { microphone } => TestDictation::HeardNothing {
                microphone: microphone.clone(),
            },
            Ending::Failed(reason) => {
                TestDictation::Failed(TestFailure::TranscriptionFailed(reason.clone()))
            }
        },
        Event::Level(_)
        | Event::ModelLoading(_)
        | Event::ModelFreed
        | Event::MicrophoneChanged(_)
        | Event::Microphones(_)
        | Event::State(_)
        | Event::Settings(_)
        | Event::ConfigBroken(_)
        | Event::HoldKeyCaptured(_)
        | Event::Stopped => return None,
    })
}

/// What of each model Skald can download is on disk, or how much of it has arrived while it downloads.
pub(crate) fn model_states(
    models_dir: &Path,
    downloading: &HashMap<String, u64>,
) -> BTreeMap<String, ModelState> {
    MODELS
        .iter()
        .filter_map(|model| {
            let state = match downloading.get(model.id) {
                Some(&received) => ModelState::Downloading { received },
                None => ModelState::OnDisk(model.status(models_dir)?),
            };
            Some((model.id.to_owned(), state))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use skald_core::config::{HoldKey, Language};
    use skald_core::history::Entry;
    use skald_core::memory::Place;
    use skald_models::Status;

    use super::*;
    use crate::files::tests::Scratch;

    fn recording(take: u64) -> Event {
        Event::Recording {
            take,
            hands_free: false,
        }
    }

    fn pills(screen: &mut Screen, events: Vec<Event>) -> Vec<Pill> {
        events
            .into_iter()
            .flat_map(|event| screen.apply(event).pills)
            .collect()
    }

    /// A screen whose model has loaded, as it is for nearly every take.
    fn loaded() -> Screen {
        let mut screen = Screen::default();
        screen.apply(Event::ModelLoaded(skald_engine::Compute::Metal));
        screen
    }

    #[test]
    fn a_take_that_ends_before_its_model_has_loaded_waits_for_it_on_the_pill() {
        let mut screen = loaded();
        assert!(screen.apply(Event::ModelFreed).settings);
        assert_eq!(
            pills(
                &mut screen,
                vec![
                    recording(1),
                    Event::ModelLoading("nb-whisper-large".into()),
                    Event::Carving { take: 1 },
                    Event::ModelLoaded(skald_engine::Compute::Metal),
                    Event::Ended {
                        take: 1,
                        ending: Ending::Inserted("Hei.".into()),
                    },
                ]
            ),
            [
                Pill::Record { hands_free: false },
                Pill::ReleaseBeforeModel,
                Pill::ModelLoaded,
                Pill::Inserted("Hei.".into()),
            ]
        );
        assert_eq!(
            pills(
                &mut screen,
                vec![
                    Event::ModelFreed,
                    recording(2),
                    Event::ModelLoading("nb-whisper-large".into()),
                    Event::ModelLoaded(skald_engine::Compute::Metal),
                    Event::Carving { take: 2 },
                ]
            ),
            [Pill::Record { hands_free: false }, Pill::Release],
            "loaded while the user spoke, it is not told of"
        );
    }

    #[test]
    fn the_menu_and_the_window_follow_the_model_in_and_out_of_memory() {
        let mut screen = Screen::default();
        let shown = |screen: &Screen| {
            let window = screen.settings(BTreeMap::new(), None, None);
            assert_eq!(screen.tray().model, window.model_in_memory);
            assert_eq!(screen.tray().memory, window.memory);
            window.model_in_memory
        };
        assert_eq!(shown(&screen), ModelInMemory::Loading, "as it starts");
        screen.apply(Event::ModelLoaded(skald_engine::Compute::Metal));
        assert_eq!(shown(&screen), ModelInMemory::Loaded);
        screen.apply(Event::ModelFreed);
        assert_eq!(shown(&screen), ModelInMemory::Freed);
        screen.apply(Event::ModelLoading("nb-whisper-large".into()));
        assert_eq!(shown(&screen), ModelInMemory::Loading);
    }

    #[test]
    fn the_window_is_drawn_again_only_when_a_number_of_the_memory_reads_otherwise() {
        let card = |used: u64| Memory::new(Place::Card, 16 << 30, used, 1 << 30);
        let mut screen = loaded();
        assert!(!screen.set_memory(None).settings, "still not known");
        assert!(screen.set_memory(card(3 << 30)).settings);
        assert!(!screen.set_memory(card((3 << 30) + 4096)).settings);
        assert!(screen.set_memory(card(40 << 20)).settings);
        assert_eq!(screen.tray().memory, card(40 << 20));
        assert!(screen.set_memory(None).settings);
    }

    #[test]
    fn a_take_drives_the_overlay_from_the_first_reading_to_its_text() {
        let mut screen = loaded();
        assert_eq!(
            pills(
                &mut screen,
                vec![
                    recording(1),
                    Event::Level(-30.0),
                    Event::Carving { take: 1 },
                    Event::Level(-20.0),
                    Event::Ended {
                        take: 1,
                        ending: Ending::Inserted("Hei.".into()),
                    },
                ]
            ),
            [
                Pill::Record { hands_free: false },
                Pill::Level(-30.0),
                Pill::Release,
                Pill::Inserted("Hei.".into()),
            ]
        );
    }

    #[test]
    fn a_hands_free_take_shows_hands_free_and_silence_names_the_microphone() {
        let mut screen = loaded();
        assert_eq!(
            pills(
                &mut screen,
                vec![
                    Event::Recording {
                        take: 4,
                        hands_free: true
                    },
                    Event::Carving { take: 4 },
                    Event::Ended {
                        take: 4,
                        ending: Ending::HeardNothing {
                            microphone: "Yeti".into()
                        },
                    },
                ]
            ),
            [
                Pill::Record { hands_free: true },
                Pill::Release,
                Pill::HeardNothing("Yeti".into()),
            ]
        );
    }

    #[test]
    fn an_earlier_take_s_end_leaves_the_take_on_screen_alone() {
        let mut screen = loaded();
        let shown = pills(
            &mut screen,
            vec![
                recording(1),
                Event::Carving { take: 1 },
                recording(2),
                Event::Ended {
                    take: 1,
                    ending: Ending::Inserted("Første.".into()),
                },
                Event::Level(-25.0),
                Event::Cancelled { take: 2 },
                Event::Ended {
                    take: 2,
                    ending: Ending::Failed("out of memory".into()),
                },
            ],
        );
        assert_eq!(
            shown,
            [
                Pill::Record { hands_free: false },
                Pill::Release,
                Pill::Record { hands_free: false },
                Pill::Level(-25.0),
                Pill::Cancel,
            ]
        );
    }

    #[test]
    fn a_text_not_inserted_or_a_failed_take_says_so_and_microphone_changes_always_show() {
        let mut screen = loaded();
        assert_eq!(
            pills(
                &mut screen,
                vec![
                    recording(1),
                    Event::Carving { take: 1 },
                    Event::Ended {
                        take: 1,
                        ending: Ending::NotInserted("Hei.".into()),
                    },
                    recording(2),
                    Event::Carving { take: 2 },
                    Event::Ended {
                        take: 2,
                        ending: Ending::Failed("out of memory".into()),
                    },
                    Event::MicrophoneChanged("Shure MV7".into()),
                    Event::Level(-20.0),
                ]
            ),
            [
                Pill::Record { hands_free: false },
                Pill::Release,
                Pill::NotInserted,
                Pill::Record { hands_free: false },
                Pill::Release,
                Pill::TranscriptionFailed,
                Pill::MicrophoneChanged("Shure MV7".into()),
            ]
        );
    }

    #[test]
    fn a_take_without_a_microphone_says_so_and_takes_the_pill_from_one_being_carved() {
        let mut screen = loaded();
        let shown = pills(
            &mut screen,
            vec![
                recording(1),
                Event::Carving { take: 1 },
                Event::NoMicrophone,
                Event::Ended {
                    take: 1,
                    ending: Ending::Inserted("Første.".into()),
                },
            ],
        );
        assert_eq!(
            shown,
            [
                Pill::Record { hands_free: false },
                Pill::Release,
                Pill::NoMicrophone,
            ]
        );
        assert_eq!(screen.tray().activity, Activity::Idle);
    }

    #[test]
    fn a_microphone_that_will_not_open_is_named_and_takes_the_pill_from_one_being_carved() {
        let mut screen = loaded();
        let shown = pills(
            &mut screen,
            vec![
                recording(1),
                Event::Carving { take: 1 },
                Event::MicrophoneNotOpened {
                    microphone: "Shure MV7".into(),
                    error: skald_audio::CaptureError::Busy,
                },
                Event::Ended {
                    take: 1,
                    ending: Ending::Inserted("Første.".into()),
                },
            ],
        );
        assert_eq!(
            shown,
            [
                Pill::Record { hands_free: false },
                Pill::Release,
                Pill::MicrophoneNotOpened("Shure MV7".into()),
            ]
        );
        assert_eq!(screen.tray().activity, Activity::Idle);
    }

    #[test]
    fn the_dot_is_red_while_recording_and_gold_while_any_take_waits_for_its_text() {
        let mut screen = Screen::default();
        let activity = |screen: &Screen| screen.tray().activity;
        assert_eq!(activity(&screen), Activity::Idle);
        screen.apply(recording(1));
        assert_eq!(activity(&screen), Activity::Recording);
        screen.apply(Event::Carving { take: 1 });
        assert_eq!(activity(&screen), Activity::Transcribing);
        screen.apply(recording(2));
        assert_eq!(activity(&screen), Activity::Recording);
        screen.apply(Event::Carving { take: 2 });
        screen.apply(Event::Ended {
            take: 1,
            ending: Ending::Failed("out of memory".into()),
        });
        assert_eq!(activity(&screen), Activity::Transcribing, "take 2 waits");
        screen.apply(Event::Ended {
            take: 2,
            ending: Ending::Failed("out of memory".into()),
        });
        assert_eq!(activity(&screen), Activity::Idle);
        screen.apply(recording(3));
        screen.apply(Event::Cancelled { take: 3 });
        assert_eq!(activity(&screen), Activity::Idle);
    }

    #[test]
    fn the_menu_lists_the_microphones_connected_and_an_unplugged_pin_last() {
        let mut screen = Screen::default();
        let mut config = Config::default();
        config.pinned_microphone = Some("AirPods".into());
        config.language = Language::Nynorsk;
        config.hold_key = HoldKey::RightControl;
        screen.apply(Event::Settings(Arc::new(config.clone())));
        screen.apply(Event::Microphones(MicrophoneList {
            connected: vec!["MacBook Pro-mikrofon".into(), "Shure MV7".into()],
            in_use: Some("Shure MV7".into()),
        }));
        let mut state = State::default();
        for text in ["Eldst.", "Nyest."] {
            state.history.push(
                Entry {
                    text: text.into(),
                    unix_ms: 1,
                    microphone: "Shure MV7".into(),
                },
                true,
            );
        }
        screen.apply(Event::State(state));

        let tray = screen.tray();
        let listed: Vec<(&str, bool)> = tray
            .microphones
            .iter()
            .map(|m| (m.name.as_str(), m.connected))
            .collect();
        assert_eq!(
            listed,
            [
                ("MacBook Pro-mikrofon", true),
                ("Shure MV7", true),
                ("AirPods", false)
            ]
        );
        assert!(tray.microphones.iter().all(|m| m.id == m.name));
        assert_eq!(tray.in_use.as_deref(), Some("Shure MV7"));
        assert_eq!(tray.pinned.as_deref(), Some("AirPods"));
        assert_eq!(tray.language, Language::Nynorsk);
        assert_eq!(tray.hold_key, HoldKey::RightControl);
        assert_eq!(tray.latest_texts, ["Nyest.", "Eldst."]);

        // Plugged in, the pinned microphone is listed once; a blank pin is none.
        config.pinned_microphone = Some("Shure MV7".into());
        screen.set_config(Arc::new(config.clone()));
        assert_eq!(screen.tray().microphones.len(), 2);
        config.pinned_microphone = Some(" ".into());
        screen.set_config(Arc::new(config));
        assert_eq!(screen.tray().pinned, None);
    }

    #[test]
    fn the_theme_and_the_settings_window_hear_only_of_their_own_changes() {
        let mut screen = Screen::default();
        let mut config = Config::default();
        config.set_sound_set(skald_core::config::SoundSet::Tromme);
        let changed = screen.apply(Event::Settings(Arc::new(config.clone())));
        assert!(changed.settings);
        assert!(!changed.theme && !changed.hold_key && !changed.language);
        config.overlay_theme = OverlayTheme::System;
        let changed = screen.set_config(Arc::new(config.clone()));
        assert!(changed.theme && changed.settings && !changed.hold_key);
        assert_eq!(screen.theme(), &OverlayTheme::System);
        config.hold_key = HoldKey::Unknown("right-option".into());
        let changed = screen.set_config(Arc::new(config.clone()));
        assert!(changed.hold_key && changed.settings && !changed.theme);
        assert_eq!(screen.hold_key(), &HoldKey::Unknown("right-option".into()));
        assert_eq!(
            screen.set_config(Arc::new(config)),
            Changed::default(),
            "the same settings again"
        );

        assert!(!screen.apply(Event::Level(-20.0)).settings);
        assert!(!screen.apply(Event::State(State::default())).settings);
        assert!(
            screen
                .apply(Event::ModelLoaded(skald_engine::Compute::Metal))
                .settings
        );
    }

    #[test]
    fn a_file_that_cannot_be_read_is_shown_until_a_good_one_is_taken_in() {
        let mut screen = Screen::default();
        let broken = ConfigError {
            path: "/Users/kari/Library/Application Support/Skald/config.toml".into(),
            reason: "TOML parse error at line 4".into(),
            line: Some(4),
        };
        let changed = screen.apply(Event::ConfigBroken(broken.clone()));
        assert!(changed.settings && !changed.theme && !changed.language);
        let shown = screen.settings(BTreeMap::new(), None, None).broken_config;
        assert_eq!(
            shown,
            Some(skald_settings::BrokenConfig {
                path: broken.path.clone(),
                line: Some(4),
            })
        );
        assert_eq!(
            screen.settings(BTreeMap::new(), None, None).config,
            Config::default(),
            "the settings from before stay"
        );
        assert!(
            !screen.apply(Event::ConfigBroken(broken)).settings,
            "the same again"
        );

        // Mended, even to the settings in use, the window stops saying so.
        let changed = screen.apply(Event::Settings(Arc::new(Config::default())));
        assert!(changed.settings);
        assert_eq!(
            screen.settings(BTreeMap::new(), None, None).broken_config,
            None
        );
    }

    #[test]
    fn choosing_nynorsk_turns_the_menu_the_overlay_and_the_windows_at_once() {
        let mut screen = Screen::default();
        let mut config = Config::default();
        screen.apply(Event::Settings(Arc::new(config.clone())));
        assert_eq!(screen.language(), Language::Bokmal);

        // As the menu's «Skriftspråk ▸ Nynorsk» and the settings window write it.
        config.language = Language::Nynorsk;
        let changed = screen.set_config(Arc::new(config.clone()));
        assert!(
            changed.language,
            "the overlay and the first-run window are told"
        );
        assert!(
            changed.settings,
            "the settings window is handed its model again"
        );
        assert!(!changed.theme && !changed.hold_key);
        assert_eq!(screen.language(), Language::Nynorsk);
        assert_eq!(screen.tray().language, Language::Nynorsk);
        assert_eq!(
            screen.settings(BTreeMap::new(), None, None).config.language,
            Language::Nynorsk
        );
        let menu = screen.tray().menu();
        assert!(
            menu.iter().any(|entry| matches!(
                entry,
                skald_tray::menu::Entry::Choice(choice) if choice.title == "Innstillingar …"
            )),
            "{menu:?}"
        );

        // Read back from the file by the loop, the same language changes nothing more.
        let again = screen.apply(Event::Settings(Arc::new(config.clone())));
        assert!(!again.language && !again.settings);

        config.language = Language::Bokmal;
        assert!(screen.set_config(Arc::new(config)).language);
        assert_eq!(screen.tray().language, Language::Bokmal);
    }

    #[test]
    fn the_settings_window_counts_tokens_only_with_a_model_loaded() {
        let mut screen = Screen::default();
        let counter = || Some(TokenCounter::new(223, |text: &str| text.len()));
        let model = screen.settings(BTreeMap::new(), None, counter());
        assert!(model.tokens.is_none());
        assert_eq!(model.version, env!("CARGO_PKG_VERSION"));
        screen.apply(Event::ModelLoaded(skald_engine::Compute::Metal));
        screen.apply(Event::Microphones(MicrophoneList {
            connected: vec!["Yeti".into()],
            in_use: Some("Yeti".into()),
        }));
        let model = screen.settings(BTreeMap::new(), None, counter());
        assert_eq!(model.tokens.unwrap().count("Skald"), 5);
        assert_eq!(model.microphones.in_use.as_deref(), Some("Yeti"));
    }

    #[test]
    fn while_another_model_loads_the_window_says_so_and_counts_nothing() {
        let mut screen = Screen::default();
        let counter = || Some(TokenCounter::new(223, |text: &str| text.len()));
        screen.apply(Event::ModelLoaded(skald_engine::Compute::Metal));

        let changed = screen.apply(Event::ModelLoading("nb-asr-bokfink".into()));
        assert!(changed.settings);
        let model = screen.settings(BTreeMap::new(), Some("nb-whisper-large".into()), counter());
        assert_eq!(model.loading_model.as_deref(), Some("nb-asr-bokfink"));
        assert_eq!(model.wanted_model.as_deref(), Some("nb-whisper-large"));
        assert!(model.tokens.is_none(), "the other model counts differently");
        assert_eq!(
            test_dictation(&Event::ModelLoading("nb-asr-bokfink".into())),
            None
        );

        screen.apply(Event::ModelLoaded(skald_engine::Compute::Metal));
        let model = screen.settings(BTreeMap::new(), None, counter());
        assert_eq!(model.loading_model, None);
        assert!(model.tokens.is_some());
    }

    fn release(version: &str) -> Release {
        Release {
            version: version.parse().unwrap(),
        }
    }

    #[test]
    fn a_newer_release_reaches_om_and_the_menu_once_and_an_older_one_never() {
        let mut screen = Screen {
            build: Some("0.1.0-rc.2".parse().unwrap()),
            install: Install::Homebrew,
            ..Screen::default()
        };
        let (changed, news) = screen.release_found(release("0.1.0"), false);
        assert!(
            changed.settings && news,
            "a pre-release build hears of its release"
        );
        assert_eq!(screen.tray().new_version.as_deref(), Some("0.1.0"));
        let model = screen.settings(BTreeMap::new(), None, None);
        assert_eq!(model.new_release, Some(release("0.1.0")));
        assert_eq!(model.install, Install::Homebrew);

        let (changed, news) = screen.release_found(release("0.1.0"), false);
        assert!(!changed.settings && !news, "the same release a day later");

        screen.build = Some("0.1.0".parse().unwrap());
        let (changed, news) = screen.release_found(release("0.1.0"), false);
        assert!(changed.settings && !news, "not offered to the same version");
        assert_eq!(screen.tray().new_version, None);
        screen.release_found(release("0.0.9"), false);
        assert_eq!(screen.tray().new_version, None, "nor to a newer build");
    }

    #[test]
    fn skald_downloads_only_where_it_can_and_its_switch_is_on() {
        let mut screen = Screen::default();
        assert!(!screen.downloads(), "a build that cannot replace itself");
        assert_eq!(
            screen.set_updating(Updating::Ready("0.1.1".parse().unwrap())),
            Changed::default(),
            "nothing to show where it cannot"
        );
        assert_eq!(
            screen.update_now(),
            Changed::default(),
            "nor «Oppdater nå» to click"
        );
        assert!(!screen.downloads());
        screen.can_update_itself();
        assert!(screen.downloads());
        let mut off = (*screen.config).clone();
        off.set_update_automatically(false);
        let changed = screen.set_config(Arc::new(off.clone()));
        assert!(
            changed.self_update && changed.release_check,
            "the one switch rules the daily check too"
        );
        assert!(!screen.downloads());
        // As an agent's `config set` or an old file could leave them, past the setters.
        off.update_automatically = true;
        off.check_for_new_versions = false;
        screen.set_config(Arc::new(off));
        assert!(!screen.downloads(), "with the check off nothing is found");
    }

    #[test]
    fn the_daily_check_follows_the_switch_om_shows_for_how_skald_was_installed() {
        let mut updating_off = Config::default();
        updating_off.set_update_automatically(false);
        let mut homebrew = Screen {
            install: Install::Homebrew,
            ..Screen::default()
        };
        homebrew.set_config(Arc::new(updating_off.clone()));
        assert!(
            homebrew.checks_daily(),
            "a package manager's Skald goes by «Se etter nye versjoner»"
        );

        let mut itself = Screen::default();
        itself.can_update_itself();
        assert!(itself.checks_daily(), "on by default");
        let changed = itself.set_config(Arc::new(updating_off));
        assert!(changed.release_check);
        assert!(
            !itself.checks_daily(),
            "«Oppdater Skald automatisk» off: never on the network by itself"
        );

        // Written by 0.1.3 after «Se etter nye versjoner» was turned off.
        let old =
            Config::from_toml("check_for_new_versions = false\nupdate_automatically = true\n")
                .unwrap();
        let mut itself = Screen::default();
        itself.can_update_itself();
        itself.set_config(Arc::new(old));
        assert!(
            !itself.checks_daily() && !itself.downloads(),
            "a file with the check turned off keeps Skald off the network"
        );
        assert!(
            !itself
                .settings(BTreeMap::new(), None, None)
                .config
                .update_automatically
        );
    }

    #[test]
    fn turning_oppdater_skald_automatisk_off_forgets_the_release_the_daily_check_found() {
        let mut screen = Screen {
            build: Some("0.1.0".parse().unwrap()),
            ..Screen::default()
        };
        screen.can_update_itself();
        screen.release_found(release("0.1.1"), false);
        assert_eq!(screen.tray().new_version.as_deref(), Some("0.1.1"));
        let mut off = Config::default();
        off.set_update_automatically(false);
        screen.set_config(Arc::new(off));
        assert_eq!(screen.tray().new_version, None);
        let (_, news) = screen.release_found(release("0.1.1"), false);
        assert!(
            !news,
            "an answer on its way after the switch was turned off"
        );
    }

    #[test]
    fn oppdater_naa_downloads_with_the_switch_off_and_goes_on_through_a_turn_of_it() {
        let mut screen = Screen {
            build: Some("0.1.0".parse().unwrap()),
            ..Screen::default()
        };
        screen.can_update_itself();
        let mut off = Config::default();
        off.set_update_automatically(false);
        screen.set_config(Arc::new(off.clone()));
        screen.asking_by_hand();
        screen.release_found(release("0.1.1"), true);
        screen.answered_by_hand_with(true);
        assert!(!screen.downloads(), "found by hand, nothing downloaded yet");
        let model = screen.settings(BTreeMap::new(), None, None);
        assert!(model.release_by_hand && !model.update_by_hand);

        assert!(screen.update_now().settings);
        assert!(
            screen.downloads(),
            "«Oppdater nå» downloads with the switch off"
        );
        assert!(
            !screen.update_now().settings,
            "a second click changes nothing"
        );
        assert!(screen.settings(BTreeMap::new(), None, None).update_by_hand);
        assert_eq!(
            screen.version_check().newer.unwrap().update,
            skald_control::protocol::HowToUpdate::Button,
            "until the download has started"
        );
        screen.set_updating(Updating::Downloading("0.1.1".parse().unwrap()));

        screen.set_config(Arc::new(Config::default()));
        let changed = screen.set_config(Arc::new(off));
        assert!(changed.self_update);
        assert!(
            screen.downloads(),
            "turned on and off, the switch leaves a download the user asked for"
        );
    }

    #[test]
    fn a_downloaded_release_shows_as_the_restart_in_the_menu_and_om() {
        let mut screen = Screen::default();
        screen.can_update_itself();
        let changed = screen.set_updating(Updating::Ready("0.1.1".parse().unwrap()));
        assert!(changed.settings);
        assert_eq!(screen.tray().restart_version.as_deref(), Some("0.1.1"));
        assert_eq!(
            screen.settings(BTreeMap::new(), None, None).updating,
            Some(Updating::Ready("0.1.1".parse().unwrap()))
        );
        screen.set_updating(Updating::Idle);
        assert_eq!(screen.tray().restart_version, None);
    }

    #[test]
    fn turning_the_check_off_forgets_the_release_and_ignores_an_answer_on_its_way() {
        let mut screen = Screen {
            build: Some("0.1.0".parse().unwrap()),
            ..Screen::default()
        };
        screen.release_found(release("0.1.1"), false);
        let mut off = Config::default();
        off.check_for_new_versions = false;
        let changed = screen.set_config(Arc::new(off));
        assert!(changed.release_check && changed.settings);
        assert!(!screen.checks_daily());
        assert_eq!(screen.tray().new_version, None);
        assert_eq!(
            screen.settings(BTreeMap::new(), None, None).new_release,
            None
        );

        let (_, news) = screen.release_found(release("0.1.2"), false);
        assert!(
            !news,
            "an answer that arrives after the switch was turned off"
        );
        assert_eq!(screen.tray().new_version, None);

        let changed = screen.set_config(Arc::new(Config::default()));
        assert!(changed.release_check, "turned on again");
    }

    #[test]
    fn a_check_by_hand_keeps_a_newer_release_with_the_switch_off_and_says_what_came_of_it() {
        let mut screen = Screen {
            build: Some("0.1.0".parse().unwrap()),
            ..Screen::default()
        };
        let mut off = Config::default();
        off.check_for_new_versions = false;
        screen.set_config(Arc::new(off));

        assert!(screen.asking_by_hand().settings);
        assert_eq!(
            screen.settings(BTreeMap::new(), None, None).checked_by_hand,
            Some(CheckByHand::Asking)
        );
        let (changed, news) = screen.release_found(release("0.1.1"), true);
        assert!(
            changed.settings && news,
            "found by hand with the switch off"
        );
        screen.answered_by_hand_with(true);
        assert_eq!(screen.tray().new_version.as_deref(), Some("0.1.1"));
        let model = screen.settings(BTreeMap::new(), None, None);
        assert_eq!(model.new_release, Some(release("0.1.1")));
        assert_eq!(
            model.checked_by_hand,
            Some(CheckByHand::Newer("0.1.1".parse().unwrap()))
        );
        assert!(!model.config.check_for_new_versions, "the switch stays off");
        assert!(model.release_by_hand);
        let mut other = (*screen.config).clone();
        other.overlay_theme = OverlayTheme::Rund;
        screen.set_config(Arc::new(other));
        assert_eq!(
            screen.tray().new_version.as_deref(),
            Some("0.1.1"),
            "kept through another change with the switch off"
        );

        screen.release_found(release("0.1.0"), true);
        screen.answered_by_hand_with(true);
        assert_eq!(
            screen.settings(BTreeMap::new(), None, None).checked_by_hand,
            Some(CheckByHand::Newest)
        );
        assert_eq!(screen.tray().new_version, None);

        screen.answered_by_hand_with(false);
        assert_eq!(
            screen.settings(BTreeMap::new(), None, None).checked_by_hand,
            Some(CheckByHand::NoAnswer)
        );
    }

    #[test]
    fn the_answer_by_hand_goes_when_the_window_opens_anew_unless_it_is_still_asking() {
        let mut screen = Screen::default();
        screen.asking_by_hand();
        screen.forget_answer_by_hand();
        assert_eq!(
            screen.settings(BTreeMap::new(), None, None).checked_by_hand,
            Some(CheckByHand::Asking)
        );
        screen.answered_by_hand_with(true);
        screen.forget_answer_by_hand();
        assert_eq!(
            screen.settings(BTreeMap::new(), None, None).checked_by_hand,
            None
        );
    }

    #[test]
    fn the_command_line_hears_what_om_shows() {
        let mut screen = Screen {
            build: Some("0.1.0".parse().unwrap()),
            install: Install::Scoop,
            ..Screen::default()
        };
        assert_eq!(screen.version_check().newer, None);
        screen.release_found(release("0.1.1"), true);
        let newer = screen.version_check().newer.unwrap();
        assert_eq!(newer.version, "0.1.1");
        assert_eq!(
            newer.update,
            skald_control::protocol::HowToUpdate::Command {
                manager: "Scoop".into(),
                command: "scoop update skald".into(),
            }
        );
    }

    #[test]
    fn menu_entries_make_the_same_changes_as_the_settings_window() {
        assert_eq!(
            change_for(&TrayAction::PinMicrophone("Yeti".into())),
            Some(Change::PinMicrophone(Some("Yeti".into())))
        );
        assert_eq!(
            change_for(&TrayAction::UnpinMicrophone),
            Some(Change::PinMicrophone(None))
        );
        assert_eq!(
            change_for(&TrayAction::SetLanguage(Language::Nynorsk)),
            Some(Change::Language(Language::Nynorsk))
        );
        for action in [
            TrayAction::CopyText("Hei.".into()),
            TrayAction::OpenSettings,
            TrayAction::OpenAbout,
            TrayAction::RestartToUpdate,
            TrayAction::Quit,
        ] {
            assert_eq!(change_for(&action), None, "{action:?}");
        }
    }

    #[test]
    fn the_first_run_s_test_follows_the_take_from_the_key_to_its_text() {
        assert_eq!(
            test_dictation(&Event::ModelLoaded(skald_engine::Compute::Metal)),
            Some(TestDictation::Listening)
        );
        assert_eq!(
            test_dictation(&recording(1)),
            Some(TestDictation::Recording)
        );
        assert_eq!(
            test_dictation(&Event::Carving { take: 1 }),
            Some(TestDictation::Transcribing)
        );
        for ending in [
            Ending::Inserted("Hei, dette er en prøve.".into()),
            Ending::NotInserted("Hei, dette er en prøve.".into()),
        ] {
            assert_eq!(
                test_dictation(&Event::Ended { take: 1, ending }),
                Some(TestDictation::Heard {
                    text: "Hei, dette er en prøve.".into()
                }),
                "the window says whether the text reached its field"
            );
        }
        assert_eq!(
            test_dictation(&Event::Ended {
                take: 1,
                ending: Ending::HeardNothing {
                    microphone: "Yeti".into()
                }
            }),
            Some(TestDictation::HeardNothing {
                microphone: "Yeti".into()
            })
        );
        assert_eq!(
            test_dictation(&Event::Ended {
                take: 1,
                ending: Ending::Failed("out of memory".into())
            }),
            Some(TestDictation::Failed(TestFailure::TranscriptionFailed(
                "out of memory".into()
            )))
        );
        assert_eq!(
            test_dictation(&Event::NoMicrophone),
            Some(TestDictation::Failed(TestFailure::NoMicrophone))
        );
        assert_eq!(
            test_dictation(&Event::MicrophoneNotOpened {
                microphone: "Shure MV7".into(),
                error: skald_audio::CaptureError::UnsupportedFormat("24-bit".into()),
            }),
            Some(TestDictation::Failed(TestFailure::MicrophoneNotOpened {
                microphone: "Shure MV7".into(),
                why: MicrophoneProblem::UnsupportedFormat("24-bit".into()),
            })),
            "the window words the reason in its own language"
        );
        assert_eq!(
            test_dictation(&Event::Cancelled { take: 1 }),
            Some(TestDictation::Listening)
        );
        assert_eq!(test_dictation(&Event::Level(-20.0)), None);
        assert_eq!(test_dictation(&Event::State(State::default())), None);
    }

    #[test]
    fn each_model_to_download_is_on_disk_or_arriving() {
        let scratch = Scratch::new("screen-models");
        let mut downloading = HashMap::new();
        let states = model_states(&scratch.0, &downloading);
        assert_eq!(
            states.get("nb-whisper-large"),
            Some(&ModelState::OnDisk(Status::Missing))
        );
        assert_eq!(
            states.get("nordlyd"),
            Some(&ModelState::OnDisk(Status::Missing))
        );
        assert_eq!(
            states.get("nb-whisper-large-q5"),
            Some(&ModelState::OnDisk(Status::Missing))
        );
        downloading.insert("nb-whisper-large".to_owned(), 1_000);
        assert_eq!(
            model_states(&scratch.0, &downloading).get("nb-whisper-large"),
            Some(&ModelState::Downloading { received: 1_000 })
        );
    }
}
