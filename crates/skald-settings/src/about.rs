//! Om: the version, a newer release and how to update to it, the models and the engine with their licences
//! and who made them, the source, and «Se etter nye versjoner» (docs/design.md, Settings).

use skald_core::config::Language;
use skald_models::{MODELS, ModelFile};

use crate::action::Change;
use crate::model::SettingsModel;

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
        let new_version = model
            .new_release
            .as_ref()
            .filter(|_| model.config.check_for_new_versions)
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
            });
        Self {
            version: format!("Versjon {}", model.version),
            new_version,
            check_for_new_versions: model.config.check_for_new_versions,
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

    /// Whether the tab carries the gold dot: a newer release is known and the switch is on.
    pub fn is_marked(model: &SettingsModel) -> bool {
        model.new_release.is_some() && model.config.check_for_new_versions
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
