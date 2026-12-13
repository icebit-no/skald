//! Transcription through transcribe.cpp: the speech model loaded once and kept while the app runs, Silero
//! VAD to find the speech in a take, the silence gate between them, and the model's tokenizer for the
//! token meter of Kenningar. It runs two model families: Whisper, as NB-Whisper, and Qwen3-ASR, as NB-ASR
//! Bokfink and Nordlyd. Each is given Kenningar in its own form ([`Form`]) and within its own limit.
//!
//! A take is 16 kHz mono samples, full scale ±1.0. [`Engine::take`] runs it through the silence gate in
//! the order docs/design.md, Silence, gives, and transcribes it only when there is speech to transcribe.

use std::ffi::{CStr, CString};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use skald_core::config::Language;
use skald_core::silence::Silence;
use skald_core::silence_gate::{self, Decision};
use skald_core::vocabulary::{CountTokens, Fitted, Form, Prompt};

mod backends;
mod memory;
mod native;
mod text;
mod vad;

pub use backends::gpu_available;
pub use memory::memory;
pub use vad::{Speech, TRIM_MARGIN, Vad};

/// The rate of the samples every take is given in.
pub const SAMPLE_RATE: u32 = 16_000;

/// What a loaded model computes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compute {
    Metal,
    Vulkan,
    Cpu,
}

impl Compute {
    /// From the device a loaded model names, such as «MTL0», «Vulkan0» or «CPU».
    pub fn of_device(device: &str) -> Self {
        if device.starts_with("MTL") {
            Compute::Metal
        } else if device.starts_with("Vulkan") {
            Compute::Vulkan
        } else {
            Compute::Cpu
        }
    }
}

/// The tokens a Whisper prompt may take (docs/design.md, Vocabulary and corrections): half of Whisper's
/// 448-token decoder window, less one, comes before each 30-second window's own text. Skald's build of
/// transcribe.cpp lets the prompt and the text before the window share that room, the prompt first
/// (D-23), so the whole of it is the prompt's.
pub const PROMPT_TOKENS: usize = 223;

/// The tokens a Qwen3-ASR model's terms may take. Its context would hold far more, but NbAiLab asks for a
/// short list for Bokfink, each token adds to the time of every take, and lists longer than this measured
/// no better (D-75); with the same limit as Whisper's, a list fitted for one model fits the other.
pub const TERMS_TOKENS: usize = 223;

/// How the model picks each next token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Decoding {
    /// The likeliest token at temperature 0, falling back to higher temperatures when a window's text
    /// repeats itself or the model doubts it, as Whisper does. transcribe.cpp decodes Whisper no other
    /// way.
    #[default]
    Greedy,
}

/// What a take is transcribed with.
#[derive(Debug, Clone, Copy)]
pub struct TakeOptions<'a> {
    pub language: Language,
    /// The prompt made from Kenningar, in any form: the engine turns it into the form the model takes and
    /// fits it to the model's limit before it is sent.
    pub prompt: &'a Prompt,
    pub decoding: Decoding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Timings {
    pub mel: Duration,
    pub encode: Duration,
    pub decode: Duration,
    /// The whole call, which also covers preparing the prompt and copying the text.
    pub total: Duration,
}

/// What the model wrote for a take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transcript {
    /// As the model wrote it, before corrections.
    pub text: String,
    /// False when transcription stopped early, at the output limit or because the text began to
    /// repeat; the text is what came before.
    pub complete: bool,
    /// The prompt as it was sent, in the model's form.
    pub prompt: Fitted,
    pub timings: Timings,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A model file that could not be loaded: missing, unreadable, or not a model this engine runs.
    Load {
        path: PathBuf,
        reason: String,
    },
    Vad {
        reason: String,
    },
    Transcribe {
        reason: String,
    },
    /// A text for the model with a NUL character in it, which the model cannot be given.
    Nul,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load { path, reason } => write!(f, "could not load {}: {reason}", path.display()),
            Self::Vad { reason } => write!(f, "speech detection failed: {reason}"),
            Self::Transcribe { reason } => write!(f, "transcription failed: {reason}"),
            Self::Nul => f.write_str("the text holds a NUL character"),
        }
    }
}

impl std::error::Error for Error {}

/// Sends the engine's own log lines to the `log` crate, where the app's logger shows or drops them;
/// without it they go to standard error. Call it once, before loading a model.
pub fn route_logs_to_log_crate() {
    transcribe_cpp::init_logging();
}

