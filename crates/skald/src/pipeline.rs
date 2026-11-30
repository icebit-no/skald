//! What happens to a recording once the take has ended: the silence gate and the model, the corrections,
//! the insertion and the history. It runs on a thread of its own, which holds the model for as long as Skald
//! runs, so the keys stay live while the model works and takes are inserted in the order they were made.
//! A file to transcribe for the command line is done on the same thread, between takes, as is a word
//! corrected in the history, which the thread keeps. The token meter's counts need only the model's
//! tokenizer, which answers from any thread at once, even while a take is transcribed or waits to be pasted.

use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use skald_audio::Recording;
use skald_core::Config;
use skald_core::history::Entry;
use skald_core::silence::Silence;
use skald_core::silence_gate::{Decision, Reason};
use skald_core::state::State;
use skald_core::vocabulary::Form;
use skald_engine::{Decoding, Engine, Take, TakeOptions};
use skald_input::{InsertError, InsertOptions, Inserted};

use crate::files;
use crate::sounds::{Chime, Sound};
use crate::wav;

/// The loaded model's view of Kenningar for the token meter: the form it is given Kenningar in, the most
/// tokens it is sent, and its tokenizer, which counts from any thread and at once.
#[derive(Clone)]
pub(crate) struct Counter {
    pub(crate) form: Form,
    pub(crate) limit: usize,
    count: CountTokens,
}

type CountTokens = Arc<dyn Fn(&str) -> Option<usize> + Send + Sync>;

impl Counter {
    pub(crate) fn new(
        form: Form,
        limit: usize,
        count: impl Fn(&str) -> Option<usize> + Send + Sync + 'static,
    ) -> Self {
        Self {
            form,
            limit,
            count: Arc::new(count),
        }
    }

    /// The tokens a prompt's text takes; `None` once the model is dropped.
    pub(crate) fn count(&self, text: &str) -> Option<usize> {
        (self.count)(text)
    }
}

/// The speech model and the silence gate around it.
pub(crate) trait Transcribe {
    /// Where the model computes, such as «MTL0».
    fn device(&self) -> String;
    fn token_counter(&self) -> Counter;
    fn take(
        &mut self,
        samples: &[f32],
        loudest_dbfs: f32,
        options: &TakeOptions,
        silence: &Silence,
    ) -> Result<Take, skald_engine::Error>;
}

/// Sends the engine's log lines to the `log` crate, which drops them with no logger installed, rather than
/// to standard error. The engine takes this once per process, before the first model loads.
pub(crate) fn route_engine_logs() {
    static ROUTED: std::sync::Once = std::sync::Once::new();
    ROUTED.call_once(skald_engine::route_logs_to_log_crate);
}

impl Transcribe for Engine {
    fn device(&self) -> String {
        self.transcriber().device()
    }

    fn token_counter(&self) -> Counter {
        let tokenizer = self.tokenizer();
        Counter::new(tokenizer.form(), tokenizer.prompt_limit(), move |text| {
            tokenizer.count(text)
        })
    }

    fn take(
        &mut self,
        samples: &[f32],
        loudest_dbfs: f32,
        options: &TakeOptions,
        silence: &Silence,
    ) -> Result<Take, skald_engine::Error> {
        Engine::take(self, samples, loudest_dbfs, options, silence)
    }
}

pub(crate) trait Insert {
    /// `pasted` is called once the paste keystroke is sent, before the wait to put the previous clipboard
    /// back.
    fn insert(
        &mut self,
        text: &str,
        options: &InsertOptions,
        pasted: impl FnOnce(),
    ) -> Result<Inserted, InsertError>;
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
impl Insert for skald_input::Inserter {
    fn insert(
        &mut self,
        text: &str,
        options: &InsertOptions,
        pasted: impl FnOnce(),
    ) -> Result<Inserted, InsertError> {
        skald_input::Inserter::insert(self, text, options, pasted)
    }
}

/// A finished take, handed over to be transcribed.
pub(crate) struct Job {
    /// The take's number, as the screen was told when it started.
    pub(crate) take: u64,
    pub(crate) recording: Recording,
    /// The settings as they stood when the take ended.
    pub(crate) config: Arc<Config>,
    pub(crate) ended_at: Instant,
    pub(crate) unix_ms: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Outcome {
    Inserted {
        text: String,
        inserted: Inserted,
        /// False when the model stopped early, so the text may lack its end.
        complete: bool,
    },
    NotInserted {
        text: String,
        error: InsertError,
        complete: bool,
    },
    HeardNothing(Reason),
    Failed(String),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Timings {
    pub(crate) audio: Duration,
    pub(crate) speech: Duration,
    pub(crate) vad: Duration,
    pub(crate) model: Option<skald_engine::Timings>,
    pub(crate) prompt_tokens: Option<usize>,
    /// Whole parts dropped from the front of Kenningar to fit.
    pub(crate) prompt_dropped: usize,
    /// From the end of the take until the text was ready to insert.
    pub(crate) ready: Option<Duration>,
}

/// How one take went.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Report {
    pub(crate) take: u64,
    pub(crate) microphone: String,
    pub(crate) outcome: Outcome,
    pub(crate) timings: Timings,
    /// Why the history could not be saved, naming the file.
    pub(crate) state_error: Option<String>,
    /// The history and the correction counts after the take.
    pub(crate) state: State,
}

pub(crate) struct Pipeline<T, I> {
    transcriber: T,
    inserter: I,
    chime: Arc<dyn Chime>,
    state: State,
    state_file: PathBuf,
}

impl<T: Transcribe, I: Insert> Pipeline<T, I> {
    pub(crate) fn new(
        transcriber: T,
        inserter: I,
        chime: Arc<dyn Chime>,
        state: State,
        state_file: PathBuf,
    ) -> Self {
        Self {
            transcriber,
            inserter,
            chime,
            state,
            state_file,
        }
    }

