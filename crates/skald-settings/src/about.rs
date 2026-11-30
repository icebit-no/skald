//! Om: the version, the models and the engine with their licences and who made them, and the source
//! (docs/design.md, Settings).

use skald_core::config::Language;
use skald_models::{MODELS, ModelFile};

use crate::model::{Compute, SettingsModel};

pub const SOURCE: &str = "https://github.com/icebit-no/skald";

pub fn licence(say: Language) -> &'static str {
    say.pick(
        "Fri programvare med åpen kildekode, under MIT-lisensen.",
        "Fri programvare med open kjeldekode, under MIT-lisensen.",
    )
}

/// What the loaded model computes on, as «Motoren» says it.
pub fn computes_on(compute: Compute, say: Language) -> &'static str {
    match compute {
        Compute::Metal => say.pick(
            "Talemodellen regner på skjermkortet med Metal.",
            "Talemodellen reknar på skjermkortet med Metal.",
        ),
        Compute::Vulkan => say.pick(
            "Talemodellen regner på skjermkortet med Vulkan.",
            "Talemodellen reknar på skjermkortet med Vulkan.",
        ),
        Compute::Cpu => say.pick(
            "Talemodellen regner på prosessoren.",
            "Talemodellen reknar på prosessoren.",
        ),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AboutTab {
    /// «Versjon 0.1.0», the same in nynorsk.
    pub version: String,
    pub models: Vec<Credit>,
    pub engine: Vec<Credit>,
    /// What the model computes on, once one has loaded.
    pub compute: Option<&'static str>,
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
        Self {
            version: format!("Versjon {}", model.version),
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
            compute: model.compute.map(|compute| computes_on(compute, say)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_the_model_computes_on_once_one_has_loaded() {
        let on = |compute| {
            AboutTab::of(&SettingsModel {
                compute,
                ..SettingsModel::default()
            })
            .compute
        };
        assert_eq!(on(None), None);
        assert_eq!(
            on(Some(Compute::Metal)),
            Some("Talemodellen regner på skjermkortet med Metal.")
        );
        assert_eq!(
            on(Some(Compute::Vulkan)),
            Some("Talemodellen regner på skjermkortet med Vulkan.")
        );
        assert_eq!(
            on(Some(Compute::Cpu)),
            Some("Talemodellen regner på prosessoren.")
        );
    }

    #[test]
    fn in_nynorsk_om_credits_and_computes_in_nynorsk() {
        let mut model = SettingsModel {
            compute: Some(Compute::Metal),
            ..SettingsModel::default()
        };
        model.config.language = Language::Nynorsk;
        let tab = AboutTab::of(&model);
        assert_eq!(
            tab.compute,
            Some("Talemodellen reknar på skjermkortet med Metal.")
        );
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
                (
                    "NB-ASR Bokfink",
                    Some("https://huggingface.co/icebit-app/nb-asr-bokfink02-gguf")
                ),
                ("Nordlyd", None),
            ],
            "a file is named only where it is not in the model card's repository"
        );
        let engine: Vec<&str> = tab.engine.iter().map(|credit| credit.name).collect();
        assert_eq!(engine, ["transcribe.cpp", "ggml", "Silero VAD"]);
        assert!(tab.engine.iter().all(|credit| credit.licence == "MIT"));
    }
}
