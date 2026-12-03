//! Om: the version, a newer release and how to update to it or how far Skald has come updating itself, the
//! models and the engine with their licences and who made them, the source, «Se etter nye versjoner» with
//! «Oppdater Skald automatisk», and «Se etter ny versjon nå» with what came of it (docs/design.md, Settings).

use skald_core::config::Language;
use skald_models::{MODELS, ModelFile};

use crate::action::{Action, Change};
use crate::model::{CheckByHand, SettingsModel, Updating};

pub const SOURCE: &str = "https://github.com/icebit-no/skald";

pub fn licence(say: Language) -> &'static str {
    say.pick(
        "Fri programvare med åpen kildekode, under MIT-lisensen.",
        "Fri programvare med open kjeldekode, under MIT-lisensen.",
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AboutTab {
    /// «Versjon 0.1.0», the same in nynorsk.
    pub version: String,
    /// Under the version, while a newer release is known and the switch is on (D-98).
    pub new_version: Option<NewVersion>,
    /// «Se etter nye versjoner».
    pub check_for_new_versions: bool,
    /// «Oppdater Skald automatisk», shown only where Skald can replace itself (D-99).
    pub update_automatically: Option<bool>,
    /// «Se etter ny versjon nå» is greyed while GitHub has not answered it (D-105).
    pub asking: bool,
    /// Beside «Se etter ny versjon nå»: what came of it, until the window closes.
    pub answer: Option<String>,
    pub models: Vec<Credit>,
    pub engine: Vec<Credit>,
    /// Under «Motoren»: what the loaded model computes on, naming Metal or Vulkan, which Talemodell's badge
    /// leaves out; `None` before a model has loaded (D-91).
    pub compute: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credit {
    pub name: &'static str,
    /// SPDX identifier.
    pub licence: &'static str,
    pub credit: &'static str,
    pub link: &'static str,
    /// Where the model's file is downloaded from, when that is not the repository `link` names.
    pub file: Option<&'static str>,
}

/// What Om says of a release newer than this build (D-98).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewVersion {
    /// «Versjon 0.1.1 er ute. Oppdater med Homebrew:»
    pub line: String,
    pub update: Update,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Update {
    /// The command of the package manager that installed this Skald, in a box with «Kopier».
    Command(&'static str),
    /// The release's page on GitHub, where Skald cannot tell that a package manager installed it.
    Page(String),
    /// Nothing to do while Skald downloads the release.
    Wait,
    /// «Start på nytt», once the release is downloaded and staged.
    Restart,
}

/// The heading of the section that holds the switch.
pub fn new_versions_heading(say: Language) -> &'static str {
    say.pick("Nye versjoner", "Nye versjonar")
}

/// Under the heading, in the quiet colour of help: what the check sends, and to whom.
pub fn new_versions_help(say: Language) -> &'static str {
    say.pick(
        "Én gang om dagen spør Skald GitHub om det er kommet en ny versjon. GitHub ser spørsmålet og \
         IP-adressen din; ingenting annet sendes.",
        "Ein gong om dagen spør Skald GitHub om det har kome ein ny versjon. GitHub ser spørsmålet og \
         IP-adressa di; ingenting anna blir sendt.",
    )
}

pub fn check_label(say: Language) -> &'static str {
    say.pick("Se etter nye versjoner", "Sjå etter nye versjonar")
}

pub fn update_label(say: Language) -> &'static str {
    say.pick("Oppdater Skald automatisk", "Oppdater Skald automatisk")
}

/// Under «Oppdater Skald automatisk», in the quiet colour of help: what it downloads, from where, and when
/// the new version takes the old one's place.
pub fn update_help(say: Language) -> &'static str {
    say.pick(
        "Skald laster ned nye versjoner fra GitHub, sjekker signaturen og bytter til den nye når Skald \
         starter på nytt, avsluttes eller ikke er i bruk. Ingenting annet sendes.",
        "Skald lastar ned nye versjonar frå GitHub, sjekkar signaturen og byter til den nye når Skald \
         startar på nytt, blir avslutta eller ikkje er i bruk. Ingenting anna blir sendt.",
    )
}