/// A speech model, loaded once and kept for every take.
///
/// Drop it before the process exits: the Metal backend aborts the process at exit when a model is still
/// loaded. Dropping it frees the model even while a [`Tokenizer`] made from it is kept.
pub struct Transcriber {
    // Declared before the model, so it is dropped first.
    session: native::Session,
    model: SharedModel,
    family: Family,
    /// Counts what the model took of the GPU's memory until it is dropped.
    _held: memory::Held,
}

/// The model families the engine runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    Whisper,
    Qwen3Asr,
}

impl Family {
    /// From the family a loaded model names.
    fn of_arch(arch: &str) -> Option<Self> {
        match arch {
            "whisper" => Some(Self::Whisper),
            "qwen3_asr" => Some(Self::Qwen3Asr),
            _ => None,
        }
    }

    /// The code the family's models take for bokmål or nynorsk. NB-Whisper's language tokens are `no` and
    /// `nn`. A Bokfink or Nordlyd GGUF declares `nb` and `nn`, and names them «Norwegian» and «Norwegian
    /// Nynorsk» in the language prefix (docs/research/bokfink-gguf.md, nordlyd.md).
    fn language(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::Whisper, Language::Bokmal) => "no",
            (Self::Qwen3Asr, Language::Bokmal) => "nb",
            (_, Language::Nynorsk) => "nn",
        }
    }

    /// Whisper reads a prompt as text before its own. Qwen3-ASR takes keyword context in its system
    /// message, and NbAiLab asks for Bokfink's and Nordlyd's as plain words and names separated by spaces,
    /// with no sentence (docs/research/bokfink-gguf.md, nordlyd.md).
    fn form(self) -> Form {
        match self {
            Self::Whisper => Form::Sentence,
            Self::Qwen3Asr => Form::Terms,
        }
    }

    fn prompt_limit(self) -> usize {
        match self {
            Self::Whisper => PROMPT_TOKENS,
            Self::Qwen3Asr => TERMS_TOKENS,
        }
    }

    /// The tokens a prompt's text takes as the family reads it: Whisper's after one space, as its
    /// tokenizer reads the start of a text, Qwen3-ASR's as it stands, right after the system message's
    /// opening. A text the tokenizer cannot take counts as more than any limit, so it is never sent.
    fn count(self, model: &native::Model, text: &str) -> usize {
        let text = text.trim();
        if text.is_empty() {
            return 0;
        }
        let tokens = match self {
            Self::Whisper => model.tokenize(&format!(" {text}")),
            Self::Qwen3Asr => model.tokenize(text),
        };
        tokens.map_or(usize::MAX, |tokens| tokens.len())
    }
}

/// The loaded model, which a [`Tokenizer`] reads from other threads while the session computes on it.
/// transcribe.cpp allows a model to be queried from any thread while one run computes; tokenizing reads
/// only its vocabulary.
type ModelCell = Arc<Mutex<Option<native::Model>>>;

/// The transcriber's hold on the model: freed when the transcriber is dropped, after its session, however
/// many tokenizers still point at the cell.
struct SharedModel(ModelCell);

impl SharedModel {
    fn with<T>(&self, read: impl FnOnce(&native::Model) -> T) -> Option<T> {
        read_model(&self.0, read)
    }
}

/// Reads the model in the cell; `None` once it is dropped.
fn read_model<T>(cell: &ModelCell, read: impl FnOnce(&native::Model) -> T) -> Option<T> {
    cell.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(read)
}

impl Drop for SharedModel {
    fn drop(&mut self) {
        drop(self.0.lock().unwrap_or_else(PoisonError::into_inner).take());
    }
}

/// Counts tokens with a loaded model from any thread, without waiting for a take it transcribes. Once the
/// model is dropped it counts nothing.
#[derive(Clone)]
pub struct Tokenizer {
    model: ModelCell,
    family: Family,
}

impl fmt::Debug for Tokenizer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tokenizer").finish_non_exhaustive()
    }
}

impl Tokenizer {
    /// The tokens a prompt's text takes, as [`Transcriber`] counts them; `None` once the model is dropped.
    pub fn count(&self, text: &str) -> Option<usize> {
        read_model(&self.model, |model| self.family.count(model, text))
    }

    /// The form the model takes Kenningar in.
    pub fn form(&self) -> Form {
        self.family.form()
    }

    /// The most tokens the model is sent of Kenningar.
    pub fn prompt_limit(&self) -> usize {
        self.family.prompt_limit()
    }
}

impl fmt::Debug for Transcriber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Transcriber")
            .field("device", &self.device())
            .finish_non_exhaustive()
    }
}

