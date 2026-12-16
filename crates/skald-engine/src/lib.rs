//! Transcription through transcribe.cpp: the speech model loaded once and kept while the app runs, Silero
//! VAD to find the speech in a take, the silence gate between them, and the model's tokenizer for the
//! token meter of Kenningar. It runs three model families: Whisper, as NB-Whisper; Qwen3-ASR, as NB-ASR
//! Bokfink and Nordlyd; and Parakeet, as Klang's Pianissimo. Each is given Kenningar in its own form
//! ([`Form`]) and within its own limit.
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

/// The words a Parakeet model's terms may hold. They are weighed in while the model decodes and take no room
/// in it. transcribe.cpp gives no token count for a Parakeet model, so words are counted; a list that fits
/// the other families fits here.
pub const BOOSTED_WORDS: usize = 223;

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

/// A stretch of the text with where in the audio the model put it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    /// From the start of the audio the model was given.
    pub start: Duration,
    pub end: Duration,
    pub text: String,
}

/// How Whisper decoded one 30-second window: at which temperature its text was accepted, after how many
/// rejected tries, and the measures that judged it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Window {
    pub temperature: f32,
    pub fallbacks: u32,
    pub compression_ratio: f32,
    pub avg_logprob: f32,
    pub no_speech_prob: f32,
    /// The window's text was dropped as no speech.
    pub no_speech: bool,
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
#[derive(Debug, Clone, PartialEq)]
pub struct Transcript {
    /// As the model wrote it, without the segments in [`Transcript::dropped`], before corrections.
    pub text: String,
    /// False when transcription stopped early, at the output limit or because the text began to
    /// repeat; the text is what came before.
    pub complete: bool,
    /// The prompt as it was sent, in the model's form.
    pub prompt: Fitted,
    pub timings: Timings,
    /// The text in segments with their times, when they were asked for and the model gave them.
    pub segments: Vec<Segment>,
    /// Segments taken out of the text because they start where VAD heard no more speech.
    pub dropped: Vec<Segment>,
    /// How each of Whisper's windows was decoded; none for other families.
    pub windows: Vec<Window>,
}

impl Transcript {
    /// Takes the segments that start at or after `speech_end` out of the text: written where VAD heard no
    /// more speech, they are the model's own (docs/research/tail.md). A take whose speech ends just before
    /// one of Whisper's 30-second windows ends leaves a window of nothing but the silence after it, and
    /// NB-Whisper writes a closing phrase there, such as «Det er greitt.». Nothing changes when the model
    /// gave no segments.
    pub fn drop_segments_from(&mut self, speech_end: Duration) {
        let (kept, dropped): (Vec<Segment>, Vec<Segment>) = std::mem::take(&mut self.segments)
            .into_iter()
            .partition(|segment| segment.start < speech_end);
        if !dropped.is_empty() {
            self.text = kept
                .iter()
                .map(|segment| segment.text.trim())
                .filter(|text| !text.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
        }
        self.segments = kept;
        self.dropped.extend(dropped);
    }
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
    Parakeet,
}

impl Family {
    /// From the family a loaded model names.
    fn of_arch(arch: &str) -> Option<Self> {
        match arch {
            "whisper" => Some(Self::Whisper),
            "qwen3_asr" => Some(Self::Qwen3Asr),
            "parakeet" => Some(Self::Parakeet),
            _ => None,
        }
    }

