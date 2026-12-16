//! What the app hands the window: the model to download and how far it has come, the test dictation, and
//! how to read the permissions.

use std::fmt;

use skald_core::config::{HoldKey, Language};
use skald_models::{MODELS, Model, Status};

use crate::download::Download;
use crate::format;
use crate::welcome::Welcome;

/// What the window shows of the app's work. The app keeps one, changes it as the download and the test
/// move on, and hands it to the window each time.
#[derive(Debug, Clone, PartialEq)]
pub struct FirstRunModel {
    pub platform: Platform,
    /// The written standard of the window's words, as the configuration's `language` says (D-66). The
    /// app hands the model again when it changes, and the window is drawn in it at once.
    pub language: Language,
    pub hold_key: HoldKey,
    /// The step before the model, with Skriftspråk and start at login, for a user who has never run Skald;
    /// `None` for one who has, so they are not asked again (D-104).
    pub welcome: Option<Welcome>,
    /// The models the model step offers, in the registry's order.
    pub models: Vec<ModelOption>,
    /// The chosen model, which the configuration names and «Last ned» fetches.
    pub model: ModelCard,
    pub download: Download,
    pub test: TestDictation,
    /// The machine has no GPU with a Vulkan driver, so the model will compute on the CPU, and the model's
    /// step says so.
    pub no_vulkan: bool,
    pub listed_as: ListedAs,
}

/// Whom the system's settings list Skald's permissions under. macOS asks on behalf of the program Skald
/// was started from, so a Skald started from a terminal is listed as that terminal.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ListedAs {
    /// Skald itself, as Skald.app.
    #[default]
    Skald,
    /// The program Skald was started from, with its name as the settings show it when it was found.
    StartedFrom(Option<String>),
}

/// What the model's step says when [`FirstRunModel::no_vulkan`] holds.
pub fn no_vulkan(say: Language) -> &'static str {
    say.pick(
        "Fant ingen skjermkortdriver med Vulkan, så talemodellen regner på prosessoren og bruker \
         lengre tid.",
        "Fann ingen skjermkortdrivar med Vulkan, så talemodellen reknar på prosessoren og brukar \
         lengre tid.",
    )
}

impl FirstRunModel {
    /// For this machine, with the default hold key, offering every model Skald can download, none of them
    /// downloaded but `model` as `status` says.
    pub fn new(model: ModelCard, status: Status) -> Self {
        let models = ModelOption::all(|option| (option.id == model.id).then_some(status));
        Self {
            platform: Platform::CURRENT,
            language: Language::default(),
            hold_key: HoldKey::default(),
            welcome: None,
            models,
            model,
            download: Download::from_status(status),
            test: TestDictation::NotStarted,
            no_vulkan: false,
            listed_as: ListedAs::Skald,
        }
    }

    /// The model is in place and checked, and every permission is granted: Skald can take dictation.
    pub fn ready(&self, permissions: &Permissions) -> bool {
        self.download == Download::Ready && permissions.granted(self.platform)
    }

    /// The user chose another model in the model step: its card, and its download as `status`, what the
    /// models folder holds of it, says. The model chosen before keeps whether it is downloaded.
    pub fn choose_model(&mut self, model: ModelCard, status: Status) {
        let ready = self.download == Download::Ready;
        let (before, now) = (self.model.id, model.id);
        for option in &mut self.models {
            if option.id == before {
                option.downloaded = ready;
            }
            if option.id == now {
                option.downloaded = status == Status::Ready;
            }
        }
        self.model = model;
        self.download = Download::from_status(status);
    }

    /// Another model can be chosen: none is being downloaded, so nothing is fetched for a model no longer
    /// chosen.
    pub fn can_choose_model(&self) -> bool {
        !self.download.is_running()
    }
}

/// A model the model step offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelOption {
    pub id: &'static str,
    pub name: &'static str,
    pub size: u64,
    /// Shown as «beta» beside its name, as in Settings.
    pub beta: bool,
    /// In place and checked.
    pub downloaded: bool,
}

impl ModelOption {
    /// Every model Skald can download, in the registry's order, with what the models folder holds of each
    /// as `status` says; `None` counts as nothing.
    pub fn all(status: impl Fn(&Model) -> Option<Status>) -> Vec<Self> {
        MODELS
            .iter()
            .filter_map(|model| {
                let file = model.file()?;
                Some(Self {
                    id: model.id,
                    name: model.name,
                    size: file.size,
                    beta: model.beta,
                    downloaded: status(model) == Some(Status::Ready),
                })
            })
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    MacOs,
    Windows,
    Linux,
}

impl Platform {
    pub const CURRENT: Platform = if cfg!(target_os = "macos") {
        Platform::MacOs
    } else if cfg!(windows) {
        Platform::Windows
    } else {
        Platform::Linux
    };