/// The button that asks GitHub at once, with the switch on or off (D-105).
pub fn check_now_label(say: Language) -> &'static str {
    say.pick("Se etter ny versjon nå", "Sjå etter ny versjon no")
}

/// Beside the button, quietly: what came of the check asked for by hand.
pub fn check_answer(check: &CheckByHand, say: Language) -> String {
    match check {
        CheckByHand::Asking => say.pick("Spør GitHub …", "Spør GitHub …").to_owned(),
        CheckByHand::Newest => say
            .pick(
                "Du har den nyeste versjonen.",
                "Du har den nyaste versjonen.",
            )
            .to_owned(),
        CheckByHand::Newer(version) => say.pick(
            format!("Versjon {version} er ute."),
            format!("Versjon {version} er ute."),
        ),
        CheckByHand::NoAnswer => say
            .pick(
                "Fikk ikke svar fra GitHub. Prøv igjen senere.",
                "Fekk ikkje svar frå GitHub. Prøv igjen seinare.",
            )
            .to_owned(),
    }
}

/// Whether Om tells of a release it knows of: while the daily check is on, or when the user found it by
/// hand with the check off (D-105). The window turns the switch before the app forgets the release, so a
/// release the daily check found goes the moment the switch is turned off.
fn tells_of_release(model: &SettingsModel) -> bool {
    model.config.check_for_new_versions || model.release_by_hand
}

pub fn restart_label(say: Language) -> &'static str {
    say.pick("Start på nytt", "Start på nytt")
}

/// What a screen reader says for Om's tab while its gold dot marks a newer release.
pub fn marked_tab_label(say: Language) -> &'static str {
    say.pick("Om · ny versjon", "Om · ny versjon")
}

/// The label before [`Credit::file`].
pub fn file_label(say: Language) -> &'static str {
    say.pick("Filen:", "Fila:")
}

/// What runs the models, beside them in the app, in `say`. Silero VAD ships inside the app (docs/design.md,
/// First run); transcribe.cpp carries ggml.
fn engine(say: Language) -> Vec<Credit> {
    vec![
        Credit {
            name: "transcribe.cpp",
            licence: "MIT",
            credit: say.pick(
                "Kjører talemodellen på maskinen. Laget av handy-computer.",
                "Køyrer talemodellen på maskina. Laga av handy-computer.",
            ),
            link: "https://github.com/handy-computer/transcribe.cpp",
            file: None,
        },
        Credit {
            name: "ggml",
            licence: "MIT",
            credit: say.pick(
                "Regnebiblioteket under transcribe.cpp. Laget av Georgi Gerganov og ggml-prosjektet.",
                "Reknebiblioteket under transcribe.cpp. Laga av Georgi Gerganov og ggml-prosjektet.",
            ),
            link: "https://github.com/ggml-org/ggml",
            file: None,
        },
        Credit {
            name: "Silero VAD",
            licence: "MIT",
            credit: say.pick(
                "Finner talen i opptaket. Laget av Silero-teamet.",
                "Finn talen i opptaket. Laga av Silero-teamet.",
            ),
            link: "https://github.com/snakers4/silero-vad",
            file: None,
        },
    ]
}