    /// Transcribes and inserts one take. A take with text updates the history and the correction counts
    /// and writes them to the state file, even when the insertion failed, so the text is not lost.
    /// `pasted` is called with the text as soon as it is pasted, a second before the previous clipboard
    /// is back and the take is done. A take that heard nothing plays the set's muted sound.
    pub(crate) fn process(&mut self, job: Job, pasted: impl FnOnce(&str)) -> Report {
        let set = job.config.played_sound_set();
        let report = self.transcribe_and_insert(job, pasted);
        if let Outcome::HeardNothing(_) = report.outcome {
            self.chime.play(&set, Sound::Nothing);
        }
        report
    }

    fn transcribe_and_insert(&mut self, job: Job, pasted: impl FnOnce(&str)) -> Report {
        let Job {
            take: number,
            recording,
            config,
            ended_at,
            unix_ms,
        } = job;
        let mut report = Report {
            take: number,
            microphone: recording.microphone.name.clone(),
            outcome: Outcome::HeardNothing(Reason::NoWords),
            timings: Timings {
                audio: recording.duration(),
                ..Timings::default()
            },
            state_error: None,
            state: self.state.clone(),
        };

        let prompt = config.vocabulary.prompt();
        let options = TakeOptions {
            language: config.language,
            prompt: &prompt,
            decoding: Decoding::Greedy,
        };
        let take = match self.transcriber.take(
            &recording.samples,
            recording.loudest_dbfs(),
            &options,
            &config.silence,
        ) {
            Ok(take) => take,
            Err(error) => {
                report.outcome = Outcome::Failed(error.to_string());
                return report;
            }
        };
        report.timings.speech = take.speech.duration();
        report.timings.vad = take.vad_time;
        if let Some(transcript) = &take.transcript {
            report.timings.model = Some(transcript.timings);
            report.timings.prompt_tokens = Some(transcript.prompt.tokens);
            report.timings.prompt_dropped = transcript.prompt.dropped;
        }
        let (text, complete) = match (take.decision, &take.transcript) {
            (Decision::Insert, Some(transcript)) => (&transcript.text, transcript.complete),
            (Decision::HeardNothing(reason), _) => {
                report.outcome = Outcome::HeardNothing(reason);
                return report;
            }
            (Decision::Insert, None) => return report,
        };

        let text = config
            .corrections
            .apply_and_count(text, &mut self.state.counts);
        // The silence gate's rule for a text without a word, applied again after the corrections.
        if text.chars().any(char::is_alphanumeric) {
            report.timings.ready = Some(ended_at.elapsed());
            self.chime.play(&config.played_sound_set(), Sound::Inserted);
            let options = InsertOptions {
                keep_text_on_clipboard: config.copy_to_clipboard,
                ..InsertOptions::default()
            };
            report.outcome = match self.inserter.insert(&text, &options, || pasted(&text)) {
                Ok(inserted) => Outcome::Inserted {
                    text: text.clone(),
                    inserted,
                    complete,
                },
                Err(error) => Outcome::NotInserted {
                    text: text.clone(),
                    error,
                    complete,
                },
            };
            self.state.history.push(Entry {
                text,
                unix_ms,
                microphone: report.microphone.clone(),
            });
        }
        self.state.counts.retain(&config.corrections);
        report.state_error = files::write_state(&self.state_file, &self.state).err();
        report.state = self.state.clone();
        report
    }

