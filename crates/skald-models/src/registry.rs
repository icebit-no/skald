//! The models Skald offers, each with its licence and who made it.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use crate::download::Error;
use crate::status::{self, Status};

/// A speech model in the talemodell choice (docs/design.md, Settings).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    /// What the configuration names the model by, and the name of its folder in the models folder.
    pub id: &'static str,
    pub name: &'static str,
    /// Shown as «beta» next to its name.
    pub beta: bool,
    pub availability: Availability,
    /// SPDX identifier.
    pub licence: &'static str,
    /// Who made the model, in bokmål, for the Om tab and the first-run window.
    pub credit: &'static str,
    /// The same in nynorsk, for an interface in nynorsk (D-66).
    pub credit_nynorsk: &'static str,
    /// How it did in Skald's own measurement, in one or two sentences under its name in Settings (D-116).
    /// [`MEASUREMENT`] says once where the numbers come from.
    pub description: &'static str,
    /// The same in nynorsk.
    pub description_nynorsk: &'static str,
    /// The model card, shown as a link; Skald never fetches it.
    pub card: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Availability {
    Download(ModelFile),
    /// Greyed, and offered once its maker opens it to everyone.
    NotOpen,
}

/// Where the numbers in the descriptions come from, said once under the list: one run of the five models on
/// the nynorsk set on 2026-12-15 (docs/research/pianissimo.md). Word errors are rounded to whole words per
/// hundred, the time is for ten seconds of speech, and the memory is the GPU's while the model transcribes.
pub const MEASUREMENT: &str = "Tallene er fra Skalds egen test: 180 opptak på nynorsk, én stemme og tre \
                               mikrofoner, på en Mac med M4 Pro. På andre maskiner går det raskere eller \
                               saktere.";
/// The same in nynorsk.
pub const MEASUREMENT_NYNORSK: &str = "Tala er frå Skald sin eigen test: 180 opptak på nynorsk, éi stemme og \
                                       tre mikrofonar, på ein Mac med M4 Pro. På andre maskinar går det \
                                       raskare eller seinare.";

/// One file to download, pinned: a URL at a fixed revision, its size and its SHA-256.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFile {
    /// The file's name in its model's folder.
    pub name: Cow<'static, str>,
    /// Where it is fetched from, at a pinned revision. Nothing else is contacted but where this redirects
    /// to over HTTPS.
    pub url: Cow<'static, str>,
    /// Lowercase hex.
    pub sha256: Cow<'static, str>,
    /// In bytes.
    pub size: u64,
}

impl ModelFile {
    /// The page of the repository the file is fetched from, which the interface names as where the file
    /// comes from: the URL up to its pinned revision.
    pub fn home(&self) -> &str {
        self.url
            .split_once("/resolve/")
            .map_or(&*self.url, |(home, _)| home)
    }
}

impl Model {
    /// The model's folder in the models folder, named by its id.
    pub fn dir(&self, models_dir: &Path) -> PathBuf {
        models_dir.join(self.id)
    }

    /// The file the engine loads, or `None` for a model this Skald cannot download.
    pub fn path(&self, models_dir: &Path) -> Option<PathBuf> {
        let file = self.file()?;
        Some(self.dir(models_dir).join(&*file.name))
    }

    pub fn file(&self) -> Option<&ModelFile> {
        match &self.availability {
            Availability::Download(file) => Some(file),
            Availability::NotOpen => None,
        }
    }

    /// How much of the model is on this machine, or `None` for a model this Skald cannot download.
    pub fn status(&self, models_dir: &Path) -> Option<Status> {
        Some(status::status(self.file()?, &self.dir(models_dir)))
    }

    /// Deletes what Skald downloaded of the model, finished or not, and its folder (see [`crate::remove`]).
    pub fn remove(&self, models_dir: &Path) -> Result<(), Error> {
        match self.file() {
            Some(file) => status::remove(file, &self.dir(models_dir)),
            None => Ok(()),
        }
    }
}