impl AboutTab {
    /// In the interface's language (D-66).
    pub fn of(model: &SettingsModel) -> Self {
        let say = model.config.language;
        let checking = model.config.check_for_new_versions;
        let new_version = match &model.updating {
            Some(Updating::Ready(version)) => Some(NewVersion {
                line: say.pick(
                    format!("Versjon {version} er klar og installeres når Skald starter på nytt."),
                    format!("Versjon {version} er klar og blir installert når Skald startar på nytt."),
                ),
                update: Update::Restart,
            }),
            Some(Updating::Downloading(version)) if checking => Some(NewVersion {
                line: say.pick(
                    format!("Versjon {version} er ute og lastes ned …"),
                    format!("Versjon {version} er ute og blir lasta ned …"),
                ),
                update: Update::Wait,
            }),
            Some(Updating::Failed(version)) if checking => Some(NewVersion {
                line: say.pick(
                    format!("Versjon {version} kunne ikke installeres automatisk. Last ned fra GitHub:"),
                    format!("Versjon {version} kunne ikkje installerast automatisk. Last ned frå GitHub:"),
                ),
                update: Update::Page(skald_release::Release { version: version.clone() }.page()),
            }),
            _ => None,
        };
        let new_version = new_version.or_else(|| {
            model
                .new_release
                .as_ref()
                .filter(|_| tells_of_release(model))
                .map(|release| {
                    let version = &release.version;
                    match model.install.update() {
                        Some((manager, command)) => NewVersion {
                            line: say.pick(
                                format!("Versjon {version} er ute. Oppdater med {manager}:"),
                                format!("Versjon {version} er ute. Oppdater med {manager}:"),
                            ),
                            update: Update::Command(command),
                        },
                        None => NewVersion {
                            line: say.pick(
                                format!("Versjon {version} er ute. Last ned fra GitHub:"),
                                format!("Versjon {version} er ute. Last ned frå GitHub:"),
                            ),
                            update: Update::Page(release.page()),
                        },
                    }
                })
        });
        Self {
            version: format!("Versjon {}", model.version),
            new_version,
            check_for_new_versions: checking,
            update_automatically: model
                .updating
                .as_ref()
                .map(|_| model.config.update_automatically),
            asking: model.checked_by_hand == Some(CheckByHand::Asking),
            answer: model
                .checked_by_hand
                .as_ref()
                .map(|check| check_answer(check, say)),
            models: MODELS
                .iter()
                .map(|entry| Credit {
                    name: entry.name,
                    licence: entry.licence,
                    credit: say.pick(entry.credit, entry.credit_nynorsk),
                    link: entry.card,
                    file: entry
                        .file()
                        .map(ModelFile::home)
                        .filter(|home| *home != entry.card),
                })
                .collect(),
            engine: engine(say),
            compute: crate::speech_model::engine_line(model),
        }
    }

    /// The switch flipped.
    pub fn toggle_check(&self) -> Change {
        Change::CheckForNewVersions(!self.check_for_new_versions)
    }

    /// «Oppdater Skald automatisk» flipped; `None` where it is not shown.
    pub fn toggle_update(&self) -> Option<Change> {
        self.update_automatically
            .map(|on| Change::UpdateAutomatically(!on))
    }

    /// «Se etter ny versjon nå» clicked; `None` while it is greyed, waiting for GitHub's answer.
    pub fn check_now(&self) -> Option<Action> {
        (!self.asking).then_some(Action::CheckForNewVersion)
    }

