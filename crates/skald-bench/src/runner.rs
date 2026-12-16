//! Runs every take of a test set through each configuration, as Skald runs a take: the level check on the
//! take as recorded, the filters, VAD and its 250 ms check, the silence around the speech cut or kept,
//! the model, and the check of its text. A take the gate stops counts as nothing inserted.
//!
//! Each model is loaded once and runs all its transcribe.cpp configurations before the next is loaded;
//! whisper.cpp's configurations run last, through its tool, which loads the model for each take. Silero
//! VAD is loaded once for the whole run.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use skald_audio::{LEVEL_FLOOR_DBFS, LEVEL_INTERVAL, SAMPLE_RATE};
use skald_core::config::Language;
use skald_core::silence::Silence;
use skald_core::silence_gate::{self, Decision, Reason};
use skald_core::vocabulary::{Form, Prompt};
use skald_engine::{Segment, TRIM_MARGIN, TakeOptions, Transcriber, Vad, Window};

use crate::audio;
use crate::configuration::{Configuration, Decoding, Engine, Model, Segments};
use crate::score::Score;
use crate::set::Clip;
use crate::whisper_cli::{self, WhisperCli};

/// What the run needs besides the takes and configurations.
#[derive(Debug)]
pub struct Setup {
    /// The file of each model, for the models the configurations name.
    pub models: BTreeMap<Model, PathBuf>,
    pub vad: PathBuf,
    pub language: Language,
    pub prompt: Prompt,
    pub silence: Silence,
    /// For the configurations that run in whisper.cpp.
    pub whisper_cli: Option<WhisperCli>,
}

/// One take through one configuration.
#[derive(Debug, Clone)]
pub struct TakeResult {
    pub clip: usize,
    /// What would be inserted: the model's text, or nothing when the gate stopped the take.
    pub text: String,
    /// What the model wrote, if it ran, before the configuration dropped any segment.
    pub model_text: Option<String>,
    pub heard_nothing: Option<Reason>,
    /// False when the model stopped early.
    pub complete: bool,
    /// Windows decoded again at a higher temperature, where the engine reports it.
    pub fallbacks: Option<u32>,
    /// How each of Whisper's windows was decoded, where the engine reports it.
    pub windows: Vec<Window>,
    /// The model's timed segments, all of them, when the configuration asks for segments.
    pub segments: Vec<Segment>,
    /// Where the last speech VAD found ends in the audio the model was given.
    pub speech_end: Duration,
    /// The segments the configuration dropped as written where VAD heard no speech.
    pub dropped: usize,
    pub score: Score,
    pub audio: Duration,
    pub speech: Duration,
    pub vad_time: Duration,
    pub transcribe_time: Duration,
}