    pub fn asks_for_accessibility(self) -> bool {
        self == Platform::MacOs
    }
}

/// Whether the system lets Skald use something it guards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Granted,
    /// Not granted, and the system can still be asked: it shows its own prompt.
    NotAsked,
    /// Refused; only the system's settings can undo it.
    Denied,
    /// A policy on the machine forbids it, and the user cannot change that.
    Restricted,
}

/// How the window reads the permissions, which it does when it opens, each time it comes to the front,
/// and each second while one is missing, so it sees a grant made in the system's settings. The app passes in the system's own
/// checks; asking never shows a prompt.
pub struct PermissionChecks {
    pub microphone: Box<dyn Fn() -> Access>,
    /// Whether Accessibility is granted. Asked on macOS only.
    pub accessibility: Box<dyn Fn() -> bool>,
}

impl PermissionChecks {
    /// `asked_for_accessibility` says whether this window has asked the system for Accessibility.
    pub fn read(&self, platform: Platform, asked_for_accessibility: bool) -> Permissions {
        let accessibility = if platform.asks_for_accessibility() {
            Permissions::accessibility((self.accessibility)(), asked_for_accessibility)
        } else {
            Access::Granted
        };
        Permissions {
            microphone: (self.microphone)(),
            accessibility,
        }
    }
}

impl fmt::Debug for PermissionChecks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PermissionChecks").finish_non_exhaustive()
    }
}

/// The permissions as the window last read them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permissions {
    pub microphone: Access,
    pub accessibility: Access,
}

impl Permissions {
    pub fn granted(&self, platform: Platform) -> bool {
        self.microphone == Access::Granted
            && (!platform.asks_for_accessibility() || self.accessibility == Access::Granted)
    }

    /// Whether a permission is granted here that was not in `before`.
    pub fn newly_granted(&self, before: &Permissions) -> bool {
        let turned = |now: Access, then: Access| now == Access::Granted && then != Access::Granted;
        turned(self.microphone, before.microphone)
            || turned(self.accessibility, before.accessibility)
    }

    /// macOS says only whether Accessibility is granted, not whether the user was ever asked. Until the
    /// window has asked, the system's prompt can still help; after that, only System Settings can.
    pub fn accessibility(granted: bool, asked: bool) -> Access {
        match (granted, asked) {
            (true, _) => Access::Granted,
            (false, false) => Access::NotAsked,
            (false, true) => Access::Denied,
        }
    }
}

/// The chosen model as the model step presents it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelCard {
    /// What the configuration names it by.
    pub id: &'static str,
    pub name: &'static str,
    /// In bytes.
    pub size: u64,
    /// SPDX identifier.
    pub licence: &'static str,
    /// Who made the model, in bokmål and in nynorsk.
    pub credit: [&'static str; 2],
    /// The pinned SHA-256 the file is checked against, lowercase hex.
    pub sha256: String,
    /// The page of the repository the file is downloaded from.
    pub home: String,
}

impl ModelCard {
    /// `None` for a model this Skald cannot download.
    pub fn of(model: &Model) -> Option<Self> {
        let file = model.file()?;
        Some(Self {
            id: model.id,
            name: model.name,
            size: file.size,
            licence: model.licence,
            credit: [model.credit, model.credit_nynorsk],
            sha256: file.sha256.to_string(),
            home: file.home().to_owned(),
        })
    }
}

impl ModelCard {
    /// Who made the model, in the window's language.
    pub fn credit_in(&self, say: Language) -> &'static str {
        let [bokmal, nynorsk] = self.credit;
        say.pick(bokmal, nynorsk)
    }

    /// Where the file comes from and what it is checked against: «Filen lastes ned fra
    /// huggingface.co/NbAiLab/nb-whisper-large og kontrolleres mot SHA-256 0f2f66f2…a33e76 før den tas i
    /// bruk.»
    pub fn origin_in(&self, say: Language) -> String {
        let home = self.home.trim_start_matches("https://");
        let hash = format::short_hash(&self.sha256);
        say.pick(
            format!(
                "Filen lastes ned fra {home} og kontrolleres mot SHA-256 {hash} før den tas i bruk."
            ),
            format!(
                "Fila blir lasta ned frå {home} og kontrollert mot SHA-256 {hash} før ho blir teken i \
                 bruk."
            ),
        )
    }
}

/// The test dictation in step three, as the app's pipeline runs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestDictation {
    NotStarted,
    /// The model loads before the first take, which takes a few seconds.
    Loading,
    /// Waiting for the hold key.
    Listening,
    Recording,
    Transcribing,
    /// The take's text, as it was inserted.
    Heard {
        text: String,
    },
    HeardNothing {
        microphone: String,
    },
    /// The test could not run, for the reason the app found; the window words it.
    Failed(TestFailure),
}