    /// Gives the history entry that ended at `unix_ms` with the text `before` the text `after`, and
    /// writes the state. `None` when no entry is both, as when a take pushed it out meanwhile.
    pub(crate) fn correct_history(
        &mut self,
        unix_ms: i64,
        before: &str,
        after: &str,
    ) -> Option<Corrected> {
        if !self.state.history.replace(unix_ms, before, after) {
            return None;
        }
        Some(Corrected {
            state: self.state.clone(),
            error: files::write_state(&self.state_file, &self.state).err(),
        })
    }
}

/// The state after a word in the history was corrected.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Corrected {
    pub(crate) state: State,
    /// Why it could not be saved, naming the file.
    pub(crate) error: Option<String>,
}

impl<T: Transcribe, I> Pipeline<T, I> {
    /// Transcribes a file's samples as a take, through the silence gate, with the configuration's language,
    /// Kenningar and known phrases; nothing is corrected, inserted or kept.
    pub(crate) fn transcribe(&mut self, samples: &[f32], config: &Config) -> Result<Take, String> {
        let prompt = config.vocabulary.prompt();
        let options = TakeOptions {
            language: config.language,
            prompt: &prompt,
            decoding: Decoding::Greedy,
        };
        self.transcriber
            .take(
                samples,
                wav::loudest_dbfs(samples),
                &options,
                &config.silence,
            )
            .map_err(|error| error.to_string())
    }
}

#[derive(Debug)]
pub(crate) enum WorkerEvent {
    Loaded {
        device: String,
        took: Duration,
    },
    LoadFailed(String),
    /// The take's text was pasted; its report follows once the previous clipboard is back.
    Pasted {
        take: u64,
        text: String,
    },
    Done(Box<Report>),
    HistoryCorrected(Corrected),
}

/// What the worker is asked to do, in the order it was asked.
enum Work {
    Take(Job),
    CorrectHistory {
        unix_ms: i64,
        before: String,
        after: String,
    },
    Transcribe {
        samples: Vec<f32>,
        config: Arc<Config>,
        answer: Sender<Result<Take, String>>,
    },
    Stop,
}

/// The thread that loads the model, then does the work handed to it one piece at a time.
pub(crate) struct Worker {
    work: Sender<Work>,
    /// The model's counter, once it has loaded.
    tokens: Arc<OnceLock<Counter>>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    /// Starts the thread, which reports on `events` when the model has loaded or could not, then once per
    /// take.
    pub(crate) fn spawn<T, I, L>(
        load: L,
        inserter: I,
        chime: Arc<dyn Chime>,
        state: State,
        state_file: PathBuf,
        events: Sender<WorkerEvent>,
    ) -> io::Result<Self>
    where
        T: Transcribe,
        I: Insert + Send + 'static,
        L: FnOnce() -> Result<T, String> + Send + 'static,
    {
        let (work, inbox) = mpsc::channel::<Work>();
        let tokens = Arc::new(OnceLock::new());
        let counter = Arc::clone(&tokens);
        let thread = thread::Builder::new()
            .name("skald-pipeline".into())
            .spawn(move || {
                // A send fails only once the one asking has stopped listening, and then no one needs to
                // know.
                let started = Instant::now();
                let transcriber = match load() {
                    Ok(transcriber) => transcriber,
                    Err(reason) => {
                        let _ = events.send(WorkerEvent::LoadFailed(reason));
                        return;
                    }
                };
                // Before the screen hears of the model, so the meter it then offers counts.
                let _ = counter.set(transcriber.token_counter());
                let _ = events.send(WorkerEvent::Loaded {
                    device: transcriber.device(),
                    took: started.elapsed(),
                });
                let mut pipeline = Pipeline::new(transcriber, inserter, chime, state, state_file);
                for work in inbox {
                    match work {
                        Work::Take(job) => {
                            let take = job.take;
                            let report = Box::new(pipeline.process(job, |text| {
                                let _ = events.send(WorkerEvent::Pasted {
                                    take,
                                    text: text.to_owned(),
                                });
                            }));
                            let _ = events.send(WorkerEvent::Done(report));
                        }
                        Work::CorrectHistory {
                            unix_ms,
                            before,
                            after,
                        } => {
                            if let Some(corrected) =
                                pipeline.correct_history(unix_ms, &before, &after)
                            {
                                let _ = events.send(WorkerEvent::HistoryCorrected(corrected));
                            }
                        }
                        Work::Transcribe {
                            samples,
                            config,
                            answer,
                        } => {
                            let _ = answer.send(pipeline.transcribe(&samples, &config));
                        }
                        Work::Stop => break,
                    }
                }
            })?;
        Ok(Self {
            work,
            tokens,
            thread: Some(thread),
        })
    }

    pub(crate) fn submit(&self, job: Job) {
        // Fails only when the model could not load, which ends Skald.
        let _ = self.work.send(Work::Take(job));
    }

    /// For the command line's and the settings window's questions, from any thread.
    pub(crate) fn handle(&self) -> WorkerHandle {
        WorkerHandle {
            work: self.work.clone(),
            tokens: Arc::clone(&self.tokens),
        }
    }

    /// Finishes the takes already handed over, then waits until the thread has dropped the model, which
    /// must happen before the process exits. A question asked after this gets no answer.
    pub(crate) fn finish(mut self) {
        self.join();
    }

    fn join(&mut self) {
        let _ = self.work.send(Work::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.join();
    }
}

/// Asks the worker what needs the model. A file to transcribe waits behind the work handed over before
/// it, a take being transcribed included; a count does not wait.
#[derive(Clone)]
pub(crate) struct WorkerHandle {
    work: Sender<Work>,
    tokens: Arc<OnceLock<Counter>>,
}

impl WorkerHandle {
    /// The tokens `text` takes for the model, at once; `None` while the model loads and once it is
    /// dropped.
    #[cfg(test)]
    pub(crate) fn count_tokens(&self, text: &str) -> Option<usize> {
        self.tokens.get()?.count(text)
    }