#[derive(Debug, Clone)]
pub enum Outcome {
    Ran {
        takes: Vec<TakeResult>,
        device: String,
    },
    Unavailable(&'static str),
    Failed(String),
}

/// Told about each step as it happens, for progress and for writing results as they come.
pub trait Progress {
    fn loading(&mut self, model: Model, path: &std::path::Path);
    fn loaded(&mut self, model: Model, device: &str, took: Duration);
    fn configuration(&mut self, index: usize, configuration: &Configuration);
    fn take(&mut self, configuration: &Configuration, clip: &Clip, result: &TakeResult);
    fn finished(&mut self, index: usize, configuration: &Configuration, outcome: &Outcome);
}

/// Runs the takes through the configurations; the outcomes are in the configurations' order. Fails only
/// when the takes or VAD cannot be read; a model that cannot be loaded or a take that fails is the
/// outcome of its configurations.
pub fn run(
    clips: &[Clip],
    configurations: &[Configuration],
    setup: &Setup,
    progress: &mut impl Progress,
) -> Result<Vec<Outcome>, String> {
    let takes: Vec<Vec<f32>> = clips
        .iter()
        .map(|clip| audio::read_wav(&clip.wav))
        .collect::<Result<_, _>>()?;
    let mut vad = Vad::load(&setup.vad).map_err(|e| e.to_string())?;

    let mut outcomes: Vec<Option<Outcome>> = configurations
        .iter()
        .map(|c| unavailable(c, &setup.models).map(Outcome::Unavailable))
        .collect();
    for (index, configuration) in configurations.iter().enumerate() {
        if let Some(outcome) = &outcomes[index] {
            progress.finished(index, configuration, outcome);
        }
    }

    let in_transcribe_cpp = |c: &Configuration| c.engine == Engine::TranscribeCpp;
    let mut models: Vec<Model> = Vec::new();
    for (configuration, outcome) in configurations.iter().zip(&outcomes) {
        if outcome.is_none()
            && in_transcribe_cpp(configuration)
            && !models.contains(&configuration.model)
        {
            models.push(configuration.model);
        }
    }

    for model in models {
        let indices: Vec<usize> = (0..configurations.len())
            .filter(|&i| {
                outcomes[i].is_none()
                    && in_transcribe_cpp(&configurations[i])
                    && configurations[i].model == model
            })
            .collect();
        let mut transcriber = match load(model, setup, progress) {
            Ok(transcriber) => transcriber,
            Err(reason) => {
                for &index in &indices {
                    let outcome = Outcome::Failed(reason.clone());
                    progress.finished(index, &configurations[index], &outcome);
                    outcomes[index] = Some(outcome);
                }
                continue;
            }
        };
        for index in indices {
            let configuration = &configurations[index];
            let decoding = match configuration.decoding {
                Decoding::Greedy => skald_engine::Decoding::Greedy,
                Decoding::Beam5 => unreachable!("an unavailable configuration does not run"),
            };
            let mut backend = Backend::TranscribeCpp {
                transcriber: &mut transcriber,
                options: TakeOptions {
                    language: setup.language,
                    prompt: &setup.prompt,
                    decoding,
                },
                segments: configuration.segments,
            };
            let outcome = run_configuration(
                index,
                configuration,
                clips,
                &takes,
                &mut backend,
                &mut vad,
                setup,
                progress,
            );
            outcomes[index] = Some(outcome);
        }
        // The model is dropped here, before the next is loaded and before the process exits.
    }

    let prompt = setup.prompt.text();
    for (index, configuration) in configurations.iter().enumerate() {
        if outcomes[index].is_some() || configuration.engine != Engine::WhisperCpp {
            continue;
        }
        let backend = match (&setup.whisper_cli, model_path(configuration.model, setup)) {
            (Some(tool), Ok(model)) => Ok(Backend::WhisperCpp {
                tool,
                request: whisper_cli::Request {
                    model,
                    language: setup.language,
                    prompt: &prompt,
                    decoding: configuration.decoding,
                },
                device: None,
            }),
            (None, _) => Err("whisper-cpp trenger --whisper-cli FIL.".to_owned()),
            (_, Err(reason)) => Err(reason),
        };
        let outcome = match backend {
            Ok(mut backend) => run_configuration(
                index,
                configuration,
                clips,
                &takes,
                &mut backend,
                &mut vad,
                setup,
                progress,
            ),
            Err(reason) => {
                let outcome = Outcome::Failed(reason);
                progress.finished(index, configuration, &outcome);
                outcome
            }
        };
        outcomes[index] = Some(outcome);
    }

    Ok(outcomes
        .into_iter()
        .map(|outcome| outcome.expect("every configuration has run, failed or is unavailable"))
        .collect())
}

/// Why the bench cannot run a configuration, if it cannot, in bokmål: something the engine lacks, or a model
/// without a file.
fn unavailable(
    configuration: &Configuration,
    models: &BTreeMap<Model, PathBuf>,
) -> Option<&'static str> {
    configuration.unavailable().or_else(|| {
        (!models.contains_key(&configuration.model))
            .then_some("ingen fil for modellen; oppgi den med --model ID=FIL")
    })
}

fn model_path(model: Model, setup: &Setup) -> Result<&Path, String> {
    setup
        .models
        .get(&model)
        .map(PathBuf::as_path)
        .ok_or_else(|| {
            format!(
                "Ingen fil for {}. Oppgi den med --model {}=FIL.",
                model.id(),
                model.id()
            )
        })
}

fn load(model: Model, setup: &Setup, progress: &mut impl Progress) -> Result<Transcriber, String> {
    let path = model_path(model, setup)?;
    progress.loading(model, path);
    let started = Instant::now();
    let transcriber = Transcriber::load(path).map_err(|e| e.to_string())?;
    progress.loaded(model, &transcriber.device(), started.elapsed());
    Ok(transcriber)
}

/// What turns the speech of a take into text: transcribe.cpp with the model loaded in this process, as
/// Skald runs it, or whisper.cpp's tool, started for each take.
enum Backend<'a> {
    TranscribeCpp {
        transcriber: &'a mut Transcriber,
        options: TakeOptions<'a>,
        segments: Segments,
    },
    WhisperCpp {
        tool: &'a WhisperCli,
        request: whisper_cli::Request<'a>,
        /// As the tool reported it for the last take.
        device: Option<String>,
    },
}