/// Why the test dictation could not run, as facts the window words in its own language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestFailure {
    /// A take armed with no microphone connected.
    NoMicrophone,
    MicrophoneNotOpened {
        microphone: String,
        why: MicrophoneProblem,
    },
    /// The model failed on the take, with the engine's own words for why.
    TranscriptionFailed(String),
    /// The dictation loop stopped, with the line the terminal printed for it. That line is the
    /// terminal's, so it is in bokmål whatever the window's language (D-66).
    Stopped(String),
}

/// Why a microphone could not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MicrophoneProblem {
    NotConnected,
    PermissionDenied,
    /// Another program holds it.
    Busy,
    /// Its audio format is not one Skald reads; the system's words for it.
    UnsupportedFormat(String),
    /// The audio system failed; its words for why.
    System(String),
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;

    fn whisper() -> ModelCard {
        ModelCard::of(skald_models::find("nb-whisper-large").unwrap()).unwrap()
    }

    const GRANTED: Permissions = Permissions {
        microphone: Access::Granted,
        accessibility: Access::Granted,
    };

    #[test]
    fn the_card_carries_the_registrys_name_size_licence_and_credit() {
        let card = whisper();
        assert_eq!(card.id, "nb-whisper-large");
        assert_eq!(card.name, "NB-Whisper Large");
        assert_eq!(card.size, 3_095_033_483);
        assert_eq!(card.licence, "Apache-2.0");
        for say in [Language::Bokmal, Language::Nynorsk] {
            assert!(card.credit_in(say).contains("Nasjonalbiblioteket"));
        }
        assert!(card.credit_in(Language::Nynorsk).starts_with("Laga av"));
        assert_eq!(card.sha256.len(), 64);
        let not_open = skald_models::Model {
            availability: skald_models::Availability::NotOpen,
            ..skald_models::find("nordlyd").unwrap().clone()
        };
        assert_eq!(
            ModelCard::of(&not_open),
            None,
            "a model that cannot be downloaded has no first run"
        );
    }

    #[test]
    fn the_card_names_where_the_file_comes_from() {
        let bokfink = ModelCard::of(skald_models::find("nb-asr-bokfink").unwrap()).unwrap();
        assert_eq!(bokfink.name, "NB-ASR Bokfink");
        assert_eq!(bokfink.size, 850_423_648);
        assert_eq!(
            bokfink.origin_in(Language::Bokmal),
            "Filen lastes ned fra huggingface.co/icebit-app/nb-asr-bokfink02-gguf og kontrolleres mot \
             SHA-256 b074bc30…4e907e før den tas i bruk."
        );
        assert_eq!(
            whisper().origin_in(Language::Nynorsk),
            "Fila blir lasta ned frå huggingface.co/NbAiLab/nb-whisper-large og kontrollert mot SHA-256 \
             0f2f66f2…a33e76 før ho blir teken i bruk."
        );
        let nordlyd = ModelCard::of(skald_models::find("nordlyd").unwrap()).unwrap();
        assert_eq!(nordlyd.name, "Nordlyd 1.7B");
        assert_eq!(nordlyd.size, 2_185_030_880);
        assert_eq!(
            nordlyd.origin_in(Language::Bokmal),
            "Filen lastes ned fra huggingface.co/icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf og \
             kontrolleres mot SHA-256 0df54b4b…ffcdb4 før den tas i bruk."
        );
        let pianissimo = ModelCard::of(skald_models::find("pianissimo").unwrap()).unwrap();
        assert_eq!(pianissimo.size, 744_256_224);
        assert_eq!(pianissimo.licence, "CC-BY-4.0");
        assert!(pianissimo.credit_in(Language::Bokmal).contains("Klang"));
        assert_eq!(
            pianissimo.origin_in(Language::Bokmal),
            "Filen lastes ned fra huggingface.co/KlangAI/pianissimo-no-gguf og kontrolleres mot SHA-256 \
             e33a1bf0…b12f66 før den tas i bruk."
        );
        let q5 = ModelCard::of(skald_models::find("nb-whisper-large-q5").unwrap()).unwrap();
        assert_eq!(q5.name, "NB-Whisper Large Q5");
        assert_eq!(q5.size, 1_081_140_203);
        assert_eq!(
            q5.origin_in(Language::Bokmal),
            "Filen lastes ned fra huggingface.co/NbAiLab/nb-whisper-large og kontrolleres mot SHA-256 \
             feb5951a…ac23a2 før den tas i bruk."
        );
        for card in [bokfink, nordlyd, pianissimo, q5, whisper()] {
            skald_core::nynorsk_check::assert_nynorsk(&card.origin_in(Language::Nynorsk));
            skald_core::nynorsk_check::assert_nynorsk(card.credit_in(Language::Nynorsk));
        }
    }

    #[test]
    fn every_model_skald_downloads_is_offered_and_the_chosen_one_says_what_is_here() {
        let model = FirstRunModel::new(whisper(), Status::Ready);
        let offered: Vec<_> = model
            .models
            .iter()
            .map(|option| (option.id, option.beta, option.downloaded))
            .collect();
        assert_eq!(
            offered,
            [
                ("nb-whisper-large", false, true),
                ("nb-whisper-large-q5", false, false),
                ("nb-asr-bokfink", true, false),
                ("nordlyd", true, false),
                ("pianissimo", true, false),
            ]
        );
        assert_eq!(model.models[2].size, 850_423_648);
        assert!(model.welcome.is_none(), "asked for only by the app");
    }

    #[test]
    fn choosing_another_model_takes_its_card_and_what_of_it_is_here() {
        let mut model = FirstRunModel::new(whisper(), Status::Ready);
        let q5 = ModelCard::of(skald_models::find("nb-whisper-large-q5").unwrap()).unwrap();
        model.choose_model(q5, Status::Partial { received: 40 });
        assert_eq!(model.model.id, "nb-whisper-large-q5");
        assert_eq!(model.download, Download::Stopped { received: 40 });
        assert!(
            model.models[0].downloaded,
            "the model chosen before stays downloaded"
        );
        assert!(!model.models[1].downloaded);

        model.choose_model(whisper(), Status::Ready);
        assert_eq!(model.download, Download::Ready);
        assert!(!model.models[1].downloaded, "a stopped download is not one");
    }

    #[test]
    fn no_other_model_can_be_chosen_while_one_downloads() {
        let mut model = FirstRunModel::new(whisper(), Status::Missing);
        assert!(model.can_choose_model());
        model.download.start(model.model.size);
        assert!(!model.can_choose_model());
        model.download.stopping();
        assert!(!model.can_choose_model(), "until the download has stopped");
        model.download = Download::Stopped { received: 10 };
        assert!(model.can_choose_model());
    }

    #[test]
    fn ready_needs_the_checked_model_and_every_permission_the_platform_asks_for() {
        let mut model = FirstRunModel::new(whisper(), Status::Ready);
        model.platform = Platform::MacOs;
        let mut permissions = GRANTED;
        permissions.accessibility = Access::NotAsked;
        assert!(
            !model.ready(&permissions),
            "Accessibility is still missing on macOS"
        );
        assert!(model.ready(&GRANTED));

        model.platform = Platform::Linux;
        assert!(model.ready(&permissions), "Linux asks for no Accessibility");

        model.download = Download::Stopped { received: 10 };
        assert!(!model.ready(&GRANTED));
    }

    #[test]
    fn a_permission_turning_granted_is_told_apart_from_one_granted_all_along() {
        let missing = Permissions {
            microphone: Access::NotAsked,
            accessibility: Access::Denied,
        };
        assert!(!missing.newly_granted(&missing));
        assert!(!GRANTED.newly_granted(&GRANTED));
        assert!(GRANTED.newly_granted(&missing));
        let microphone = Permissions {
            microphone: Access::Granted,
            ..missing
        };
        assert!(microphone.newly_granted(&missing));
        assert!(GRANTED.newly_granted(&microphone), "then Accessibility");
        assert!(
            !missing.newly_granted(&GRANTED),
            "a permission taken away is no grant"
        );
        let refused = Permissions {
            microphone: Access::Denied,
            ..missing
        };
        assert!(!refused.newly_granted(&missing), "a refusal is no grant");
    }

    #[test]
    fn accessibility_counts_as_refused_once_the_window_has_asked() {
        assert_eq!(Permissions::accessibility(true, false), Access::Granted);
        assert_eq!(Permissions::accessibility(true, true), Access::Granted);
        assert_eq!(Permissions::accessibility(false, false), Access::NotAsked);
        assert_eq!(Permissions::accessibility(false, true), Access::Denied);
    }

    #[test]
    fn the_checks_are_asked_and_accessibility_only_on_macos() {
        let asked = Rc::new(Cell::new(0));
        let counting = asked.clone();
        let checks = PermissionChecks {
            microphone: Box::new(|| Access::Denied),
            accessibility: Box::new(move || {
                counting.set(counting.get() + 1);
                false
            }),
        };
        assert_eq!(
            checks.read(Platform::MacOs, true),
            Permissions {
                microphone: Access::Denied,
                accessibility: Access::Denied
            }
        );
        assert_eq!(asked.get(), 1);
        assert_eq!(
            checks.read(Platform::Windows, false).accessibility,
            Access::Granted
        );
        assert_eq!(asked.get(), 1, "Windows has no Accessibility to check");
    }
}