    /// The loaded model's counter, with the form it takes Kenningar in and its limit; `None` while the
    /// model loads.
    pub(crate) fn counter(&self) -> Option<Counter> {
        self.tokens.get().cloned()
    }

    /// Corrects a word in a history entry, after the work handed over before it; the worker reports the
    /// state that results.
    pub(crate) fn correct_history(&self, unix_ms: i64, before: String, after: String) {
        // Fails only once the worker has stopped, when there is no history left to correct.
        let _ = self.work.send(Work::CorrectHistory {
            unix_ms,
            before,
            after,
        });
    }

    pub(crate) fn transcribe(
        &self,
        samples: Vec<f32>,
        config: Arc<Config>,
    ) -> Result<Take, String> {
        let stopped = || "Talemodellen er ikke lastet.".to_owned();
        let (answer, answered) = mpsc::channel();
        self.work
            .send(Work::Transcribe {
                samples,
                config,
                answer,
            })
            .map_err(|_| stopped())?;
        answered.recv().map_err(|_| stopped())?
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::VecDeque;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    use skald_audio::{Ending, MicId, Microphone};
    use skald_core::config::{Language, SoundSet};
    use skald_core::corrections::Correction;
    use skald_core::vocabulary::Fitted;
    use skald_engine::{Speech, Transcript};

    use super::*;
    use crate::files::tests::Scratch;
    use crate::sounds::tests::Played;

    pub(crate) fn quiet() -> Arc<dyn Chime> {
        Arc::new(Played::default())
    }

    pub(crate) fn heard(text: &str) -> Take {
        Take {
            decision: Decision::Insert,
            speech: Speech::new(std::iter::once(0..16_000).collect()),
            vad_time: Duration::from_millis(9),
            transcript: Some(Transcript {
                text: text.to_owned(),
                complete: true,
                prompt: Fitted {
                    text: String::new(),
                    tokens: 12,
                    dropped: 0,
                },
                timings: skald_engine::Timings::default(),
            }),
        }
    }

    pub(crate) fn silent(reason: Reason) -> Take {
        Take {
            decision: Decision::HeardNothing(reason),
            speech: Speech::default(),
            vad_time: Duration::ZERO,
            transcript: None,
        }
    }

    #[derive(Default)]
    struct Seen {
        language: Option<Language>,
        prompt: Option<String>,
        loudest: Option<f32>,
    }

    pub(crate) struct FakeModel {
        takes: VecDeque<Result<Take, skald_engine::Error>>,
        seen: Arc<Mutex<Seen>>,
        dropped: Arc<AtomicBool>,
        form: Form,
    }

    impl FakeModel {
        pub(crate) fn new(
            takes: impl IntoIterator<Item = Result<Take, skald_engine::Error>>,
        ) -> Self {
            Self {
                takes: takes.into_iter().collect(),
                seen: Arc::default(),
                dropped: Arc::default(),
                form: Form::Sentence,
            }
        }

        /// A model given Kenningar as terms, as Bokfink is.
        pub(crate) fn taking_terms(mut self) -> Self {
            self.form = Form::Terms;
            self
        }
    }

    impl Transcribe for FakeModel {
        fn device(&self) -> String {
            "FAKE0".into()
        }

        /// A word a token, and nothing once the model is dropped, as the engine's tokenizer.
        fn token_counter(&self) -> Counter {
            let dropped = Arc::clone(&self.dropped);
            Counter::new(self.form, 223, move |text: &str| {
                (!dropped.load(Ordering::SeqCst)).then(|| text.split_whitespace().count())
            })
        }

        fn take(
            &mut self,
            _samples: &[f32],
            loudest_dbfs: f32,
            options: &TakeOptions,
            _silence: &Silence,
        ) -> Result<Take, skald_engine::Error> {
            let mut seen = self.seen.lock().unwrap();
            seen.language = Some(options.language);
            seen.prompt = Some(options.prompt.text());
            seen.loudest = Some(loudest_dbfs);
            self.takes.pop_front().expect("a take for each job")
        }
    }

    impl Drop for FakeModel {
        fn drop(&mut self) {
            self.dropped.store(true, Ordering::SeqCst);
        }
    }

    #[derive(Clone)]
    pub(crate) struct FakeInserter {
        result: Result<Inserted, InsertError>,
        calls: Arc<Mutex<Vec<(String, bool)>>>,
    }

    impl FakeInserter {
        pub(crate) fn answering(result: Result<Inserted, InsertError>) -> Self {
            Self {
                result,
                calls: Arc::default(),
            }
        }
    }

    impl Insert for FakeInserter {
        fn insert(
            &mut self,
            text: &str,
            options: &InsertOptions,
            pasted: impl FnOnce(),
        ) -> Result<Inserted, InsertError> {
            self.calls
                .lock()
                .unwrap()
                .push((text.to_owned(), options.keep_text_on_clipboard));
            if self.result.is_ok() {
                pasted();
            }
            self.result.clone()
        }
    }

    fn config() -> Config {
        let mut config = Config::default();
        config.vocabulary.sentence = "Vi merget pull-requesten.".into();
        config.vocabulary.add_word("PostgreSQL");
        config.corrections.add("mercha", "merget").unwrap();
        config
            .corrections
            .add("Post gres SQL", "PostgreSQL")
            .unwrap();
        config
    }

    fn job(config: Config) -> Job {
        Job {
            take: 7,
            recording: Recording {
                samples: vec![0.0; 32_000],
                levels: vec![-60.0, -18.5, -40.0],
                ending: Ending::Stopped,
                microphone: Microphone {
                    id: MicId::new("usb"),
                    name: "Shure MV7".into(),
                },
            },
            config: Arc::new(config),
            ended_at: Instant::now(),
            unix_ms: 1_795_800_000_000,
        }
    }

    #[test]
    fn speech_is_corrected_inserted_counted_and_kept_in_the_history() {
        let scratch = Scratch::new("pipeline-insert");
        let state_file = scratch.0.join("state.toml");
        let model = FakeModel::new([Ok(heard("Vi mercha Post gres SQL i går."))]);
        let seen = Arc::clone(&model.seen);
        let inserter = FakeInserter::answering(Ok(Inserted::PreviousRestored));
        let calls = Arc::clone(&inserter.calls);
        let mut pipeline = Pipeline::new(
            model,
            inserter,
            quiet(),
            State::default(),
            state_file.clone(),
        );

        let report = pipeline.process(job(config()), |_| {});

        assert_eq!(
            report.outcome,
            Outcome::Inserted {
                text: "Vi merget PostgreSQL i går.".into(),
                inserted: Inserted::PreviousRestored,
                complete: true,
            }
        );
        assert_eq!(report.take, 7);
        assert_eq!(report.microphone, "Shure MV7");
        assert_eq!(report.state_error, None);
        assert_eq!(
            report.state.history.latest().unwrap().text,
            "Vi merget PostgreSQL i går."
        );
        assert_eq!(report.timings.audio, Duration::from_secs(2));
        assert_eq!(report.timings.speech, Duration::from_secs(1));
        assert_eq!(report.timings.prompt_tokens, Some(12));
        assert!(report.timings.ready.is_some());
        assert_eq!(
            *calls.lock().unwrap(),
            [("Vi merget PostgreSQL i går.".to_owned(), false)]
        );
        let seen = seen.lock().unwrap();
        assert_eq!(seen.language, Some(Language::Bokmal));
        assert_eq!(
            seen.prompt.as_deref(),
            Some("Vi merget pull-requesten. PostgreSQL.")
        );
        assert_eq!(seen.loudest, Some(-18.5));

        let state = files::read_state(&state_file).unwrap();
        let latest = state.history.latest().unwrap();
        assert_eq!(latest.text, "Vi merget PostgreSQL i går.");
        assert_eq!(latest.unix_ms, 1_795_800_000_000);
        assert_eq!(latest.microphone, "Shure MV7");
        assert_eq!(state.counts.get("mercha"), 1);
        assert_eq!(state.counts.get("post gres sql"), 1);
    }

    #[test]
    fn only_a_text_pasted_is_reported_as_pasted_and_with_its_corrections() {
        let scratch = Scratch::new("pipeline-pasted");
        let model = FakeModel::new([
            Ok(heard("Vi mercha den.")),
            Ok(silent(Reason::TooLittleSpeech)),
            Err(skald_engine::Error::Transcribe {
                reason: "out of memory".into(),
            }),
        ]);
        let mut pipeline = Pipeline::new(
            model,
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
        );
        let mut pasted = Vec::new();
        for _ in 0..3 {
            pipeline.process(job(config()), |text| pasted.push(text.to_owned()));
        }
        assert_eq!(pasted, ["Vi merget den."]);

        let model = FakeModel::new([Ok(heard("Vi mercha den."))]);
        let mut refused = Pipeline::new(
            model,
            FakeInserter::answering(Err(InsertError::KeysHeld)),
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
        );
        let report = refused.process(job(config()), |_| panic!("nothing was pasted"));
        assert!(matches!(report.outcome, Outcome::NotInserted { .. }));
    }

    #[test]
    fn the_end_sound_plays_as_text_is_inserted_and_the_muted_one_for_nothing_heard() {
        let scratch = Scratch::new("pipeline-pop");
        let state_file = scratch.0.join("state.toml");
        let played = Played::default();
        let model = FakeModel::new([
            Ok(heard("Hei.")),
            Ok(silent(Reason::TooLittleSpeech)),
            Ok(heard("Hei igjen.")),
        ]);
        let inserter = FakeInserter::answering(Ok(Inserted::PreviousRestored));
        let mut pipeline = Pipeline::new(
            model,
            inserter,
            Arc::new(played.clone()),
            State::default(),
            state_file,
        );
        pipeline.process(job(config()), |_| {});
        pipeline.process(job(config()), |_| {});
        assert_eq!(
            played.sounds(),
            [
                (SoundSet::System, Sound::Inserted),
                (SoundSet::System, Sound::Nothing)
            ]
        );

        let mut smidd_jern = config();
        smidd_jern.set_sound_set(SoundSet::SmiddJern);
        pipeline.process(job(smidd_jern), |_| {});
        assert_eq!(played.sounds()[2], (SoundSet::SmiddJern, Sound::Inserted));
    }

    #[test]
    fn silence_inserts_nothing_and_leaves_the_state_alone() {
        let scratch = Scratch::new("pipeline-silence");
        let state_file = scratch.0.join("state.toml");
        for reason in [
            Reason::BelowSpeechLevel,
            Reason::TooLittleSpeech,
            Reason::NoWords,
            Reason::KnownPhrase,
        ] {
            let inserter = FakeInserter::answering(Ok(Inserted::PreviousRestored));
            let calls = Arc::clone(&inserter.calls);
            let model = FakeModel::new([Ok(silent(reason))]);
            let mut pipeline = Pipeline::new(
                model,
                inserter,
                quiet(),
                State::default(),
                state_file.clone(),
            );
            let report = pipeline.process(job(config()), |_| {});
            assert_eq!(report.outcome, Outcome::HeardNothing(reason));
            assert_eq!(report.microphone, "Shure MV7");
            assert!(calls.lock().unwrap().is_empty());
            assert!(!state_file.exists());
        }
    }

    #[test]
    fn copying_to_the_clipboard_follows_the_setting() {
        let scratch = Scratch::new("pipeline-copy");
        let inserter = FakeInserter::answering(Ok(Inserted::TextKept));
        let calls = Arc::clone(&inserter.calls);
        let model = FakeModel::new([Ok(heard("Hei."))]);
        let mut pipeline = Pipeline::new(
            model,
            inserter,
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
        );
        let mut config = config();
        config.copy_to_clipboard = true;
        pipeline.process(job(config), |_| {});
        assert_eq!(*calls.lock().unwrap(), [("Hei.".to_owned(), true)]);
    }

    #[test]
    fn a_failed_insertion_still_keeps_the_text_in_the_history() {
        let scratch = Scratch::new("pipeline-not-inserted");
        let state_file = scratch.0.join("state.toml");
        let model = FakeModel::new([Ok(heard("Vi mercha den."))]);
        let inserter = FakeInserter::answering(Err(InsertError::KeysHeld));
        let mut pipeline = Pipeline::new(
            model,
            inserter,
            quiet(),
            State::default(),
            state_file.clone(),
        );
        let report = pipeline.process(job(config()), |_| {});
        assert_eq!(
            report.outcome,
            Outcome::NotInserted {
                text: "Vi merget den.".into(),
                error: InsertError::KeysHeld,
                complete: true,
            }
        );
        assert_eq!(
            report.state.history.latest().unwrap().text,
            "Vi merget den.",
            "for «Siste tekster»"
        );
        let state = files::read_state(&state_file).unwrap();
        assert_eq!(state.history.latest().unwrap().text, "Vi merget den.");
    }

    #[test]
    fn corrections_that_leave_nothing_heard_nothing() {
        let scratch = Scratch::new("pipeline-emptied");
        let state_file = scratch.0.join("state.toml");
        let mut config = config();
        config.corrections.rules.push(Correction::new("øh", ""));
        let model = FakeModel::new([Ok(heard("Øh."))]);
        let inserter = FakeInserter::answering(Ok(Inserted::PreviousRestored));
        let calls = Arc::clone(&inserter.calls);
        let mut pipeline = Pipeline::new(
            model,
            inserter,
            quiet(),
            State::default(),
            state_file.clone(),
        );
        let report = pipeline.process(job(config), |_| {});
        assert_eq!(report.outcome, Outcome::HeardNothing(Reason::NoWords));
        assert!(calls.lock().unwrap().is_empty(), "«.» is not inserted");
        let state = files::read_state(&state_file).unwrap();
        assert!(state.history.latest().is_none());
        assert_eq!(state.counts.get("øh"), 1);
    }

    #[test]
    fn a_text_cut_short_by_the_model_says_so() {
        let scratch = Scratch::new("pipeline-incomplete");
        let mut take = heard("Hei, dette er");
        take.transcript.as_mut().unwrap().complete = false;
        let model = FakeModel::new([Ok(take)]);
        let inserter = FakeInserter::answering(Ok(Inserted::PreviousRestored));
        let mut pipeline = Pipeline::new(
            model,
            inserter,
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
        );
        let report = pipeline.process(job(config()), |_| {});
        assert!(matches!(
            report.outcome,
            Outcome::Inserted {
                complete: false,
                ..
            }
        ));
    }

    #[test]
    fn a_model_error_is_reported_and_the_next_take_goes_on() {
        let scratch = Scratch::new("pipeline-error");
        let model = FakeModel::new([
            Err(skald_engine::Error::Transcribe {
                reason: "out of memory".into(),
            }),
            Ok(heard("Hei.")),
        ]);
        let inserter = FakeInserter::answering(Ok(Inserted::PreviousRestored));
        let mut pipeline = Pipeline::new(
            model,
            inserter,
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
        );
        assert_eq!(
            pipeline.process(job(config()), |_| {}).outcome,
            Outcome::Failed("transcription failed: out of memory".into())
        );
        assert!(matches!(
            pipeline.process(job(config()), |_| {}).outcome,
            Outcome::Inserted { .. }
        ));
    }

    #[test]
    fn counts_of_rules_no_longer_in_the_configuration_are_dropped() {
        let scratch = Scratch::new("pipeline-retain");
        let state_file = scratch.0.join("state.toml");
        let model = FakeModel::new([Ok(heard("Vi mercha den.")), Ok(heard("Hei."))]);
        let inserter = FakeInserter::answering(Ok(Inserted::PreviousRestored));
        let mut pipeline = Pipeline::new(
            model,
            inserter,
            quiet(),
            State::default(),
            state_file.clone(),
        );
        pipeline.process(job(config()), |_| {});
        assert_eq!(
            files::read_state(&state_file).unwrap().counts.get("mercha"),
            1
        );

        let mut without = config();
        without.corrections.remove("mercha");
        pipeline.process(job(without), |_| {});
        let state = files::read_state(&state_file).unwrap();
        assert_eq!(state.counts.get("mercha"), 0);
        assert_eq!(state.history.entries().len(), 2);
    }

    #[test]
    fn a_state_file_that_cannot_be_written_is_reported() {
        let scratch = Scratch::new("pipeline-unwritable");
        let blocker = scratch.0.join("file");
        std::fs::write(&blocker, b"").unwrap();
        let model = FakeModel::new([Ok(heard("Hei."))]);
        let inserter = FakeInserter::answering(Ok(Inserted::PreviousRestored));
        let state_file = blocker.join("state.toml");
        let mut pipeline = Pipeline::new(
            model,
            inserter,
            quiet(),
            State::default(),
            state_file.clone(),
        );
        let report = pipeline.process(job(config()), |_| {});
        assert!(matches!(report.outcome, Outcome::Inserted { .. }));
        let error = report.state_error.unwrap();
        assert!(
            error.starts_with(&state_file.display().to_string()),
            "{error}"
        );
    }

    #[test]
    fn the_worker_finishes_its_jobs_and_drops_the_model_before_it_returns() {
        let scratch = Scratch::new("worker");
        let model = FakeModel::new([Ok(heard("Hei.")), Ok(silent(Reason::TooLittleSpeech))]);
        let dropped = Arc::clone(&model.dropped);
        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            move || Ok(model),
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
            events,
        )
        .unwrap();
        worker.submit(job(config()));
        worker.submit(job(config()));
        worker.finish();
        assert!(dropped.load(Ordering::SeqCst));

        let events: Vec<WorkerEvent> = received.try_iter().collect();
        assert!(matches!(&events[0], WorkerEvent::Loaded { device, .. } if device == "FAKE0"));
        assert!(matches!(
            &events[1],
            WorkerEvent::Pasted { take: 7, text } if text == "Hei."
        ));
        assert!(matches!(
            &events[2],
            WorkerEvent::Done(report) if matches!(report.outcome, Outcome::Inserted { .. })
        ));
        assert!(matches!(
            &events[3],
            WorkerEvent::Done(report)
                if report.outcome == Outcome::HeardNothing(Reason::TooLittleSpeech)
        ));
        assert_eq!(events.len(), 4);
    }