/// What the model wrote for a take.
struct ModelText {
    /// The text as written, without the segments the configuration dropped.
    text: String,
    /// The text before any segment was dropped.
    written: String,
    complete: bool,
    took: Duration,
    fallbacks: Option<u32>,
    windows: Vec<Window>,
    /// Every segment the model wrote, dropped or not.
    segments: Vec<Segment>,
    dropped: usize,
}

impl Backend<'_> {
    /// The model's text for the audio; `speech_end` is where VAD heard the last speech in it.
    fn transcribe(&mut self, samples: &[f32], speech_end: Duration) -> Result<ModelText, String> {
        match self {
            Self::TranscribeCpp {
                transcriber,
                options,
                segments,
            } => {
                let mut transcript = match segments {
                    Segments::Off => transcriber.transcribe(samples, options),
                    Segments::Kept | Segments::DropTail => {
                        transcriber.transcribe_in_segments(samples, options)
                    }
                }
                .map_err(|e| e.to_string())?;
                let written = transcript.text.clone();
                if *segments == Segments::DropTail {
                    transcript.drop_segments_from(speech_end);
                }
                let fallbacks = (!transcript.windows.is_empty())
                    .then(|| transcript.windows.iter().map(|w| w.fallbacks).sum());
                let dropped = transcript.dropped.len();
                let mut all = transcript.segments;
                all.extend(transcript.dropped);
                Ok(ModelText {
                    text: transcript.text,
                    written,
                    complete: transcript.complete,
                    took: transcript.timings.total,
                    fallbacks,
                    windows: transcript.windows,
                    segments: all,
                    dropped,
                })
            }
            Self::WhisperCpp {
                tool,
                request,
                device,
            } => {
                let run = tool.transcribe(samples, request)?;
                *device = Some(run.device);
                // The tool does not say whether it stopped early.
                Ok(ModelText {
                    written: run.text.clone(),
                    text: run.text,
                    complete: true,
                    took: run.took,
                    fallbacks: Some(run.fallbacks),
                    windows: Vec::new(),
                    segments: Vec::new(),
                    dropped: 0,
                })
            }
        }
    }

    fn device(&self) -> String {
        match self {
            Self::TranscribeCpp { transcriber, .. } => transcriber.device(),
            Self::WhisperCpp { device, .. } => device.clone().unwrap_or_default(),
        }
    }

    /// The form the model is given Kenningar in; whisper.cpp runs Whisper models only.
    fn form(&self) -> Form {
        match self {
            Self::TranscribeCpp { transcriber, .. } => transcriber.form(),
            Self::WhisperCpp { .. } => Form::Sentence,
        }
    }
}

/// Runs every take through one configuration, telling `progress` as it goes.
#[allow(clippy::too_many_arguments)]
fn run_configuration(
    index: usize,
    configuration: &Configuration,
    clips: &[Clip],
    takes: &[Vec<f32>],
    backend: &mut Backend,
    vad: &mut Vad,
    setup: &Setup,
    progress: &mut impl Progress,
) -> Outcome {
    progress.configuration(index, configuration);
    let mut results = Vec::with_capacity(clips.len());
    let mut failure = None;
    for (clip_index, (clip, take)) in clips.iter().zip(takes).enumerate() {
        match run_take(clip_index, clip, take, configuration, backend, vad, setup) {
            Ok(result) => {
                progress.take(configuration, clip, &result);
                results.push(result);
            }
            Err(e) => {
                failure = Some(format!("{}: {e}", clip.name));
                break;
            }
        }
    }
    let outcome = match failure {
        None => Outcome::Ran {
            takes: results,
            device: backend.device(),
        },
        Some(reason) => Outcome::Failed(reason),
    };
    progress.finished(index, configuration, &outcome);
    outcome
}