pub static MODELS: &[Model] = &[
    Model {
        id: "nb-whisper-large",
        name: "NB-Whisper Large",
        beta: false,
        // NbAiLab's own file (D-22). The revision and SHA-256 are the ones docs/research/engine-check.md
        // tested; the size is the repository's LFS record for that file.
        availability: Availability::Download(ModelFile {
            name: Cow::Borrowed("ggml-model.bin"),
            url: Cow::Borrowed(
                "https://huggingface.co/NbAiLab/nb-whisper-large/resolve/8c6249fdeeb4dcd05e5735a4c39640607eb6e4ac/ggml-model.bin",
            ),
            sha256: Cow::Borrowed(
                "0f2f66f22e11a7c7da3c582d8e5c89cb2c0011753ba9c7c9731e320a4ba33e76",
            ),
            size: 3_095_033_483,
        }),
        licence: "Apache-2.0",
        credit: "Laget av Nasjonalbiblioteket, videretrent fra Whisper large-v3 fra OpenAI.",
        credit_nynorsk: "Laga av Nasjonalbiblioteket, trena vidare frå Whisper large-v3 frå OpenAI.",
        card: "https://huggingface.co/NbAiLab/nb-whisper-large",
        description: "Best på engelske lånord som «pushet» og «merget». 13 av 100 ord ble skrevet feil, og den bruker 1,5 sekunder på 10 sekunder tale og 3,7 GB minne.",
        description_nynorsk: "Best på engelske lånord som «pusha» og «merga». 13 av 100 ord blei skrivne feil, og han brukar 1,5 sekund på 10 sekund tale og 3,7 GB minne.",
    },
    Model {
        id: "nb-whisper-large-q5",
        name: "NB-Whisper Large Q5",
        beta: false,
        // NbAiLab's own Q5_0 file of the same model, in the same repository at the same revision
        // (docs/research/nb-whisper-quant.md, D-97). The size and SHA-256 are the repository's LFS record for
        // the file, and match the file nb-whisper-quant.md measured.
        availability: Availability::Download(ModelFile {
            name: Cow::Borrowed("ggml-model-q5_0.bin"),
            url: Cow::Borrowed(
                "https://huggingface.co/NbAiLab/nb-whisper-large/resolve/8c6249fdeeb4dcd05e5735a4c39640607eb6e4ac/ggml-model-q5_0.bin",
            ),
            sha256: Cow::Borrowed(
                "feb5951ae694a62cfeb81fb501f6cfa8cc50d96bcddb1e4e8215f7006bac23a2",
            ),
            size: 1_081_140_203,
        }),
        licence: "Apache-2.0",
        credit: "Laget av Nasjonalbiblioteket, videretrent fra Whisper large-v3 fra OpenAI.",
        credit_nynorsk: "Laga av Nasjonalbiblioteket, trena vidare frå Whisper large-v3 frå OpenAI.",
        card: "https://huggingface.co/NbAiLab/nb-whisper-large",
        description: "Samme modell som NB-Whisper Large i en mindre fil, og like god: 13 av 100 ord ble skrevet feil. Bruker 1,4 sekunder på 10 sekunder tale og 1,6 GB minne.",
        description_nynorsk: "Same modell som NB-Whisper Large i ei mindre fil, og like god: 13 av 100 ord blei skrivne feil. Brukar 1,4 sekund på 10 sekund tale og 1,6 GB minne.",
    },
    Model {
        id: "nb-asr-bokfink",
        name: "NB-ASR Bokfink",
        beta: true,
        // NbAiLab publishes no GGUF, so the file is a conversion of its weights at revision
        // 71292119b4505ab54c8a48a0ffcd2784b25f1c71, quantized to Q8_0 (docs/research/bokfink-gguf.md, D-73),
        // in a repository of its own; the card stays NbAiLab's. The size and SHA-256 are the repository's
        // LFS record for the file, and match the file docs/research/bokfink-bench.md measured.
        availability: Availability::Download(ModelFile {
            name: Cow::Borrowed("nb-asr-bokfink02-Q8_0.gguf"),
            url: Cow::Borrowed(
                "https://huggingface.co/icebit-app/nb-asr-bokfink02-gguf/resolve/4fa57900dfb7cfd5139a7241ec990fcb89d569fa/nb-asr-bokfink02-Q8_0.gguf",
            ),
            sha256: Cow::Borrowed(
                "b074bc30068368f6aece078d75c01efc306fbc4a6702bfc2762e4d98694e907e",
            ),
            size: 850_423_648,
        }),
        licence: "Apache-2.0",
        credit: "Laget av NB-ASR-prosjektet ved Nasjonalbiblioteket, bygd på Qwen3-ASR fra Alibabas Qwen-team.",
        credit_nynorsk: "Laga av NB-ASR-prosjektet ved Nasjonalbiblioteket, bygd på Qwen3-ASR frå Qwen-teamet til Alibaba.",
        card: "https://huggingface.co/NbAiLab/nb-asr-qwen06b-bokfink02-beta",
        description: "Rask og liten, men svak på engelske lånord. 11 av 100 ord ble skrevet feil, og den bruker 0,3 sekunder på 10 sekunder tale og 1,0 GB minne.",
        description_nynorsk: "Rask og liten, men svak på engelske lånord. 11 av 100 ord blei skrivne feil, og han brukar 0,3 sekund på 10 sekund tale og 1,0 GB minne.",
    },
    Model {
        id: "nordlyd",
        name: "Nordlyd 1.7B",
        beta: true,
        // NbAiLab's repository is gated, so the file is a conversion of its weights at revision
        // 14bf91870be4e6439c727a57246f351ee313d1e9, quantized to Q8_0 (docs/research/nordlyd.md, D-95), in a
        // repository of its own, as Bokfink's is; the card stays NbAiLab's. The size and SHA-256 are the
        // repository's LFS record for the file, and match the file docs/research/nordlyd.md measured.
        availability: Availability::Download(ModelFile {
            name: Cow::Borrowed("nordlyd-asr-qwen17b-dec26preview-Q8_0.gguf"),
            url: Cow::Borrowed(
                "https://huggingface.co/icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf/resolve/b8f155b7722c212677903207dfa5d0f035a7f769/nordlyd-asr-qwen17b-dec26preview-Q8_0.gguf",
            ),
            sha256: Cow::Borrowed(
                "0df54b4b0b27108316e71a55c28b5f594997dbccfb72698e5d8d5228ffffcdb4",
            ),
            size: 2_185_030_880,
        }),
        licence: "Apache-2.0",
        credit: "Laget av Nasjonalbiblioteket, bygd på Qwen3-ASR fra Alibabas Qwen-team. Forhåndsversjon fra desember 2026.",
        credit_nynorsk: "Laga av Nasjonalbiblioteket, bygd på Qwen3-ASR frå Qwen-teamet til Alibaba. Førehandsversjon frå desember 2026.",
        card: "https://huggingface.co/NbAiLab/nordlyd-asr-qwen17B-dec26preview",
        description: "Best når du snakker langt fra mikrofonen. 9 av 100 ord ble skrevet feil, og den bruker 0,6 sekunder på 10 sekunder tale og 2,4 GB minne.",
        description_nynorsk: "Best når du snakkar langt frå mikrofonen. 9 av 100 ord blei skrivne feil, og han brukar 0,6 sekund på 10 sekund tale og 2,4 GB minne.",
    },
    Model {
        id: "pianissimo",
        name: "Pianissimo",
        beta: true,
        // Klang publishes its own GGUF files for transcribe.cpp, so the file comes unchanged from Klang's
        // repository, the Q8_0 its card recommends (docs/research/pianissimo.md, D-115). The size and SHA-256
        // are the repository's LFS record for the file, and match the file the measurements ran.
        availability: Availability::Download(ModelFile {
            name: Cow::Borrowed("pianissimo-no-Q8_0.gguf"),
            url: Cow::Borrowed(
                "https://huggingface.co/KlangAI/pianissimo-no-gguf/resolve/5ed9d63ae367a4e9d8e0136452d63882c1bbecf8/pianissimo-no-Q8_0.gguf",
            ),
            sha256: Cow::Borrowed(
                "e33a1bf0a7d833e8abb83e734437962f9e8799785f1d4f7af8dc1bd86cb12f66",
            ),
            size: 744_256_224,
        }),
        licence: "CC-BY-4.0",
        credit: "Laget av Klang, videretrent fra Parakeet TDT 0.6B v3 fra NVIDIA.",
        credit_nynorsk: "Laga av Klang, trena vidare frå Parakeet TDT 0.6B v3 frå NVIDIA.",
        card: "https://huggingface.co/KlangAI/pianissimo-no",
        description: "Raskest og minst, og like få feil som Nordlyd: 9 av 100 ord. Bruker 0,1 sekunder på 10 sekunder tale og 0,7 GB minne.",
        description_nynorsk: "Raskast og minst, og like få feil som Nordlyd: 9 av 100 ord. Brukar 0,1 sekund på 10 sekund tale og 0,7 GB minne.",
    },
];