    /// Whether the tab carries the gold dot: a newer release is known while the switch is on or since the
    /// user found it by hand, or one is downloaded and waits for a restart.
    pub fn is_marked(model: &SettingsModel) -> bool {
        (model.new_release.is_some() && tells_of_release(model))
            || matches!(model.updating, Some(Updating::Ready(_)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_release::{Install, Release};

    fn with_release(install: Install, say: Language) -> SettingsModel {
        let mut model = SettingsModel {
            version: "0.1.0".into(),
            new_release: Some(Release {
                version: "0.1.1".parse().unwrap(),
            }),
            install,
            ..SettingsModel::default()
        };
        model.config.language = say;
        model
    }

    #[test]
    fn a_newer_release_says_how_to_update_with_the_package_manager_that_installed_skald() {
        for (install, line, command) in [
            (
                Install::Homebrew,
                "Versjon 0.1.1 er ute. Oppdater med Homebrew:",
                "brew upgrade --cask skald",
            ),
            (
                Install::Scoop,
                "Versjon 0.1.1 er ute. Oppdater med Scoop:",
                "scoop update skald",
            ),
            (
                Install::Winget,
                "Versjon 0.1.1 er ute. Oppdater med winget:",
                "winget upgrade --id Icebit.Skald",
            ),
        ] {
            for say in [Language::Bokmal, Language::Nynorsk] {
                let model = with_release(install, say);
                assert_eq!(
                    AboutTab::of(&model).new_version,
                    Some(NewVersion {
                        line: line.to_owned(),
                        update: Update::Command(command),
                    })
                );
                assert!(AboutTab::is_marked(&model));
            }
        }
    }

    #[test]
    fn where_no_package_manager_can_be_told_om_links_the_releases_page() {
        let page = "https://github.com/icebit-no/skald/releases/tag/v0.1.1".to_owned();
        for (say, line) in [
            (
                Language::Bokmal,
                "Versjon 0.1.1 er ute. Last ned fra GitHub:",
            ),
            (
                Language::Nynorsk,
                "Versjon 0.1.1 er ute. Last ned frå GitHub:",
            ),
        ] {
            assert_eq!(
                AboutTab::of(&with_release(Install::Other, say)).new_version,
                Some(NewVersion {
                    line: line.to_owned(),
                    update: Update::Page(page.clone()),
                })
            );
        }
    }

    #[test]
    fn the_switch_turned_off_hides_the_notice_and_the_dot_and_flips_back_on() {
        let mut model = with_release(Install::Homebrew, Language::Bokmal);
        model.config.check_for_new_versions = false;
        let tab = AboutTab::of(&model);
        assert_eq!(tab.new_version, None);
        assert!(!AboutTab::is_marked(&model));
        assert_eq!(tab.toggle_check(), Change::CheckForNewVersions(true));

        let fresh = SettingsModel::default();
        assert!(AboutTab::of(&fresh).check_for_new_versions, "on by default");
        assert_eq!(
            AboutTab::of(&fresh).toggle_check(),
            Change::CheckForNewVersions(false)
        );
        assert_eq!(AboutTab::of(&fresh).new_version, None, "none known");
        assert!(!AboutTab::is_marked(&fresh));
    }

    #[test]
    fn the_switch_and_its_section_are_worded_in_both_standards() {
        assert_eq!(check_label(Language::Bokmal), "Se etter nye versjoner");
        assert_eq!(check_label(Language::Nynorsk), "Sjå etter nye versjonar");
        assert_eq!(new_versions_heading(Language::Nynorsk), "Nye versjonar");
        for say in [Language::Bokmal, Language::Nynorsk] {
            assert!(new_versions_help(say).contains("GitHub"));
            assert!(new_versions_help(say).contains("IP-adress"));
        }
    }

    fn updating(state: Updating, say: Language) -> SettingsModel {
        let mut model = with_release(Install::Other, say);
        model.updating = Some(state);
        model
    }

    fn v(text: &str) -> skald_release::Version {
        text.parse().unwrap()
    }

    #[test]
    fn where_skald_updates_itself_om_says_how_far_it_has_come() {
        let tab = AboutTab::of(&updating(
            Updating::Downloading(v("0.1.1")),
            Language::Bokmal,
        ));
        assert_eq!(
            tab.new_version,
            Some(NewVersion {
                line: "Versjon 0.1.1 er ute og lastes ned …".into(),
                update: Update::Wait,
            })
        );
        let tab = AboutTab::of(&updating(
            Updating::Downloading(v("0.1.1")),
            Language::Nynorsk,
        ));
        assert_eq!(
            tab.new_version.unwrap().line,
            "Versjon 0.1.1 er ute og blir lasta ned …"
        );

        let tab = AboutTab::of(&updating(Updating::Ready(v("0.1.1")), Language::Bokmal));
        assert_eq!(
            tab.new_version,
            Some(NewVersion {
                line: "Versjon 0.1.1 er klar og installeres når Skald starter på nytt.".into(),
                update: Update::Restart,
            })
        );
        let ready = updating(Updating::Ready(v("0.1.1")), Language::Nynorsk);
        assert_eq!(
            AboutTab::of(&ready).new_version.unwrap().line,
            "Versjon 0.1.1 er klar og blir installert når Skald startar på nytt."
        );
        assert!(AboutTab::is_marked(&ready));

        let tab = AboutTab::of(&updating(Updating::Failed(v("0.1.1")), Language::Nynorsk));
        assert_eq!(
            tab.new_version,
            Some(NewVersion {
                line: "Versjon 0.1.1 kunne ikkje installerast automatisk. Last ned frå GitHub:"
                    .into(),
                update: Update::Page(
                    "https://github.com/icebit-no/skald/releases/tag/v0.1.1".into()
                ),
            })
        );

        let tab = AboutTab::of(&updating(Updating::Idle, Language::Bokmal));
        assert_eq!(
            tab.new_version.unwrap().update,
            Update::Page("https://github.com/icebit-no/skald/releases/tag/v0.1.1".into()),
            "turned off, it is D-98's notice"
        );
    }

    #[test]
    fn the_update_switch_shows_only_where_skald_can_replace_itself() {
        let mut model = updating(Updating::Idle, Language::Bokmal);
        let tab = AboutTab::of(&model);
        assert_eq!(tab.update_automatically, Some(true), "on by default");
        assert_eq!(
            tab.toggle_update(),
            Some(Change::UpdateAutomatically(false))
        );
        model.config.update_automatically = false;
        assert_eq!(
            AboutTab::of(&model).toggle_update(),
            Some(Change::UpdateAutomatically(true))
        );
        let homebrew = with_release(Install::Homebrew, Language::Bokmal);
        assert_eq!(AboutTab::of(&homebrew).update_automatically, None);
        assert_eq!(AboutTab::of(&homebrew).toggle_update(), None);
    }

    #[test]
    fn a_downloaded_release_waits_for_its_restart_with_the_check_off() {
        let mut model = updating(Updating::Ready(v("0.1.1")), Language::Bokmal);
        model.config.check_for_new_versions = false;
        assert_eq!(
            AboutTab::of(&model).new_version.unwrap().update,
            Update::Restart
        );
        model.updating = Some(Updating::Downloading(v("0.1.1")));
        assert_eq!(AboutTab::of(&model).new_version, None);
    }

    #[test]
    fn the_update_switch_is_worded_in_both_standards() {
        assert_eq!(update_label(Language::Nynorsk), "Oppdater Skald automatisk");
        assert_eq!(restart_label(Language::Nynorsk), "Start på nytt");
        assert!(
            update_help(Language::Bokmal).starts_with("Skald laster ned nye versjoner fra GitHub")
        );
        assert!(
            update_help(Language::Nynorsk).starts_with("Skald lastar ned nye versjonar frå GitHub")
        );
        for say in [Language::Bokmal, Language::Nynorsk] {
            assert!(update_help(say).contains("signaturen"));
        }
    }

    #[test]
    fn the_check_by_hand_says_what_came_of_it_in_both_standards() {
        let answer = |check: CheckByHand, say: Language| {
            let mut model = SettingsModel::default();
            model.config.language = say;
            model.checked_by_hand = Some(check);
            AboutTab::of(&model).answer.unwrap()
        };
        for (check, bokmal, nynorsk) in [
            (CheckByHand::Asking, "Spør GitHub …", "Spør GitHub …"),
            (
                CheckByHand::Newest,
                "Du har den nyeste versjonen.",
                "Du har den nyaste versjonen.",
            ),
            (
                CheckByHand::Newer(v("0.1.3")),
                "Versjon 0.1.3 er ute.",
                "Versjon 0.1.3 er ute.",
            ),
            (
                CheckByHand::NoAnswer,
                "Fikk ikke svar fra GitHub. Prøv igjen senere.",
                "Fekk ikkje svar frå GitHub. Prøv igjen seinare.",
            ),
        ] {
            assert_eq!(answer(check.clone(), Language::Bokmal), bokmal);
            assert_eq!(answer(check.clone(), Language::Nynorsk), nynorsk);
            skald_core::nynorsk_check::assert_nynorsk(nynorsk);
        }
        assert_eq!(check_now_label(Language::Bokmal), "Se etter ny versjon nå");
        assert_eq!(
            check_now_label(Language::Nynorsk),
            "Sjå etter ny versjon no"
        );
        skald_core::nynorsk_check::assert_nynorsk(check_now_label(Language::Nynorsk));
        assert_eq!(
            AboutTab::of(&SettingsModel::default()).answer,
            None,
            "nothing beside the button before it is clicked"
        );
    }

    #[test]
    fn the_button_is_greyed_while_github_has_not_answered() {
        let mut model = SettingsModel::default();
        let tab = AboutTab::of(&model);
        assert!(!tab.asking);
        assert_eq!(tab.check_now(), Some(Action::CheckForNewVersion));
        model.checked_by_hand = Some(CheckByHand::Asking);
        let tab = AboutTab::of(&model);
        assert!(tab.asking);
        assert_eq!(tab.check_now(), None, "one question at a time");
        for answered in [
            CheckByHand::Newest,
            CheckByHand::Newer(v("0.1.3")),
            CheckByHand::NoAnswer,
        ] {
            model.checked_by_hand = Some(answered);
            assert_eq!(
                AboutTab::of(&model).check_now(),
                Some(Action::CheckForNewVersion),
                "asked again after an answer"
            );
        }
    }

    #[test]
    fn a_release_found_by_hand_with_the_switch_off_is_told_of_as_the_daily_checks_is() {
        let mut model = with_release(Install::Homebrew, Language::Bokmal);
        model.config.check_for_new_versions = false;
        model.release_by_hand = true;
        model.checked_by_hand = Some(CheckByHand::Newer(v("0.1.1")));
        let tab = AboutTab::of(&model);
        assert_eq!(
            tab.new_version,
            Some(NewVersion {
                line: "Versjon 0.1.1 er ute. Oppdater med Homebrew:".to_owned(),
                update: Update::Command("brew upgrade --cask skald"),
            })
        );
        assert!(AboutTab::is_marked(&model));
        assert!(!tab.check_for_new_versions, "the switch stays off");

        model.checked_by_hand = None;
        assert!(
            AboutTab::of(&model).new_version.is_some(),
            "still told of when the window opens anew, without the answer beside the button"
        );
        model.release_by_hand = false;
        assert_eq!(
            AboutTab::of(&model).new_version,
            None,
            "a release the daily check knew of goes with the switch"
        );
        assert!(!AboutTab::is_marked(&model));
    }

    #[test]
    fn in_nynorsk_om_credits_in_nynorsk() {
        let mut model = SettingsModel::default();
        model.config.language = Language::Nynorsk;
        let tab = AboutTab::of(&model);
        for credit in tab.models.iter().chain(&tab.engine) {
            assert!(credit.credit.starts_with("Laga av") || credit.credit.contains(". Laga av"));
        }
        assert!(
            tab.models
                .iter()
                .all(|credit| credit.credit.contains("Nasjonalbiblioteket"))
        );
        assert_eq!(
            licence(Language::Nynorsk),
            "Fri programvare med open kjeldekode, under MIT-lisensen."
        );
    }

    #[test]
    fn names_the_version_and_credits_the_national_library_for_its_models() {
        let tab = AboutTab::of(&SettingsModel {
            version: "0.1.0".into(),
            ..SettingsModel::default()
        });
        assert_eq!(tab.version, "Versjon 0.1.0");
        assert_eq!(tab.models.len(), MODELS.len());
        for credit in &tab.models {
            assert!(credit.credit.contains("Nasjonalbiblioteket"), "{credit:?}");
            assert_eq!(credit.licence, "Apache-2.0");
            assert!(credit.link.starts_with("https://huggingface.co/NbAiLab/"));
        }
        let files: Vec<(&str, Option<&str>)> = tab
            .models
            .iter()
            .map(|credit| (credit.name, credit.file))
            .collect();
        assert_eq!(
            files,
            [
                ("NB-Whisper Large", None),
                ("NB-Whisper Large Q5", None),
                (
                    "NB-ASR Bokfink",
                    Some("https://huggingface.co/icebit-app/nb-asr-bokfink02-gguf")
                ),
                (
                    "Nordlyd 1.7B",
                    Some("https://huggingface.co/icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf")
                ),
            ],
            "a file is named only where it is not in the model card's repository"
        );
        let engine: Vec<&str> = tab.engine.iter().map(|credit| credit.name).collect();
        assert_eq!(engine, ["transcribe.cpp", "ggml", "Silero VAD"]);
        assert!(tab.engine.iter().all(|credit| credit.licence == "MIT"));
    }
}