impl Transcriber {
    /// Loads a Whisper model, NbAiLab's `ggml-model.bin` for NB-Whisper or a Whisper GGUF, or a Qwen3-ASR
    /// GGUF such as Bokfink's or Nordlyd's.
    pub fn load(path: &Path) -> Result<Self, Error> {
        let (model, held) = memory::Held::while_loading(|| native::Model::load(path))?;
        let arch = model.arch();
        let family = Family::of_arch(&arch).ok_or_else(|| Error::Load {
            path: path.to_owned(),
            reason: format!("a {arch} model, neither Whisper nor Qwen3-ASR"),
        })?;
        let session = native::Session::new(&model)?;
        Ok(Self {
            session,
            model: SharedModel(Arc::new(Mutex::new(Some(model)))),
            family,
            _held: held,
        })
    }

    /// The device the model computes on: «MTL0», the GPU through Metal, on a Mac.
    pub fn device(&self) -> String {
        self.model.with(native::Model::device).unwrap_or_default()
    }

    /// Counts with this model from other threads, while it transcribes here.
    pub fn tokenizer(&self) -> Tokenizer {
        Tokenizer {
            model: Arc::clone(&self.model.0),
            family: self.family,
        }
    }

    /// The form the model takes Kenningar in.
    pub fn form(&self) -> Form {
        self.family.form()
    }

    /// The most tokens the model is sent of Kenningar.
    pub fn prompt_limit(&self) -> usize {
        self.family.prompt_limit()
    }

    /// Transcribes 16 kHz mono samples. The prompt is turned into the model's form and fitted to its
    /// limit by dropping whole parts from its front, so the most important words are kept for either
    /// family. Whisper's heads every 30-second window of a long take. A Qwen3-ASR model is given the
    /// words and names as terms of keyword context, nothing when there are none, and runs the whole take
    /// in one call; the control tags it may write, such as `<laughter>`, are taken out of its text.
    pub fn transcribe(
        &mut self,
        samples: &[f32],
        options: &TakeOptions,
    ) -> Result<Transcript, Error> {
        let started = Instant::now();
        let Decoding::Greedy = options.decoding;
        let language =
            CString::new(self.family.language(options.language)).map_err(|_| Error::Nul)?;
        let prompt = options.prompt.in_form(self.family.form());
        let fitted = prompt.fit(self.family.prompt_limit(), self);
        let run = match self.family {
            Family::Whisper => {
                let c_prompt = CString::new(fitted.text.as_str()).map_err(|_| Error::Nul)?;
                let request = native::Request::Whisper {
                    language: &language,
                    prompt: (!fitted.text.is_empty()).then_some(c_prompt.as_c_str()),
                };
                self.session.run(samples, request)?
            }
            Family::Qwen3Asr => {
                let terms = prompt
                    .kept(fitted.dropped)
                    .into_iter()
                    .map(|term| CString::new(term).map_err(|_| Error::Nul))
                    .collect::<Result<Vec<_>, _>>()?;
                let terms: Vec<&CStr> = terms.iter().map(CString::as_c_str).collect();
                let request = native::Request::Qwen3Asr {
                    language: &language,
                    terms: &terms,
                };
                let mut run = self.session.run(samples, request)?;
                run.text = text::without_control_tags(&run.text);
                run
            }
        };
        Ok(Transcript {
            text: run.text,
            complete: run.complete,
            prompt: fitted,
            timings: Timings {
                mel: run.mel,
                encode: run.encode,
                decode: run.decode,
                total: started.elapsed(),
            },
        })
    }
}

impl CountTokens for Transcriber {
    fn count_tokens(&self, text: &str) -> usize {
        self.model
            .with(|model| self.family.count(model, text))
            .unwrap_or(usize::MAX)
    }
}

/// The speech model and VAD together, which take a recording to text or to «Hørte ingenting». Like the
/// [`Transcriber`] in it, it must be dropped before the process exits.
#[derive(Debug)]
pub struct Engine {
    transcriber: Transcriber,
    vad: Vad,
}

/// How a take ended.
#[derive(Debug, Clone, PartialEq)]
pub struct Take {
    pub decision: Decision,
    /// The speech VAD found, none when the take stayed below speech level and VAD did not run.
    pub speech: Speech,
    pub vad_time: Duration,
    /// None when the gate ended the take before the model ran.
    pub transcript: Option<Transcript>,
}

impl Take {
    /// The text to insert, before corrections; none when the take heard nothing.
    pub fn text(&self) -> Option<&str> {
        match (self.decision, &self.transcript) {
            (Decision::Insert, Some(transcript)) => Some(&transcript.text),
            _ => None,
        }
    }
}