fn run_take(
    index: usize,
    clip: &Clip,
    take: &[f32],
    configuration: &Configuration,
    backend: &mut Backend,
    vad: &mut Vad,
    setup: &Setup,
) -> Result<TakeResult, String> {
    let mut result = TakeResult {
        clip: index,
        text: String::new(),
        model_text: None,
        heard_nothing: None,
        complete: true,
        fallbacks: None,
        windows: Vec::new(),
        segments: Vec::new(),
        speech_end: Duration::ZERO,
        dropped: 0,
        score: Score::new(&clip.reference, ""),
        audio: seconds(take.len()),
        speech: Duration::ZERO,
        vad_time: Duration::ZERO,
        transcribe_time: Duration::ZERO,
    };
    // The level check reads the take as recorded, as the meter does.
    let loudest = loudest_dbfs(take);
    if let Err(reason) = silence_gate::check_level(loudest) {
        result.heard_nothing = Some(reason);
        return Ok(result);
    }

    let samples = audio::filtered(take, configuration)?;
    let started = Instant::now();
    let speech = vad.detect(&samples).map_err(|e| e.to_string())?;
    result.vad_time = started.elapsed();
    result.speech = speech.duration();
    if let Err(reason) = silence_gate::check_speech(result.speech) {
        result.heard_nothing = Some(reason);
        return Ok(result);
    }

    let after = configuration
        .tail_ms
        .map_or(TRIM_MARGIN, |ms| Duration::from_millis(ms.into()));
    let (input, speech_end) = if configuration.trim_silence {
        (
            speech.trim_with(&samples, TRIM_MARGIN, after),
            speech.end_in_trim(TRIM_MARGIN),
        )
    } else {
        let end = speech.segments().last().map_or(0, |segment| segment.end);
        (&samples[..], seconds(end))
    };
    let input = if configuration.window_tail {
        within_window(input, speech_end)
    } else {
        input
    };
    result.speech_end = speech_end;
    let transcript = backend.transcribe(input, speech_end)?;
    result.transcribe_time = transcript.took;
    result.complete = transcript.complete;
    result.fallbacks = transcript.fallbacks;
    result.windows = transcript.windows;
    result.segments = transcript.segments;
    result.dropped = transcript.dropped;
    let given = setup.prompt.in_form(backend.form());
    match silence_gate::decide(
        loudest,
        result.speech,
        &transcript.text,
        &setup.silence,
        given.parts(),
    ) {
        Decision::Insert => result.text = transcript.text,
        Decision::HeardNothing(reason) => result.heard_nothing = Some(reason),
    }
    result.model_text = Some(transcript.written);
    result.score = Score::new(&clip.reference, &result.text);
    Ok(result)
}

/// Whisper's window: transcribe.cpp decodes a take without timestamps 30 seconds at a time.
const WINDOW_SAMPLES: usize = 30 * SAMPLE_RATE as usize;

/// The audio up to the end of the window `speech_end` falls in, when it goes on past it: the windows
/// after it would hold nothing VAD calls speech.
fn within_window(samples: &[f32], speech_end: Duration) -> &[f32] {
    let end = (speech_end.as_secs_f64() * f64::from(SAMPLE_RATE)) as usize;
    let boundary = (end / WINDOW_SAMPLES + 1) * WINDOW_SAMPLES;
    &samples[..samples.len().min(boundary)]
}

fn seconds(samples: usize) -> Duration {
    Duration::from_secs_f64(samples as f64 / f64::from(SAMPLE_RATE))
}

/// The take's loudest level reading: the RMS of each stretch the meter reads, in dBFS.
fn loudest_dbfs(samples: &[f32]) -> f32 {
    let per_reading = (u128::from(SAMPLE_RATE) * LEVEL_INTERVAL.as_millis() / 1000) as usize;
    samples
        .chunks(per_reading)
        .map(|chunk| {
            let mean =
                chunk.iter().map(|&s| f64::from(s).powi(2)).sum::<f64>() / chunk.len() as f64;
            ((10.0 * mean.log10()) as f32).max(LEVEL_FLOOR_DBFS)
        })
        .fold(LEVEL_FLOOR_DBFS, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_without_a_file_is_not_available() {
        let bokfink = Configuration::parse("bokfink-q8_0").unwrap();
        let mut models = BTreeMap::new();
        assert_eq!(
            unavailable(&bokfink, &models),
            Some("ingen fil for modellen; oppgi den med --model ID=FIL")
        );
        models.insert(Model::BokfinkQ8, PathBuf::from("/models/bokfink.gguf"));
        assert_eq!(unavailable(&bokfink, &models), None);
    }

    #[test]
    fn within_window_cuts_a_tail_that_would_open_a_window_of_its_own() {
        let take = vec![0.0f32; 31 * SAMPLE_RATE as usize];
        assert_eq!(
            within_window(&take, Duration::from_millis(29_900)).len(),
            WINDOW_SAMPLES
        );
        assert_eq!(
            within_window(&take, Duration::from_millis(30_100)).len(),
            take.len()
        );
        assert_eq!(
            within_window(&take[..16_000], Duration::from_millis(500)).len(),
            16_000
        );
    }

    #[test]
    fn loudest_reading_of_a_take() {
        let mut take = vec![0.0f32; 16_000];
        take[960..1920].fill(0.5);
        assert!((loudest_dbfs(&take) - 20.0 * 0.5f32.log10()).abs() < 1e-4);
        assert_eq!(loudest_dbfs(&[0.0; 100]), LEVEL_FLOOR_DBFS);
        assert_eq!(loudest_dbfs(&[]), LEVEL_FLOOR_DBFS);
    }
}
