//! What a take goes through in one configuration: the model, the engine that runs it, how it decodes,
//! whether the silence around the speech is cut, and the filters before the model.
//!
//! A configuration is written as words separated by commas, each setting one thing; what is not named
//! keeps what Skald does today, NB-Whisper Large in transcribe.cpp decoded greedily with the silence cut
//! and no filter (`nb-whisper-large,greedy,trim`):
//!
//! | Setting | Words |
//! |---|---|
//! | Model | `nb-whisper-large`, `bokfink-bf16`, `bokfink-q8_0`, `nordlyd-0.6b-bf16`, `nordlyd-0.6b-q8_0`, `nordlyd-1.7b-bf16`, `nordlyd-1.7b-q8_0` |
//! | Engine | `transcribe-cpp` (Skald's), `whisper-cpp` (whisper.cpp's `whisper-cli`, for measuring) |
//! | Decoding | `greedy`, `beam5` |
//! | Silence before and after the speech | `trim` (cut), `no-trim` (kept) |
//! | 80 Hz high-pass | `highpass`, `no-highpass` |
//! | RNNoise | `rnnoise`, `no-rnnoise` |
//! | Level normalisation | `normalise`, `no-normalise` |
//!
//! The filters run in that order: the high-pass takes the rumble away before RNNoise judges what is noise,
//! and normalisation sets the level of what is left.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Model {
    NbWhisperLarge,
    BokfinkBf16,
    BokfinkQ8,
    /// NbAiLab's Nordlyd Qwen 0.6B, December 2026 preview, converted to GGUF for measuring only
    /// (docs/research/nordlyd.md).
    Nordlyd06Bf16,
    Nordlyd06Q8,
    /// Nordlyd Qwen 1.7B, December 2026 preview, the same way.
    Nordlyd17Bf16,
    Nordlyd17Q8,
}

impl Model {
    pub const ALL: [Model; 7] = [
        Model::NbWhisperLarge,
        Model::BokfinkBf16,
        Model::BokfinkQ8,
        Model::Nordlyd06Bf16,
        Model::Nordlyd06Q8,
        Model::Nordlyd17Bf16,
        Model::Nordlyd17Q8,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::NbWhisperLarge => "nb-whisper-large",
            Self::BokfinkBf16 => "bokfink-bf16",
            Self::BokfinkQ8 => "bokfink-q8_0",
            Self::Nordlyd06Bf16 => "nordlyd-0.6b-bf16",
            Self::Nordlyd06Q8 => "nordlyd-0.6b-q8_0",
            Self::Nordlyd17Bf16 => "nordlyd-1.7b-bf16",
            Self::Nordlyd17Q8 => "nordlyd-1.7b-q8_0",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|model| model.id() == id)
    }
}

/// What runs the model. Skald runs transcribe.cpp; whisper.cpp writes the same text when both decode
/// greedily, so it gives M3 the beam search transcribe.cpp does not have (D-71).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Engine {
    TranscribeCpp,
    WhisperCpp,
}