impl Engine {
    pub fn load(model: &Path, vad_model: &Path) -> Result<Self, Error> {
        Ok(Self {
            transcriber: Transcriber::load(model)?,
            vad: Vad::load(vad_model)?,
        })
    }

    pub fn transcriber(&self) -> &Transcriber {
        &self.transcriber
    }

    /// Counts with the speech model from other threads, while it transcribes takes here.
    pub fn tokenizer(&self) -> Tokenizer {
        self.transcriber.tokenizer()
    }

    /// The model alone, for transcribing without the silence gate, as a measurement does.
    pub fn transcriber_mut(&mut self) -> &mut Transcriber {
        &mut self.transcriber
    }

    /// Runs a take through the silence gate and, when it has speech, the model: the level first, then
    /// VAD, then the model on the take with the silence before and after the speech cut away, then the
    /// text. `loudest_dbfs` is the take's loudest level reading.
    pub fn take(
        &mut self,
        samples: &[f32],
        loudest_dbfs: f32,
        options: &TakeOptions,
        silence: &Silence,
    ) -> Result<Take, Error> {
        let mut take = Take {
            decision: Decision::Insert,
            speech: Speech::default(),
            vad_time: Duration::ZERO,
            transcript: None,
        };
        if let Err(reason) = silence_gate::check_level(loudest_dbfs) {
            take.decision = Decision::HeardNothing(reason);
            return Ok(take);
        }

        let started = Instant::now();
        take.speech = self.vad.detect(samples)?;
        take.vad_time = started.elapsed();
        let speech = take.speech.duration();
        if let Err(reason) = silence_gate::check_speech(speech) {
            take.decision = Decision::HeardNothing(reason);
            return Ok(take);
        }

        let transcript = self
            .transcriber
            .transcribe(take.speech.trim(samples), options)?;
        let prompt = options.prompt.in_form(self.transcriber.form());
        let given = &prompt.parts()[transcript.prompt.dropped..];
        take.decision =
            silence_gate::decide(loudest_dbfs, speech, &transcript.text, silence, given);
        take.transcript = Some(transcript);
        Ok(take)
    }
}

impl CountTokens for Engine {
    fn count_tokens(&self, text: &str) -> usize {
        self.transcriber.count_tokens(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_device_names_what_the_model_computes_on() {
        assert_eq!(Compute::of_device("MTL0"), Compute::Metal);
        assert_eq!(Compute::of_device("Vulkan0"), Compute::Vulkan);
        assert_eq!(Compute::of_device("CPU"), Compute::Cpu);
    }

    #[test]
    fn bokmal_and_nynorsk_have_their_own_language_codes() {
        assert_eq!(Family::Whisper.language(Language::Bokmal), "no");
        assert_eq!(Family::Whisper.language(Language::Nynorsk), "nn");
        assert_eq!(Family::Qwen3Asr.language(Language::Bokmal), "nb");
        assert_eq!(Family::Qwen3Asr.language(Language::Nynorsk), "nn");
    }

    #[test]
    fn whisper_takes_the_sentence_and_qwen3_asr_the_terms() {
        assert_eq!(Family::Whisper.form(), Form::Sentence);
        assert_eq!(Family::Whisper.prompt_limit(), PROMPT_TOKENS);
        assert_eq!(Family::Qwen3Asr.form(), Form::Terms);
        assert_eq!(Family::Qwen3Asr.prompt_limit(), TERMS_TOKENS);
    }

    #[test]
    fn whisper_and_qwen3_asr_are_the_families_it_runs() {
        assert_eq!(Family::of_arch("whisper"), Some(Family::Whisper));
        assert_eq!(Family::of_arch("qwen3_asr"), Some(Family::Qwen3Asr));
        assert_eq!(Family::of_arch("parakeet"), None);
    }

    #[test]
    fn a_missing_model_file_is_a_load_error() {
        let path = Path::new("/nonexistent/skald/ggml-model.bin");
        match Transcriber::load(path) {
            Err(Error::Load { path: failed, .. }) => assert_eq!(failed, path),
            other => panic!("{other:?}"),
        }
        assert!(matches!(Vad::load(path), Err(Error::Load { .. })));
    }

    #[test]
    fn errors_say_what_failed() {
        let error = Error::Load {
            path: PathBuf::from("/models/x.bin"),
            reason: "file not found".into(),
        };
        assert_eq!(
            error.to_string(),
            "could not load /models/x.bin: file not found"
        );
    }
}