    #[test]
    fn the_worker_says_the_text_is_pasted_before_the_previous_clipboard_is_back() {
        let scratch = Scratch::new("worker-pasted");
        let (restore, restored) = mpsc::channel::<()>();
        let inserter = SlowRestore { restored };
        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            move || Ok(FakeModel::new([Ok(heard("Hei."))])),
            inserter,
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
            events,
        )
        .unwrap();
        worker.submit(job(config()));

        let within = Duration::from_secs(5);
        assert!(matches!(
            received.recv_timeout(within),
            Ok(WorkerEvent::Loaded { .. })
        ));
        assert!(matches!(
            received.recv_timeout(within),
            Ok(WorkerEvent::Pasted { take: 7, text }) if text == "Hei."
        ));
        assert!(received.try_recv().is_err(), "the take is not done yet");
        restore.send(()).unwrap();
        assert!(matches!(
            received.recv_timeout(within),
            Ok(WorkerEvent::Done(report)) if matches!(report.outcome, Outcome::Inserted { .. })
        ));
        worker.finish();
    }

    #[test]
    fn a_count_is_answered_at_once_while_a_take_waits_to_be_pasted() {
        let scratch = Scratch::new("worker-count-busy");
        let (restore, restored) = mpsc::channel::<()>();
        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            move || Ok(FakeModel::new([Ok(heard("Hei."))])),
            SlowRestore { restored },
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
            events,
        )
        .unwrap();
        let handle = worker.handle();
        worker.submit(job(config()));
        let within = Duration::from_secs(5);
        assert!(matches!(
            received.recv_timeout(within),
            Ok(WorkerEvent::Loaded { .. })
        ));
        assert!(matches!(
            received.recv_timeout(within),
            Ok(WorkerEvent::Pasted { .. })
        ));