impl Engine {
    pub fn id(self) -> &'static str {
        match self {
            Self::TranscribeCpp => "transcribe-cpp",
            Self::WhisperCpp => "whisper-cpp",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Decoding {
    Greedy,
    /// Beam search with five beams (D-16).
    Beam5,
}

impl Decoding {
    pub fn id(self) -> &'static str {
        match self {
            Self::Greedy => "greedy",
            Self::Beam5 => "beam5",
        }
    }

    /// Why transcribe.cpp cannot decode this way, if it cannot, in bokmål.
    pub fn unavailable(self) -> Option<&'static str> {
        match self {
            Self::Greedy => None,
            Self::Beam5 => Some("motoren dekoder bare grådig"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Configuration {
    pub model: Model,
    pub engine: Engine,
    pub decoding: Decoding,
    /// The silence before and after the speech cut away, with the engine's margin kept, as Skald does.
    pub trim_silence: bool,
    pub high_pass: bool,
    pub rnnoise: bool,
    pub normalise_level: bool,
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            model: Model::NbWhisperLarge,
            engine: Engine::TranscribeCpp,
            decoding: Decoding::Greedy,
            trim_silence: true,
            high_pass: false,
            rnnoise: false,
            normalise_level: false,
        }
    }
}

impl Configuration {
    /// Reads a configuration from its words (see the module's table).
    pub fn parse(spec: &str) -> Result<Self, String> {
        let mut configuration = Self::default();
        let mut set = Vec::new();
        for word in spec.split(',').map(str::trim).filter(|w| !w.is_empty()) {
            let c = &mut configuration;
            let setting = match word {
                "transcribe-cpp" | "whisper-cpp" => {
                    c.engine = if word == "transcribe-cpp" {
                        Engine::TranscribeCpp
                    } else {
                        Engine::WhisperCpp
                    };
                    "motoren"
                }
                "greedy" | "beam5" => {
                    c.decoding = if word == "greedy" {
                        Decoding::Greedy
                    } else {
                        Decoding::Beam5
                    };
                    "dekodingen"
                }
                "trim" | "no-trim" => {
                    c.trim_silence = word == "trim";
                    "stillheten rundt talen"
                }
                "highpass" | "no-highpass" => {
                    c.high_pass = word == "highpass";
                    "høypassfilteret"
                }
                "rnnoise" | "no-rnnoise" => {
                    c.rnnoise = word == "rnnoise";
                    "RNNoise"
                }
                "normalise" | "no-normalise" => {
                    c.normalise_level = word == "normalise";
                    "nivånormaliseringen"
                }
                _ => match Model::from_id(word) {
                    Some(model) => {
                        c.model = model;
                        "modellen"
                    }
                    None => return Err(format!("«{word}» i «{spec}» er ingen innstilling.")),
                },
            };
            if set.contains(&setting) {
                return Err(format!("«{spec}» setter {setting} to ganger."));
            }
            set.push(setting);
        }
        Ok(configuration)
    }

    /// The configurations compared when none is named: what Skald does today, then each setting changed
    /// on its own.
    pub fn comparison() -> Vec<Self> {
        let today = Self::default();
        vec![
            today,
            Self {
                trim_silence: false,
                ..today
            },
            Self {
                high_pass: true,
                ..today
            },
            Self {
                rnnoise: true,
                ..today
            },
            Self {
                normalise_level: true,
                ..today
            },
            Self {
                decoding: Decoding::Beam5,
                ..today
            },
            Self {
                model: Model::BokfinkBf16,
                ..today
            },
            Self {
                model: Model::BokfinkQ8,
                ..today
            },
        ]
    }

    /// whisper.cpp's greedy decoding and its beam search, on Skald's model with nothing else changed: the
    /// greedy one shows how closely whisper.cpp writes what transcribe.cpp writes, the beam search what
    /// five beams change.
    pub fn whisper_cpp() -> Vec<Self> {
        let whisper_cpp = Self {
            engine: Engine::WhisperCpp,
            ..Self::default()
        };
        vec![
            whisper_cpp,
            Self {
                decoding: Decoding::Beam5,
                ..whisper_cpp
            },
        ]
    }

    /// Why the bench cannot run this configuration, if it cannot, in bokmål.
    pub fn unavailable(&self) -> Option<&'static str> {
        match self.engine {
            Engine::TranscribeCpp => self.decoding.unavailable(),
            Engine::WhisperCpp => match self.model {
                Model::NbWhisperLarge => None,
                Model::BokfinkBf16
                | Model::BokfinkQ8
                | Model::Nordlyd06Bf16
                | Model::Nordlyd06Q8
                | Model::Nordlyd17Bf16
                | Model::Nordlyd17Q8 => Some("whisper.cpp laster bare Whisper-modeller"),
            },
        }
    }
}

/// The configuration's words: model, decoding and trim always, the engine when it is not Skald's, then the
/// filters that are on, in the order they run. [`Configuration::parse`] reads it back.
impl fmt::Display for Configuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.model.id())?;
        if self.engine != Engine::TranscribeCpp {
            write!(f, ",{}", self.engine.id())?;
        }
        write!(f, ",{}", self.decoding.id())?;
        f.write_str(if self.trim_silence {
            ",trim"
        } else {
            ",no-trim"
        })?;
        for (on, word) in [
            (self.high_pass, ",highpass"),
            (self.rnnoise, ",rnnoise"),
            (self.normalise_level, ",normalise"),
        ] {
            if on {
                f.write_str(word)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_named_is_what_skald_does_today() {
        let today = Configuration::parse("").unwrap();
        assert_eq!(today, Configuration::default());
        assert_eq!(today.to_string(), "nb-whisper-large,greedy,trim");
        assert_eq!(today.unavailable(), None);
    }

    #[test]
    fn words_change_one_setting_each() {
        let configuration = Configuration::parse("no-trim, highpass,rnnoise,normalise").unwrap();
        assert_eq!(
            configuration,
            Configuration {
                trim_silence: false,
                high_pass: true,
                rnnoise: true,
                normalise_level: true,
                ..Configuration::default()
            }
        );
        assert_eq!(
            configuration.to_string(),
            "nb-whisper-large,greedy,no-trim,highpass,rnnoise,normalise"
        );
    }

    #[test]
    fn the_name_reads_back_as_the_same_configuration() {
        for configuration in Configuration::comparison() {
            let name = configuration.to_string();
            assert_eq!(
                Configuration::parse(&name).unwrap(),
                configuration,
                "{name}"
            );
        }
    }

    #[test]
    fn unknown_and_repeated_words_are_errors() {
        assert!(
            Configuration::parse("highpas")
                .unwrap_err()
                .contains("«highpas» i «highpas» er ingen innstilling.")
        );
        assert!(
            Configuration::parse("bokfink-bf16,nb-whisper-large")
                .unwrap_err()
                .contains("setter modellen to ganger.")
        );
        assert!(Configuration::parse("trim,no-trim").is_err());
    }

    #[test]
    fn whisper_cpp_is_named_after_the_model() {
        let beam = Configuration::parse("beam5,whisper-cpp").unwrap();
        assert_eq!(beam.engine, Engine::WhisperCpp);
        assert_eq!(beam.to_string(), "nb-whisper-large,whisper-cpp,beam5,trim");
        assert_eq!(beam.unavailable(), None);
        assert_eq!(
            Configuration::parse("transcribe-cpp").unwrap(),
            Configuration::default()
        );
        let names: Vec<String> = Configuration::whisper_cpp()
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            names,
            [
                "nb-whisper-large,whisper-cpp,greedy,trim",
                "nb-whisper-large,whisper-cpp,beam5,trim"
            ]
        );
        for configuration in Configuration::whisper_cpp() {
            let name = configuration.to_string();
            assert_eq!(
                Configuration::parse(&name).unwrap(),
                configuration,
                "{name}"
            );
        }
        assert_eq!(
            Configuration::parse("bokfink-q8_0,whisper-cpp")
                .unwrap()
                .unavailable(),
            Some("whisper.cpp laster bare Whisper-modeller")
        );
        assert!(
            Configuration::parse("whisper-cpp,transcribe-cpp")
                .unwrap_err()
                .contains("setter motoren to ganger.")
        );
    }

    #[test]
    fn bokfink_and_nordlyd_run_and_beam_search_is_named_but_not_available() {
        for (word, model) in [
            ("bokfink-bf16", Model::BokfinkBf16),
            ("bokfink-q8_0", Model::BokfinkQ8),
            ("nordlyd-0.6b-bf16", Model::Nordlyd06Bf16),
            ("nordlyd-0.6b-q8_0", Model::Nordlyd06Q8),
            ("nordlyd-1.7b-bf16", Model::Nordlyd17Bf16),
            ("nordlyd-1.7b-q8_0", Model::Nordlyd17Q8),
        ] {
            let qwen = Configuration::parse(word).unwrap();
            assert_eq!(qwen.model, model);
            assert_eq!(qwen.unavailable(), None);
            assert_eq!(qwen.to_string(), format!("{word},greedy,trim"));
            assert_eq!(
                Configuration::parse(&format!("{word},whisper-cpp"))
                    .unwrap()
                    .unavailable(),
                Some("whisper.cpp laster bare Whisper-modeller")
            );
        }
        let beam = Configuration::parse("beam5").unwrap();
        assert_eq!(beam.unavailable(), Some("motoren dekoder bare grådig"));
    }

    #[test]
    fn the_comparison_changes_one_setting_at_a_time() {
        let comparison = Configuration::comparison();
        let today = comparison[0];
        assert_eq!(today, Configuration::default());
        for configuration in &comparison[1..] {
            let changed = [
                configuration.model != today.model,
                configuration.engine != today.engine,
                configuration.decoding != today.decoding,
                configuration.trim_silence != today.trim_silence,
                configuration.high_pass != today.high_pass,
                configuration.rnnoise != today.rnnoise,
                configuration.normalise_level != today.normalise_level,
            ];
            assert_eq!(changed.iter().filter(|&&c| c).count(), 1, "{configuration}");
        }
    }
}