    /// The code the family's models take for bokmål or nynorsk. NB-Whisper's language tokens are `no` and
    /// `nn`. A Bokfink or Nordlyd GGUF declares `nb` and `nn`, and names them «Norwegian» and «Norwegian
    /// Nynorsk» in the language prefix (docs/research/bokfink-gguf.md, nordlyd.md). Pianissimo's declares
    /// the same two, each a row of its language prompt.
    fn language(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::Whisper, Language::Bokmal) => "no",
            (Self::Qwen3Asr | Self::Parakeet, Language::Bokmal) => "nb",
            (_, Language::Nynorsk) => "nn",
        }
    }

    /// Whisper reads a prompt as text before its own. Qwen3-ASR takes keyword context in its system
    /// message, and NbAiLab asks for Bokfink's and Nordlyd's as plain words and names separated by spaces,
    /// with no sentence (docs/research/bokfink-gguf.md, nordlyd.md). Parakeet reads no text at all: its
    /// decoder is drawn towards the terms.
    fn form(self) -> Form {
        match self {
            Self::Whisper => Form::Sentence,
            Self::Qwen3Asr | Self::Parakeet => Form::Terms,
        }
    }

    fn prompt_limit(self) -> usize {
        match self {
            Self::Whisper => PROMPT_TOKENS,
            Self::Qwen3Asr => TERMS_TOKENS,
            Self::Parakeet => BOOSTED_WORDS,
        }
    }

    /// The tokens a prompt's text takes as the family reads it: Whisper's after one space, as its
    /// tokenizer reads the start of a text, Qwen3-ASR's as it stands, right after the system message's
    /// opening. Parakeet's are counted in words ([`BOOSTED_WORDS`]). A text the tokenizer cannot take counts
    /// as more than any limit, so it is never sent.
    fn count(self, model: &native::Model, text: &str) -> usize {
        let text = text.trim();
        if text.is_empty() {
            return 0;
        }
        let tokens = match self {
            Self::Whisper => model.tokenize(&format!(" {text}")),
            Self::Qwen3Asr => model.tokenize(text),
            Self::Parakeet => return text.split_whitespace().count(),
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
    /// GGUF such as Bokfink's or Nordlyd's, or a Parakeet GGUF such as Pianissimo's.
    pub fn load(path: &Path) -> Result<Self, Error> {
        let (model, held) = memory::Held::while_loading(|| native::Model::load(path))?;
        let arch = model.arch();
        let family = Family::of_arch(&arch).ok_or_else(|| Error::Load {
            path: path.to_owned(),
            reason: format!("a {arch} model, not Whisper, Qwen3-ASR or Parakeet"),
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
        self.run(samples, options, false)
    }

    /// Transcribes as [`Transcriber::transcribe`] does, with the text also in segments with their times
    /// where the model gives them. Whisper then decodes with timestamps and starts each window where the
    /// last whole segment ended, not 30 seconds on; Qwen3-ASR gives no segments.
    pub fn transcribe_in_segments(
        &mut self,
        samples: &[f32],
        options: &TakeOptions,
    ) -> Result<Transcript, Error> {
        self.run(samples, options, true)
    }

    fn run(
        &mut self,
        samples: &[f32],
        options: &TakeOptions,
        segments: bool,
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
                    segments,
                };
                self.session.run(samples, request)?
            }
            Family::Qwen3Asr | Family::Parakeet => {
                let terms = prompt
                    .kept(fitted.dropped)
                    .into_iter()
                    .map(|term| CString::new(term).map_err(|_| Error::Nul))
                    .collect::<Result<Vec<_>, _>>()?;
                let terms: Vec<&CStr> = terms.iter().map(CString::as_c_str).collect();
                let request = native::Request::Terms {
                    language: &language,
                    terms: &terms,
                };
                let mut run = self.session.run(samples, request)?;
                if self.family == Family::Qwen3Asr {
                    run.text = text::without_control_tags(&run.text);
                }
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
            segments: run.segments,
            dropped: Vec::new(),
            windows: run.windows,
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
    /// text without the segments the model wrote after the speech, then the gate's check of that text.
    /// `loudest_dbfs` is the take's loudest level reading.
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

        let mut transcript = self
            .transcriber
            .transcribe_in_segments(take.speech.trim(samples), options)?;
        transcript.drop_segments_from(take.speech.end_in_trim(TRIM_MARGIN));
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

    fn segment(start_ms: u64, text: &str) -> Segment {
        Segment {
            start: Duration::from_millis(start_ms),
            end: Duration::from_millis(start_ms + 500),
            text: text.to_owned(),
        }
    }

    fn transcript(text: &str, segments: Vec<Segment>) -> Transcript {
        Transcript {
            text: text.to_owned(),
            complete: true,
            prompt: Fitted {
                text: String::new(),
                tokens: 0,
                dropped: 0,
            },
            timings: Timings::default(),
            segments,
            dropped: Vec::new(),
            windows: Vec::new(),
        }
    }

    #[test]
    fn a_segment_that_starts_after_the_speech_is_taken_out_of_the_text() {
        let mut written = transcript(
            "Kanskje med bål tent inne. Det er greitt!",
            vec![
                segment(0, " Kanskje med bål"),
                segment(1_200, " tent inne."),
                segment(30_000, " Det er greitt!"),
            ],
        );
        written.drop_segments_from(Duration::from_millis(29_920));
        assert_eq!(written.text, "Kanskje med bål tent inne.");
        assert_eq!(written.segments.len(), 2);
        assert_eq!(written.dropped, vec![segment(30_000, " Det er greitt!")]);
    }

    #[test]
    fn the_text_stays_as_written_when_every_segment_starts_within_the_speech() {
        let mut written = transcript(
            "Ja, takk.",
            vec![segment(0, " Ja,"), segment(900, " takk.")],
        );
        written.drop_segments_from(Duration::from_millis(1_000));
        assert_eq!(written.text, "Ja, takk.");
        assert!(written.dropped.is_empty());
        let mut unsegmented = transcript("Hei.", Vec::new());
        unsegmented.drop_segments_from(Duration::ZERO);
        assert_eq!(unsegmented.text, "Hei.");
    }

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
        assert_eq!(Family::of_arch("parakeet"), Some(Family::Parakeet));
        assert_eq!(Family::of_arch("canary"), None);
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