pub fn find(id: &str) -> Option<&'static Model> {
    MODELS.iter().find(|model| model.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_folder_names() {
        for (i, model) in MODELS.iter().enumerate() {
            assert!(
                model
                    .id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{}",
                model.id
            );
            assert!(MODELS[i + 1..].iter().all(|other| other.id != model.id));
        }
    }

    #[test]
    fn the_default_model_can_be_downloaded() {
        let model = find(skald_core::config::DEFAULT_MODEL).expect("in the registry");
        assert!(model.file().is_some());
        assert!(!model.beta);
    }

    /// A model listed before its maker opens it to everyone: none is, today. It borrows Nordlyd's card, so
    /// scripts/notices/notices.py, which reads every card written in this file, finds no model to credit.
    fn not_open() -> Model {
        Model {
            availability: Availability::NotOpen,
            ..find("nordlyd").unwrap().clone()
        }
    }

    #[test]
    fn bokfink_is_a_beta_downloaded_from_its_own_repository() {
        let bokfink = find("nb-asr-bokfink").unwrap();
        assert!(bokfink.beta);
        let file = bokfink.file().expect("Bokfink can be downloaded");
        assert_eq!(file.name, "nb-asr-bokfink02-Q8_0.gguf");
        assert_eq!(file.size, 850_423_648);
        assert_eq!(
            file.home(),
            "https://huggingface.co/icebit-app/nb-asr-bokfink02-gguf"
        );
        assert_eq!(
            bokfink.card, "https://huggingface.co/NbAiLab/nb-asr-qwen06b-bokfink02-beta",
            "the card stays the National Library's"
        );
    }

    #[test]
    fn nordlyd_is_a_beta_downloaded_from_its_own_repository() {
        let nordlyd = find("nordlyd").unwrap();
        assert_eq!(nordlyd.name, "Nordlyd 1.7B");
        assert!(nordlyd.beta);
        let file = nordlyd.file().expect("Nordlyd can be downloaded");
        assert_eq!(file.name, "nordlyd-asr-qwen17b-dec26preview-Q8_0.gguf");
        assert_eq!(file.size, 2_185_030_880);
        assert_eq!(
            file.sha256, "0df54b4b0b27108316e71a55c28b5f594997dbccfb72698e5d8d5228ffffcdb4",
            "the file docs/research/nordlyd.md measured"
        );
        assert_eq!(
            file.home(),
            "https://huggingface.co/icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf"
        );
        assert_eq!(
            nordlyd.card, "https://huggingface.co/NbAiLab/nordlyd-asr-qwen17B-dec26preview",
            "the card stays the National Library's"
        );
    }

    #[test]
    fn pianissimo_is_a_beta_downloaded_unchanged_from_klang() {
        let pianissimo = find("pianissimo").unwrap();
        assert!(pianissimo.beta);
        assert_eq!(pianissimo.licence, "CC-BY-4.0");
        let file = pianissimo.file().expect("Pianissimo can be downloaded");
        assert_eq!(file.name, "pianissimo-no-Q8_0.gguf");
        assert_eq!(file.size, 744_256_224);
        assert_eq!(
            file.sha256, "e33a1bf0a7d833e8abb83e734437962f9e8799785f1d4f7af8dc1bd86cb12f66",
            "the file docs/research/pianissimo.md measured"
        );
        assert_eq!(
            file.home(),
            "https://huggingface.co/KlangAI/pianissimo-no-gguf"
        );
        assert_eq!(
            pianissimo.card,
            "https://huggingface.co/KlangAI/pianissimo-no"
        );
    }

    #[test]
    fn only_nb_whisper_large_s_two_files_are_not_betas() {
        let offered: Vec<&str> = MODELS
            .iter()
            .filter(|model| !model.beta)
            .map(|model| model.id)
            .collect();
        assert_eq!(
            offered,
            [skald_core::config::DEFAULT_MODEL, "nb-whisper-large-q5"]
        );
    }

    #[test]
    fn nb_whisper_comes_from_the_repository_of_its_card() {
        for id in ["nb-whisper-large", "nb-whisper-large-q5"] {
            let whisper = find(id).unwrap();
            assert_eq!(whisper.file().unwrap().home(), whisper.card, "{id}");
        }
    }

    #[test]
    fn nb_whisper_q5_is_nbailab_s_own_file_beside_the_default() {
        let (whisper, q5) = (
            find("nb-whisper-large").unwrap(),
            find("nb-whisper-large-q5").unwrap(),
        );
        let file = q5.file().unwrap();
        assert_eq!(file.name, "ggml-model-q5_0.bin");
        assert_eq!(file.size, 1_081_140_203);
        assert_eq!(
            file.sha256, "feb5951ae694a62cfeb81fb501f6cfa8cc50d96bcddb1e4e8215f7006bac23a2",
            "the file docs/research/nb-whisper-quant.md measured"
        );
        assert_eq!(
            file.url.rsplit_once('/').unwrap().0,
            whisper.file().unwrap().url.rsplit_once('/').unwrap().0,
            "the same repository at the same revision"
        );
        assert_eq!(
            (q5.card, q5.credit, q5.credit_nynorsk),
            (whisper.card, whisper.credit, whisper.credit_nynorsk)
        );
    }

    #[test]
    fn every_file_is_pinned_and_hashed() {
        for file in MODELS.iter().filter_map(Model::file) {
            assert!(
                file.url.starts_with("https://huggingface.co/"),
                "{}",
                file.url
            );
            let revision = file
                .url
                .split("/resolve/")
                .nth(1)
                .and_then(|rest| rest.split('/').next())
                .unwrap();
            assert!(is_lower_hex(revision, 40), "not a commit: {revision}");
            assert!(file.url.ends_with(&format!("/{}", file.name)));
            assert!(is_lower_hex(&file.sha256, 64), "{}", file.sha256);
            assert!(file.size > 0);
        }
    }

    /// One or two sentences each, in both standards, with the word errors, the time and the memory the
    /// measurement found.
    #[test]
    fn every_model_says_how_it_did_in_both_standards() {
        for model in MODELS {
            for text in [model.description, model.description_nynorsk] {
                let sentences = text.matches(". ").count() + 1;
                assert!(
                    (1..=2).contains(&sentences) && text.ends_with('.'),
                    "{text}"
                );
                assert!(text.contains(" av 100 ord"), "{text}");
                assert!(text.contains("på 10 sekund"), "{text}");
                assert!(text.contains(" GB minne"), "{text}");
            }
            skald_core::nynorsk_check::assert_nynorsk(model.description_nynorsk);
            assert_ne!(model.description, model.description_nynorsk, "{}", model.id);
        }
        skald_core::nynorsk_check::assert_nynorsk(MEASUREMENT_NYNORSK);
    }

    /// The National Library's models under Apache 2.0, and Klang's under CC BY 4.0, each credited to its maker
    /// in both standards.
    #[test]
    fn every_model_credits_its_maker() {
        for model in MODELS {
            let (maker, licence) = if model.card.starts_with("https://huggingface.co/NbAiLab/") {
                ("Nasjonalbiblioteket", "Apache-2.0")
            } else {
                ("Klang", "CC-BY-4.0")
            };
            assert!(model.credit.contains(maker), "{}", model.id);
            assert!(model.credit_nynorsk.contains(maker), "{}", model.id);
            assert_eq!(model.licence, licence, "{}", model.id);
        }
    }

    #[test]
    fn models_live_in_a_folder_named_by_id() {
        let models = Path::new("/models");
        let whisper = find("nb-whisper-large").unwrap();
        assert_eq!(
            whisper.path(models).unwrap(),
            Path::new("/models/nb-whisper-large/ggml-model.bin")
        );
        assert_eq!(
            find("nb-whisper-large-q5").unwrap().path(models).unwrap(),
            Path::new("/models/nb-whisper-large-q5/ggml-model-q5_0.bin")
        );
        assert_eq!(
            find("nordlyd").unwrap().path(models).unwrap(),
            Path::new("/models/nordlyd/nordlyd-asr-qwen17b-dec26preview-Q8_0.gguf")
        );
        assert_eq!(not_open().path(models), None);
        assert_eq!(not_open().status(models), None);
    }

    #[test]
    fn removes_a_model_by_its_folder() {
        let models =
            std::env::temp_dir().join(format!("skald-models-registry-{}", std::process::id()));
        let whisper = find("nb-whisper-large").unwrap();
        let path = whisper.path(&models).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"not the whole file").unwrap();

        whisper.remove(&models).unwrap();
        assert!(!whisper.dir(&models).exists());
        assert!(models.exists(), "the models folder itself stays");
        not_open().remove(&models).unwrap();
        std::fs::remove_dir_all(&models).unwrap();
    }

    fn is_lower_hex(text: &str, len: usize) -> bool {
        text.len() == len && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    }
}