        let (counted, count) = mpsc::channel();
        let asking = handle.clone();
        thread::spawn(move || {
            let _ = counted.send(asking.count_tokens("Vi merget den."));
        });
        assert_eq!(
            count.recv_timeout(within),
            Ok(Some(3)),
            "not behind the take"
        );

        restore.send(()).unwrap();
        worker.finish();
        assert_eq!(
            handle.count_tokens("Vi merget den."),
            None,
            "the model is gone"
        );
    }

    #[test]
    fn a_count_while_the_model_loads_is_none_at_once() {
        let scratch = Scratch::new("worker-count-loading");
        let (load, loading) = mpsc::channel::<()>();
        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            move || {
                let _ = loading.recv();
                Ok(FakeModel::new([]))
            },
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
            events,
        )
        .unwrap();
        let handle = worker.handle();
        assert_eq!(handle.count_tokens("Vi merget den."), None);
        assert!(handle.counter().is_none());
        load.send(()).unwrap();
        assert!(matches!(
            received.recv_timeout(Duration::from_secs(5)),
            Ok(WorkerEvent::Loaded { .. })
        ));
        assert_eq!(handle.count_tokens("Vi merget den."), Some(3));
        let counter = handle.counter().unwrap();
        assert_eq!((counter.form, counter.limit), (Form::Sentence, 223));
        worker.finish();
    }

    /// Pastes at once and puts the previous clipboard back when the test says so.
    struct SlowRestore {
        restored: mpsc::Receiver<()>,
    }

    impl Insert for SlowRestore {
        fn insert(
            &mut self,
            _text: &str,
            _options: &InsertOptions,
            pasted: impl FnOnce(),
        ) -> Result<Inserted, InsertError> {
            pasted();
            let _ = self.restored.recv();
            Ok(Inserted::PreviousRestored)
        }
    }

    #[test]
    fn the_worker_answers_the_command_line_between_takes() {
        let scratch = Scratch::new("worker-questions");
        let model = FakeModel::new([Ok(heard("Hei.")), Ok(silent(Reason::TooLittleSpeech))]);
        let seen = Arc::clone(&model.seen);
        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            move || Ok(model),
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
            events,
        )
        .unwrap();
        let handle = worker.handle();
        assert!(matches!(
            received.recv_timeout(Duration::from_secs(5)),
            Ok(WorkerEvent::Loaded { .. })
        ));
        let config = config();
        assert_eq!(
            handle.count_tokens(&config.vocabulary.prompt().text()),
            Some(4)
        );

        let mut nynorsk = config.clone();
        nynorsk.language = Language::Nynorsk;
        let take = handle
            .transcribe(vec![0.5; 1600], Arc::new(nynorsk))
            .unwrap();
        assert_eq!(take.text(), Some("Hei."));
        assert_eq!(seen.lock().unwrap().language, Some(Language::Nynorsk));
        assert!(!scratch.0.join("state.toml").exists(), "nothing is kept");

        worker.submit(job(config.clone()));
        worker.finish();
        assert_eq!(handle.count_tokens("Vi merget den."), None);
        assert!(handle.transcribe(Vec::new(), Arc::new(config)).is_err());
    }

    #[test]
    fn a_model_that_will_not_load_is_reported() {
        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            || Err::<FakeModel, _>("could not load /m.bin: file not found".to_owned()),
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            PathBuf::from("/nonexistent/state.toml"),
            events,
        )
        .unwrap();
        worker.submit(job(config()));
        worker.finish();
        let events: Vec<WorkerEvent> = received.try_iter().collect();
        assert!(matches!(
            &events[..],
            [WorkerEvent::LoadFailed(reason)] if reason.contains("file not found")
        ));
    }

    #[test]
    fn a_word_corrected_in_the_history_is_kept_and_reported_after_the_takes_before_it() {
        let scratch = Scratch::new("worker-correct");
        let state_file = scratch.0.join("state.toml");
        let model = FakeModel::new([Ok(heard("Vi mercha den."))]);
        let (events, received) = mpsc::channel();
        let mut without_rule = config();
        without_rule.corrections.remove("mercha");
        let worker = Worker::spawn(
            move || Ok(model),
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            state_file.clone(),
            events,
        )
        .unwrap();
        let handle = worker.handle();
        worker.submit(job(without_rule));
        handle.correct_history(
            1_795_800_000_000,
            "Vi mercha den.".into(),
            "Vi merget den.".into(),
        );
        // An entry that is not there, by its time or its text, changes nothing.
        handle.correct_history(1, "Vi mercha den.".into(), "x".into());
        handle.correct_history(1_795_800_000_000, "Vi mercha den.".into(), "x".into());
        worker.finish();

        let events: Vec<WorkerEvent> = received.try_iter().collect();
        assert_eq!(events.len(), 4, "{events:?}");
        let WorkerEvent::HistoryCorrected(corrected) = &events[3] else {
            panic!("{events:?}");
        };
        assert_eq!(corrected.error, None);
        assert_eq!(
            corrected.state.history.latest().unwrap().text,
            "Vi merget den."
        );
        assert_eq!(
            files::read_state(&state_file).unwrap(),
            corrected.state,
            "written"
        );
    }
}
