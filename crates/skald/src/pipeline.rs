//! What happens to a recording once the take has ended: the silence gate and the model, the corrections,
//! the insertion and the history. It runs on a thread of its own, which holds the model, so the keys stay live
//! while the model works and takes are inserted in the order they were made.
//! Another model is loaded on the same thread, in its turn among the takes, once the one before is dropped.
//! The model leaves memory when it is asked to, or once it has gone unused for as long as the configuration
//! says, and is loaded again for the next take or file (D-111).
//! A file to transcribe for the command line is done on the same thread, between takes, as is a word
//! corrected in the history, which the thread keeps, a new number of texts to keep, and clearing it. The token meter's counts need only the model's
//! tokenizer, which answers from any thread at once, even while a take is transcribed or waits to be pasted.

use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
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
    /// The commands waiting for the take's text, which then goes to them and is not inserted.
    pub(crate) answer_to: Vec<AnswerTo>,
}

/// A command waiting for a take's text.
pub(crate) type AnswerTo = Sender<Answer>;

/// What a take gives the commands waiting for its text.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Answer {
    /// The model's text, before corrections.
    Heard(String),
    HeardNothing(Reason),
    /// Why the model failed on the take.
    Failed(String),
    /// Another key threw the take away, or the keys could no longer be trusted.
    Cancelled,
    NoMicrophone,
    /// The named microphone could not be opened.
    MicrophoneNotOpened(String),
}

/// Gives `answer` to each command waiting, and forgets them.
pub(crate) fn tell(answer_to: &mut Vec<AnswerTo>, answer: &Answer) {
    for waiting in answer_to.drain(..) {
        // Fails only when the command stopped waiting, and then no one needs the answer.
        let _ = waiting.send(answer.clone());
    }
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
    /// The text went to the commands waiting for it, and was not inserted.
    Answered {
        text: String,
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
    /// Segments the model wrote after the speech, taken out of the text.
    pub(crate) dropped_segments: usize,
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
    /// The model; `None` while it is out of memory (D-111), or another takes its place.
    transcriber: Option<T>,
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
            transcriber: Some(transcriber),
            inserter,
            chime,
            state,
            state_file,
        }
    }

    /// Transcribes and inserts one take. A take with text updates the history and the correction counts
    /// and writes them to the state file, even when the insertion failed, so the text is not lost; with
    /// no texts kept, a text not inserted stays in the history in memory until the next one (D-79). A take
    /// with commands waiting for its text gives it to them instead of inserting it, and leaves the
    /// clipboard alone; the history keeps it as it keeps a text inserted.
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

    /// A take the model could not be loaded for: it ends as one the model failed on.
    fn failed(&self, mut job: Job, reason: String) -> Report {
        tell(&mut job.answer_to, &Answer::Failed(reason.clone()));
        Report {
            outcome: Outcome::Failed(reason),
            ..self.report(&job)
        }
    }

    /// The report of a take nothing is known of yet but its recording.
    fn report(&self, job: &Job) -> Report {
        Report {
            take: job.take,
            microphone: job.recording.microphone.name.clone(),
            outcome: Outcome::HeardNothing(Reason::NoWords),
            timings: Timings {
                audio: job.recording.duration(),
                ..Timings::default()
            },
            state_error: None,
            state: self.state.clone(),
        }
    }

    fn transcribe_and_insert(&mut self, job: Job, pasted: impl FnOnce(&str)) -> Report {
        let mut report = self.report(&job);
        let Some(transcriber) = &mut self.transcriber else {
            return self.failed(job, NOT_LOADED.to_owned());
        };
        let Job {
            take: _,
            recording,
            config,
            ended_at,
            unix_ms,
            mut answer_to,
        } = job;

        let prompt = config.vocabulary.prompt();
        let options = TakeOptions {
            language: config.language,
            prompt: &prompt,
            decoding: Decoding::Greedy,
        };
        let take = match transcriber.take(
            &recording.samples,
            recording.loudest_dbfs(),
            &options,
            &config.silence,
        ) {
            Ok(take) => take,
            Err(error) => {
                tell(&mut answer_to, &Answer::Failed(error.to_string()));
                report.outcome = Outcome::Failed(error.to_string());
                return report;
            }
        };
        report.timings.speech = take.speech.duration();
        report.timings.vad = take.vad_time;
        if let Some(transcript) = &take.transcript {
            report.timings.model = Some(transcript.timings);
            report.timings.prompt_tokens = Some(transcript.prompt.tokens);
            report.timings.dropped_segments = transcript.dropped.len();
            report.timings.prompt_dropped = transcript.prompt.dropped;
        }
        let (text, complete) = match (take.decision, &take.transcript) {
            (Decision::Insert, Some(transcript)) => (&transcript.text, transcript.complete),
            (Decision::HeardNothing(reason), _) => {
                tell(&mut answer_to, &Answer::HeardNothing(reason));
                report.outcome = Outcome::HeardNothing(reason);
                return report;
            }
            (Decision::Insert, None) => {
                tell(&mut answer_to, &Answer::HeardNothing(Reason::NoWords));
                return report;
            }
        };

        let model_text = text.clone();
        let text = config
            .corrections
            .apply_and_count(text, &mut self.state.counts);
        // The silence gate's rule for a text without a word, applied again after the corrections.
        if text.chars().any(char::is_alphanumeric) {
            report.timings.ready = Some(ended_at.elapsed());
            self.chime.play(&config.played_sound_set(), Sound::Inserted);
            // A text given to the commands waiting has arrived where it was going, as one inserted has.
            let arrived = if answer_to.is_empty() {
                let options = InsertOptions {
                    keep_text_on_clipboard: config.copy_to_clipboard,
                    ..InsertOptions::default()
                };
                Some(self.inserter.insert(&text, &options, || pasted(&text)))
            } else {
                tell(&mut answer_to, &Answer::Heard(model_text));
                None
            };
            self.state.history.push(
                Entry {
                    text: text.clone(),
                    unix_ms,
                    microphone: report.microphone.clone(),
                },
                arrived.as_ref().is_none_or(Result::is_ok),
            );
            report.outcome = match arrived {
                None => Outcome::Answered { text, complete },
                Some(Ok(inserted)) => Outcome::Inserted {
                    text,
                    inserted,
                    complete,
                },
                Some(Err(error)) => Outcome::NotInserted {
                    text,
                    error,
                    complete,
                },
            };
        } else {
            tell(&mut answer_to, &Answer::HeardNothing(Reason::NoWords));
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
    ) -> Option<Saved> {
        if !self.state.history.replace(unix_ms, before, after) {
            return None;
        }
        Some(self.save())
    }

    /// Keeps `size` texts from now on, letting the oldest go at once, and writes the state when that
    /// changed what is kept. `None` when nothing changed.
    pub(crate) fn keep_history(&mut self, size: u32) -> Option<Saved> {
        self.state.history.keep(size).then(|| self.save())
    }

    /// Lets every text in the history go and writes the state; returns how many went.
    pub(crate) fn clear_history(&mut self) -> (usize, Saved) {
        let cleared = self.state.history.clear();
        (cleared, self.save())
    }

    fn save(&self) -> Saved {
        Saved {
            state: self.state.clone(),
            error: files::write_state(&self.state_file, &self.state).err(),
        }
    }
}

/// The state after the history changed between takes, as written.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Saved {
    pub(crate) state: State,
    /// Why it could not be saved, naming the file.
    pub(crate) error: Option<String>,
}

/// Why nothing is transcribed while the model is out of memory; the pipeline's thread loads it first, so
/// nobody is told unless that went wrong.
const NOT_LOADED: &str = "Talemodellen er ikke lastet.";

impl<T, I> Pipeline<T, I> {
    /// Drops the model, freeing what it holds, and keeps the insertion, the sounds and the history.
    fn unload(&mut self) {
        self.transcriber = None;
    }

    fn load(&mut self, transcriber: T) {
        self.transcriber = Some(transcriber);
    }

    fn is_loaded(&self) -> bool {
        self.transcriber.is_some()
    }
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
            .as_mut()
            .ok_or_else(|| NOT_LOADED.to_owned())?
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
    /// The worker drops the model `from` and loads `model` in its place; work handed over after it waits.
    Switching {
        model: String,
        from: String,
    },
    Loaded {
        /// What the model was asked for by, as the loader takes it.
        model: String,
        device: String,
        took: Duration,
    },
    LoadFailed {
        model: String,
        reason: String,
        /// The model loaded before, which the worker loads again in its place and reports as loaded; `None`
        /// when there is none to go back to, and the worker stops.
        previous: Option<String>,
    },
    /// The model left memory: asked for, or `unused` for as long as the configuration says (D-111). The next
    /// take loads it again.
    Freed {
        model: String,
        unused: bool,
    },
    /// The model that left memory is loaded again, for a take or because it was asked for; work handed over
    /// after waits for it.
    Reloading(String),
    /// The model that left memory would not load again. The next take tries once more.
    NotReloaded {
        model: String,
        reason: String,
    },
    /// The take's text was pasted; its report follows once the previous clipboard is back.
    Pasted {
        take: u64,
        text: String,
    },
    Done(Box<Report>),
    /// A word in it was corrected, it keeps fewer texts, or it was cleared.
    HistoryChanged(Saved),
}

/// What the worker is asked to do, in the order it was asked.
enum Work {
    Take(Job),
    /// Another model, by what the loader takes.
    Load(String),
    /// The model leaves memory.
    Free(Option<Sender<()>>),
    /// A take is on its way, or the user wants the model in memory: it is loaded if it is not, and counts as
    /// used now. Answered with why it would not load, if it would not.
    Wake(Option<Sender<Result<(), String>>>),
    /// How long the model stays in memory unused; `None` for as long as Skald runs.
    FreeAfter(Option<Duration>),
    CorrectHistory {
        unix_ms: i64,
        before: String,
        after: String,
    },
    /// The number of texts the configuration keeps.
    KeepHistory(u32),
    /// Answered with how many texts went once the state is written, or why it could not be.
    ClearHistory(Option<Sender<Result<usize, String>>>),
    Transcribe {
        samples: Vec<f32>,
        config: Arc<Config>,
        answer: Sender<Result<Take, String>>,
    },
    Stop,
}

/// The loaded model's counter, which any thread reads at once; empty while a model loads and while it is out of
/// memory.
#[derive(Default)]
pub(crate) struct CounterCell(RwLock<Option<Counter>>);

impl CounterCell {
    pub(crate) fn get(&self) -> Option<Counter> {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn set(&self, counter: Option<Counter>) {
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = counter;
    }
}

/// The thread that loads the model, then does the work handed to it one piece at a time.
pub(crate) struct Worker {
    work: Sender<Work>,
    tokens: Arc<CounterCell>,
    asked: Arc<Mutex<String>>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    /// Starts the thread, which loads `model` with `load` and reports on `events` when it has loaded or
    /// could not, then once per take, and again for each model it is asked to load in its place.
    pub(crate) fn spawn<T, I, L>(
        model: String,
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
        L: FnMut(&str) -> Result<T, String> + Send + 'static,
    {
        let (work, inbox) = mpsc::channel::<Work>();
        let tokens = Arc::new(CounterCell::default());
        let counter = Arc::clone(&tokens);
        let asked = Arc::new(Mutex::new(model.clone()));
        let answered = Arc::clone(&asked);
        let thread = thread::Builder::new()
            .name("skald-pipeline".into())
            .spawn(move || {
                let mut models = Models {
                    load,
                    loaded: model,
                    asked: answered,
                    counter,
                    events,
                };
                let transcriber = match models.load_reporting(None) {
                    Ok(transcriber) => transcriber,
                    Err(reason) => {
                        models.tell(WorkerEvent::LoadFailed {
                            model: models.loaded.clone(),
                            reason,
                            previous: None,
                        });
                        return;
                    }
                };
                let pipeline = Pipeline::new(transcriber, inserter, chime, state, state_file);
                work_through(&inbox, pipeline, &mut models);
            })?;
        Ok(Self {
            work,
            tokens,
            asked,
            thread: Some(thread),
        })
    }

    pub(crate) fn submit(&self, job: Job) {
        // Fails only when the model could not load, which ends Skald.
        let _ = self.work.send(Work::Take(job));
    }

    /// Keeps `size` texts from now on, after the work handed over before; the worker reports the state
    /// when that changed what is kept.
    pub(crate) fn keep_history(&self, size: u32) {
        // Fails only once the worker has stopped, when there is no history left to keep.
        let _ = self.work.send(Work::KeepHistory(size));
    }

    /// See [`WorkerHandle::load`].
    pub(crate) fn load(&self, model: &str) -> bool {
        ask_to_load(&self.work, &self.asked, model)
    }

    /// A take has started, so the model is loaded while the user speaks if it has left memory, and counts as
    /// used (D-111). The worker reports it with [`WorkerEvent::Reloading`], then as it reports the first model.
    pub(crate) fn wake(&self) {
        // Fails only when the model could not load, which ends Skald.
        let _ = self.work.send(Work::Wake(None));
    }

    /// Frees the model's memory once it has gone unused for `after`, counted from its last use; `None` keeps it
    /// there. The worker reports it with [`WorkerEvent::Freed`].
    pub(crate) fn free_after(&self, after: Option<Duration>) {
        let _ = self.work.send(Work::FreeAfter(after));
    }

    /// For the command line's and the settings window's questions, from any thread.
    pub(crate) fn handle(&self) -> WorkerHandle {
        WorkerHandle {
            work: self.work.clone(),
            tokens: Arc::clone(&self.tokens),
            asked: Arc::clone(&self.asked),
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

fn ask_to_load(work: &Sender<Work>, asked: &Mutex<String>, model: &str) -> bool {
    let mut asked = asked.lock().unwrap_or_else(PoisonError::into_inner);
    if *asked == model {
        return false;
    }
    model.clone_into(&mut asked);
    // Fails only when the model could not load, which ends Skald.
    let _ = work.send(Work::Load(model.to_owned()));
    true
}

/// Does the work handed over, in its turn, until it is told to stop or the work's last sender is gone. Between
/// two pieces of work the model leaves memory once it has gone unused for as long as was last asked.
fn work_through<T: Transcribe, I: Insert, L: FnMut(&str) -> Result<T, String>>(
    inbox: &Receiver<Work>,
    mut pipeline: Pipeline<T, I>,
    models: &mut Models<L>,
) {
    let mut free_after: Option<Duration> = None;
    let mut last_used = Instant::now();
    loop {
        let work = match free_after.filter(|_| pipeline.is_loaded()) {
            Some(after) => match inbox.recv_timeout(after.saturating_sub(last_used.elapsed())) {
                Ok(work) => work,
                Err(RecvTimeoutError::Timeout) => {
                    models.free(&mut pipeline, true);
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => return,
            },
            None => match inbox.recv() {
                Ok(work) => work,
                Err(_) => return,
            },
        };
        // An answer fails only once the one asking has stopped listening, and then no one needs to know.
        match work {
            Work::Load(model) => {
                if !models.switch(&mut pipeline, model) {
                    return;
                }
                last_used = Instant::now();
            }
            Work::Free(answer) => {
                models.free(&mut pipeline, false);
                if let Some(answer) = answer {
                    let _ = answer.send(());
                }
            }
            Work::Wake(answer) => {
                let woken = models.wake(&mut pipeline);
                last_used = Instant::now();
                if let Some(answer) = answer {
                    let _ = answer.send(woken);
                }
            }
            Work::FreeAfter(after) => free_after = after,
            Work::Take(job) => {
                let take = job.take;
                let report = Box::new(match models.wake(&mut pipeline) {
                    Ok(()) => pipeline.process(job, |text| {
                        models.tell(WorkerEvent::Pasted {
                            take,
                            text: text.to_owned(),
                        });
                    }),
                    Err(reason) => pipeline.failed(job, reason),
                });
                last_used = Instant::now();
                models.tell(WorkerEvent::Done(report));
            }
            Work::CorrectHistory {
                unix_ms,
                before,
                after,
            } => {
                if let Some(saved) = pipeline.correct_history(unix_ms, &before, &after) {
                    models.tell(WorkerEvent::HistoryChanged(saved));
                }
            }
            Work::KeepHistory(size) => {
                if let Some(saved) = pipeline.keep_history(size) {
                    models.tell(WorkerEvent::HistoryChanged(saved));
                }
            }
            Work::ClearHistory(answer) => {
                let (cleared, saved) = pipeline.clear_history();
                let answered = match &saved.error {
                    Some(reason) => Err(reason.clone()),
                    None => Ok(cleared),
                };
                models.tell(WorkerEvent::HistoryChanged(saved));
                if let Some(answer) = answer {
                    let _ = answer.send(answered);
                }
            }
            Work::Transcribe {
                samples,
                config,
                answer,
            } => {
                let heard = models
                    .wake(&mut pipeline)
                    .and_then(|()| pipeline.transcribe(&samples, &config));
                last_used = Instant::now();
                let _ = answer.send(heard);
            }
            Work::Stop => return,
        }
    }
}

/// The pipeline's thread's side of the models: which one it has, how it loads one, and whom it tells.
struct Models<L> {
    load: L,
    /// The model loaded, or the one to load again while it is out of memory.
    loaded: String,
    /// See [`WorkerHandle::asked`].
    asked: Arc<Mutex<String>>,
    counter: Arc<CounterCell>,
    events: Sender<WorkerEvent>,
}

impl<L> Models<L> {
    fn tell(&self, event: WorkerEvent) {
        // A send fails only once the one asking has stopped listening, and then no one needs to know.
        let _ = self.events.send(event);
    }

    /// Drops the model and says so; nothing while it is out of memory already.
    fn free<T, I>(&self, pipeline: &mut Pipeline<T, I>, unused: bool) {
        if !pipeline.is_loaded() {
            return;
        }
        self.counter.set(None);
        pipeline.unload();
        self.tell(WorkerEvent::Freed {
            model: self.loaded.clone(),
            unused,
        });
    }

    /// Loads the model again if it has left memory, saying so; why it would not load, if it would not.
    fn wake<T: Transcribe, I>(&mut self, pipeline: &mut Pipeline<T, I>) -> Result<(), String>
    where
        L: FnMut(&str) -> Result<T, String>,
    {
        if pipeline.is_loaded() {
            return Ok(());
        }
        self.tell(WorkerEvent::Reloading(self.loaded.clone()));
        match self.load_reporting(None) {
            Ok(transcriber) => {
                pipeline.load(transcriber);
                Ok(())
            }
            Err(reason) => {
                self.tell(WorkerEvent::NotReloaded {
                    model: self.loaded.clone(),
                    reason: reason.clone(),
                });
                Err(reason)
            }
        }
    }

    /// Drops the pipeline's model and loads `model` in its place, or the one before again when `model` will not
    /// load, saying so; false when neither loads.
    fn switch<T: Transcribe, I>(&mut self, pipeline: &mut Pipeline<T, I>, model: String) -> bool
    where
        L: FnMut(&str) -> Result<T, String>,
    {
        self.tell(WorkerEvent::Switching {
            model: model.clone(),
            from: self.loaded.clone(),
        });
        // The model in use goes first, so the two are never in memory together.
        self.counter.set(None);
        pipeline.unload();
        let reason = match self.load_reporting(Some(&model)) {
            Ok(transcriber) => {
                self.loaded = model;
                pipeline.load(transcriber);
                return true;
            }
            Err(reason) => reason,
        };
        // Back to the model before, which counts as asked for before anyone hears, so asking for it again on
        // the news loads nothing twice.
        self.loaded
            .clone_into(&mut self.asked.lock().unwrap_or_else(PoisonError::into_inner));
        self.tell(WorkerEvent::LoadFailed {
            model,
            reason,
            previous: Some(self.loaded.clone()),
        });
        match self.load_reporting(None) {
            Ok(transcriber) => {
                pipeline.load(transcriber);
                true
            }
            Err(reason) => {
                self.tell(WorkerEvent::LoadFailed {
                    model: self.loaded.clone(),
                    reason,
                    previous: None,
                });
                false
            }
        }
    }

    /// Loads `model`, or the one it has, and on success says so with its counter in place first, so the screen
    /// that hears of the model can count with it.
    fn load_reporting<T: Transcribe>(&mut self, model: Option<&str>) -> Result<T, String>
    where
        L: FnMut(&str) -> Result<T, String>,
    {
        let model = model.unwrap_or(&self.loaded);
        let started = Instant::now();
        let transcriber = (self.load)(model)?;
        self.counter.set(Some(transcriber.token_counter()));
        let loaded = WorkerEvent::Loaded {
            model: model.to_owned(),
            device: transcriber.device(),
            took: started.elapsed(),
        };
        self.tell(loaded);
        Ok(transcriber)
    }
}

/// Why a question to the worker got no answer.
const STOPPING: &str = "Skald holder på å avslutte.";

/// Asks the worker what needs the model. A file to transcribe waits behind the work handed over before
/// it, a take being transcribed included; a count does not wait.
#[derive(Clone)]
pub(crate) struct WorkerHandle {
    work: Sender<Work>,
    tokens: Arc<CounterCell>,
    /// The model last asked for, loaded or waiting its turn.
    asked: Arc<Mutex<String>>,
}

impl WorkerHandle {
    /// The tokens `text` takes for the model, at once; `None` while a model loads and once it is
    /// dropped.
    #[cfg(test)]
    pub(crate) fn count_tokens(&self, text: &str) -> Option<usize> {
        self.tokens.get()?.count(text)
    }

    /// The loaded model's counter, with the form it takes Kenningar in and its limit; `None` while the
    /// model loads.
    pub(crate) fn counter(&self) -> Option<Counter> {
        self.tokens.get()
    }

    /// Loads another model in place of the one in use, after the work handed over before; work handed
    /// over after waits for it. Nothing is asked when `model` is the one last asked for, so whoever learns
    /// of a new model first may ask; returns whether this asked. The worker reports the switch with
    /// [`WorkerEvent::Switching`], then as it reports the first model.
    pub(crate) fn load(&self, model: &str) -> bool {
        ask_to_load(&self.work, &self.asked, model)
    }

    /// Frees the model's memory after the work handed over before, without waiting; the next take loads the
    /// model again (D-111).
    pub(crate) fn free(&self) {
        // Fails only once the worker has stopped, when there is no model left to free.
        let _ = self.work.send(Work::Free(None));
    }

    /// Loads the model again if it has left memory, without waiting.
    pub(crate) fn wake(&self) {
        let _ = self.work.send(Work::Wake(None));
    }

    /// [`WorkerHandle::free`], and waits until the memory is free.
    pub(crate) fn free_and_wait(&self) -> Result<(), String> {
        let (answer, answered) = mpsc::channel();
        self.work
            .send(Work::Free(Some(answer)))
            .map_err(|_| STOPPING.to_owned())?;
        answered.recv().map_err(|_| STOPPING.to_owned())
    }

    /// [`WorkerHandle::wake`], and waits until the model is loaded, or says why it would not load.
    pub(crate) fn wake_and_wait(&self) -> Result<(), String> {
        let (answer, answered) = mpsc::channel();
        self.work
            .send(Work::Wake(Some(answer)))
            .map_err(|_| STOPPING.to_owned())?;
        answered.recv().map_err(|_| STOPPING.to_owned())?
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

    /// Clears the history after the work handed over before, without waiting; the worker reports the
    /// state that results.
    pub(crate) fn clear_history(&self) {
        let _ = self.work.send(Work::ClearHistory(None));
    }

    /// Clears the history after the work handed over before, a take being transcribed included, and
    /// waits until the state is written; how many texts went, or why the file could not be written.
    pub(crate) fn clear_history_and_wait(&self) -> Result<usize, String> {
        let stopped = || STOPPING.to_owned();
        let (answer, answered) = mpsc::channel();
        self.work
            .send(Work::ClearHistory(Some(answer)))
            .map_err(|_| stopped())?;
        answered.recv().map_err(|_| stopped())?
    }

    pub(crate) fn transcribe(
        &self,
        samples: Vec<f32>,
        config: Arc<Config>,
    ) -> Result<Take, String> {
        let stopped = || NOT_LOADED.to_owned();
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
                segments: Vec::new(),
                dropped: Vec::new(),
                windows: Vec::new(),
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

    /// A loader that gives `model` the first time and fails after.
    pub(crate) fn once<T>(model: T) -> impl FnMut(&str) -> Result<T, String> {
        let mut model = Some(model);
        move |_| model.take().ok_or_else(|| "loaded once already".to_owned())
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

    /// A take with the default settings that ended at `unix_ms`.
    pub(crate) fn job_at(unix_ms: i64) -> Job {
        Job {
            unix_ms,
            ..job(Config::default())
        }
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
            answer_to: Vec::new(),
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
    fn a_take_with_commands_waiting_gives_them_the_text_and_inserts_nothing() {
        let scratch = Scratch::new("pipeline-answer");
        let model = FakeModel::new([
            Ok(heard("Vi mercha Post gres SQL i går.")),
            Ok(silent(Reason::TooLittleSpeech)),
            Err(skald_engine::Error::Transcribe {
                reason: "out of memory".into(),
            }),
        ]);
        let inserter = FakeInserter::answering(Ok(Inserted::PreviousRestored));
        let calls = Arc::clone(&inserter.calls);
        let played = Played::default();
        let mut pipeline = Pipeline::new(
            model,
            inserter,
            Arc::new(played.clone()),
            State::default(),
            scratch.0.join("state.toml"),
        );
        let waited_for = |config: Config| {
            let (answer_to, answered) = mpsc::channel();
            let mut job = job(config);
            job.answer_to = vec![answer_to];
            (job, answered)
        };

        // The command that started the take and the one that stopped it both wait.
        let (mut first, started) = waited_for(config());
        let (stop, stopped) = mpsc::channel();
        first.answer_to.push(stop);
        let report = pipeline.process(first, |_| panic!("nothing is pasted"));
        assert_eq!(
            report.outcome,
            Outcome::Answered {
                text: "Vi merget PostgreSQL i går.".into(),
                complete: true,
            }
        );
        for answered in [started, stopped] {
            assert_eq!(
                answered.try_recv(),
                Ok(Answer::Heard("Vi mercha Post gres SQL i går.".into()))
            );
        }
        assert!(
            calls.lock().unwrap().is_empty(),
            "neither inserted nor on the clipboard"
        );
        assert_eq!(
            report.state.history.latest().unwrap().text,
            "Vi merget PostgreSQL i går."
        );
        assert_eq!(report.state.counts.get("mercha"), 1);
        assert_eq!(played.sounds(), [(SoundSet::System, Sound::Inserted)]);

        let (silence, answered) = waited_for(config());
        pipeline.process(silence, |_| {});
        assert_eq!(
            answered.try_recv(),
            Ok(Answer::HeardNothing(Reason::TooLittleSpeech))
        );
        let (failing, answered) = waited_for(config());
        pipeline.process(failing, |_| {});
        assert!(matches!(answered.try_recv(), Ok(Answer::Failed(_))));
    }

    #[test]
    fn a_text_given_back_is_kept_as_an_inserted_one_is_so_not_with_none_kept() {
        let scratch = Scratch::new("pipeline-answer-none-kept");
        let mut pipeline = Pipeline::new(
            FakeModel::new([Ok(heard("Vi mercha den."))]),
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
        );
        pipeline.keep_history(0);
        let (answer_to, answered) = mpsc::channel();
        let mut job = job(config());
        job.answer_to = vec![answer_to];
        let report = pipeline.process(job, |_| {});
        assert_eq!(
            answered.try_recv(),
            Ok(Answer::Heard("Vi mercha den.".into()))
        );
        assert!(report.state.history.entries().is_empty());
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
    fn with_no_texts_kept_only_a_text_not_inserted_stays_and_only_in_memory() {
        let scratch = Scratch::new("pipeline-keep-none");
        let state_file = scratch.0.join("state.toml");
        let model = FakeModel::new([
            Ok(heard("Vi mercha den.")),
            Ok(heard("Hei.")),
            Ok(heard("Hallo.")),
        ]);
        let inserter = FakeInserter::answering(Err(InsertError::KeysHeld));
        let mut state = State::default();
        state.history.keep(0);
        let mut pipeline = Pipeline::new(model, inserter, quiet(), state, state_file.clone());

        let report = pipeline.process(job(config()), |_| {});
        assert!(matches!(report.outcome, Outcome::NotInserted { .. }));
        assert_eq!(
            report.state.history.latest().unwrap().text,
            "Vi merget den.",
            "in «Siste tekster», as the overlay says"
        );
        let written = files::read_state(&state_file).unwrap();
        assert!(written.history.entries().is_empty(), "never on disk");
        assert_eq!(written.counts.get("mercha"), 1, "the counts are written");

        let report = pipeline.process(job(config()), |_| {});
        assert_eq!(
            report.state.history.entries().len(),
            1,
            "the next text takes its place"
        );
        assert_eq!(report.state.history.latest().unwrap().text, "Hei.");

        pipeline.inserter.result = Ok(Inserted::PreviousRestored);
        let report = pipeline.process(job(config()), |_| {});
        assert!(matches!(report.outcome, Outcome::Inserted { .. }));
        assert!(report.state.history.entries().is_empty());
        assert!(
            files::read_state(&state_file)
                .unwrap()
                .history
                .entries()
                .is_empty()
        );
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
            "fake".into(),
            once(model),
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
            "fake".into(),
            |_: &str| Ok(FakeModel::new([Ok(heard("Hei."))])),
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
            "fake".into(),
            |_: &str| Ok(FakeModel::new([Ok(heard("Hei."))])),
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
            "fake".into(),
            move |_: &str| {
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
            "fake".into(),
            once(model),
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
            "fake".into(),
            |_: &str| Err::<FakeModel, _>("could not load /m.bin: file not found".to_owned()),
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
            [WorkerEvent::LoadFailed { model, reason, previous: None }]
                if model == "fake" && reason.contains("file not found")
        ));
    }

    /// The text of each take the worker reported pasted, and the models it reported loaded or failing, in
    /// order.
    fn told(events: &[WorkerEvent]) -> Vec<String> {
        events
            .iter()
            .filter_map(|event| match event {
                WorkerEvent::Switching { model, from } => Some(format!("{from} to {model}")),
                WorkerEvent::Loaded { model, .. } => Some(format!("loaded {model}")),
                WorkerEvent::LoadFailed {
                    model,
                    reason,
                    previous,
                } => Some(format!("{model} failed ({reason}), back to {previous:?}")),
                WorkerEvent::Freed { model, unused } => Some(if *unused {
                    format!("{model} unused, freed")
                } else {
                    format!("{model} freed")
                }),
                WorkerEvent::Reloading(model) => Some(format!("{model} again")),
                WorkerEvent::NotReloaded { model, reason } => {
                    Some(format!("{model} not again ({reason})"))
                }
                WorkerEvent::Pasted { text, .. } => Some(text.clone()),
                WorkerEvent::Done(_) | WorkerEvent::HistoryChanged(_) => None,
            })
            .collect()
    }

    #[test]
    fn another_model_loads_in_its_turn_once_the_one_in_use_is_dropped() {
        let scratch = Scratch::new("worker-switch");
        let first = FakeModel::new([Ok(heard("Fra den første."))]);
        let first_dropped = Arc::clone(&first.dropped);
        let mut first = Some(first);
        let loads = Arc::new(Mutex::new(Vec::new()));
        let asked = Arc::clone(&loads);
        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            "first".into(),
            move |model: &str| {
                asked
                    .lock()
                    .unwrap()
                    .push((model.to_owned(), first_dropped.load(Ordering::SeqCst)));
                match model {
                    "first" => first.take().ok_or_else(|| "loaded once already".to_owned()),
                    _ => Ok(FakeModel::new([Ok(heard("Fra den andre."))])),
                }
            },
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
            events,
        )
        .unwrap();
        let handle = worker.handle();
        worker.submit(job(config()));
        assert!(!handle.load("first"), "loaded already");
        assert!(handle.load("second"));
        assert!(!worker.load("second"), "asked already");
        worker.submit(job(config()));
        worker.finish();

        assert_eq!(
            *loads.lock().unwrap(),
            [("first".to_owned(), false), ("second".to_owned(), true)],
            "the first model was dropped before the second loaded"
        );
        let events: Vec<WorkerEvent> = received.try_iter().collect();
        assert_eq!(
            told(&events),
            [
                "loaded first",
                "Fra den første.",
                "first to second",
                "loaded second",
                "Fra den andre."
            ]
        );
        assert_eq!(handle.count_tokens("Vi merget den."), None, "all dropped");
    }

    /// A worker on «whisper» whose loader gives a model that hears «Hei.» once each time it loads, until
    /// `fails` says it may not, and where it reports.
    fn reloading(
        scratch: &Scratch,
        fails: &Arc<AtomicBool>,
    ) -> (Worker, mpsc::Receiver<WorkerEvent>) {
        let fails = Arc::clone(fails);
        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            "whisper".into(),
            move |_: &str| {
                if fails.load(Ordering::SeqCst) {
                    return Err("out of memory".to_owned());
                }
                Ok(FakeModel::new([Ok(heard("Hei."))]))
            },
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
            events,
        )
        .unwrap();
        (worker, received)
    }

    #[test]
    fn a_freed_model_is_loaded_again_for_the_next_take_once() {
        let scratch = Scratch::new("worker-free");
        let (worker, received) = reloading(&scratch, &Arc::default());
        let handle = worker.handle();
        handle.free_and_wait().unwrap();
        assert!(handle.counter().is_none(), "nothing counts without a model");
        handle.free();
        worker.wake();
        worker.wake();
        worker.submit(job(config()));
        handle.free();
        handle.wake_and_wait().unwrap();
        assert!(handle.counter().is_some());
        worker.finish();
        let events: Vec<WorkerEvent> = received.try_iter().collect();
        assert_eq!(
            told(&events),
            [
                "loaded whisper",
                "whisper freed",
                "whisper again",
                "loaded whisper",
                "Hei.",
                "whisper freed",
                "whisper again",
                "loaded whisper",
            ],
            "freed once however often it is asked, and loaded once for the take that woke it"
        );
        assert!(handle.free_and_wait().is_err(), "the worker has stopped");
    }

    #[test]
    fn a_file_to_transcribe_loads_a_freed_model_too() {
        let scratch = Scratch::new("worker-free-transcribe");
        let (worker, _received) = reloading(&scratch, &Arc::default());
        let handle = worker.handle();
        handle.free();
        let take = handle.transcribe(vec![0.0; 16_000], Arc::new(config()));
        assert_eq!(take.unwrap().transcript.unwrap().text, "Hei.");
        worker.finish();
    }

    #[test]
    fn a_model_unused_for_long_enough_leaves_memory_by_itself_and_one_kept_does_not() {
        let scratch = Scratch::new("worker-unused");
        let (worker, received) = reloading(&scratch, &Arc::default());
        let next = || told(&[received.recv_timeout(Duration::from_secs(5)).unwrap()]).concat();
        assert_eq!(next(), "loaded whisper");
        worker.free_after(Some(Duration::from_millis(20)));
        assert_eq!(next(), "whisper unused, freed");
        worker.free_after(None);
        worker.wake();
        assert_eq!(next(), "whisper again");
        assert_eq!(next(), "loaded whisper");
        assert!(
            received.recv_timeout(Duration::from_millis(80)).is_err(),
            "«Aldri» keeps it"
        );
        worker.free_after(Some(Duration::from_millis(1)));
        assert_eq!(
            next(),
            "whisper unused, freed",
            "the time counts from its last use, not from the change"
        );
        worker.finish();
    }

    #[test]
    fn a_take_whose_model_will_not_load_again_fails_and_the_next_one_tries_once_more() {
        let scratch = Scratch::new("worker-not-reloaded");
        let fails = Arc::new(AtomicBool::new(false));
        let (worker, received) = reloading(&scratch, &fails);
        let handle = worker.handle();
        handle.free_and_wait().unwrap();
        fails.store(true, Ordering::SeqCst);
        worker.submit(job(config()));
        assert_eq!(handle.wake_and_wait(), Err("out of memory".to_owned()));
        fails.store(false, Ordering::SeqCst);
        worker.submit(job(config()));
        worker.finish();
        let events: Vec<WorkerEvent> = received.try_iter().collect();
        assert_eq!(
            told(&events),
            [
                "loaded whisper",
                "whisper freed",
                "whisper again",
                "whisper not again (out of memory)",
                "whisper again",
                "whisper not again (out of memory)",
                "whisper again",
                "loaded whisper",
                "Hei.",
            ]
        );
        let outcomes: Vec<&Outcome> = events
            .iter()
            .filter_map(|event| match event {
                WorkerEvent::Done(report) => Some(&report.outcome),
                _ => None,
            })
            .collect();
        assert_eq!(outcomes[0], &Outcome::Failed("out of memory".into()));
        assert!(matches!(outcomes[1], Outcome::Inserted { .. }));
    }

    #[test]
    fn another_model_chosen_while_the_one_before_is_freed_loads_at_once() {
        let scratch = Scratch::new("worker-free-switch");
        let (worker, received) = reloading(&scratch, &Arc::default());
        let handle = worker.handle();
        handle.free_and_wait().unwrap();
        assert!(!handle.load("whisper"), "still the one asked for");
        assert!(handle.load("bokfink"));
        worker.finish();
        let events: Vec<WorkerEvent> = received.try_iter().collect();
        assert_eq!(
            told(&events),
            [
                "loaded whisper",
                "whisper freed",
                "whisper to bokfink",
                "loaded bokfink",
            ]
        );
    }

    #[test]
    fn a_model_that_will_not_load_in_place_of_another_brings_the_other_back() {
        let scratch = Scratch::new("worker-switch-fails");
        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            "whisper".into(),
            |model: &str| match model {
                "whisper" => Ok(FakeModel::new([Ok(heard("Hei."))])),
                _ => Err(format!("{model} is broken")),
            },
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            scratch.0.join("state.toml"),
            events,
        )
        .unwrap();
        let handle = worker.handle();
        assert!(worker.load("bokfink"));
        worker.submit(job(config()));
        let mut seen = Vec::new();
        while seen.len() < 6 {
            seen.push(received.recv_timeout(Duration::from_secs(5)).unwrap());
        }
        assert_eq!(
            told(&seen),
            [
                "loaded whisper",
                "whisper to bokfink",
                "bokfink failed (bokfink is broken), back to Some(\"whisper\")",
                "loaded whisper",
                "Hei."
            ]
        );
        assert_eq!(handle.count_tokens("Vi merget den."), Some(3));
        assert!(
            !handle.load("whisper"),
            "the model gone back to counts as asked for"
        );
        worker.finish();
    }

    #[test]
    fn when_neither_model_loads_the_worker_stops() {
        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            "whisper".into(),
            once(FakeModel::new([])),
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            PathBuf::from("/nonexistent/state.toml"),
            events,
        )
        .unwrap();
        worker.load("bokfink");
        worker.submit(job(config()));
        worker.finish();
        let events: Vec<WorkerEvent> = received.try_iter().collect();
        assert_eq!(
            told(&events),
            [
                "loaded whisper",
                "whisper to bokfink",
                "bokfink failed (loaded once already), back to Some(\"whisper\")",
                "whisper failed (loaded once already), back to None"
            ]
        );
    }

    #[test]
    fn lowering_the_number_kept_and_clearing_take_their_turn_after_the_takes_before() {
        let scratch = Scratch::new("worker-keep-clear");
        let state_file = scratch.0.join("state.toml");
        let model = FakeModel::new([
            Ok(heard("En.")),
            Ok(heard("To.")),
            Ok(heard("Tre.")),
            Ok(heard("Fire.")),
        ]);
        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            "fake".into(),
            once(model),
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            state_file.clone(),
            events,
        )
        .unwrap();
        let handle = worker.handle();
        for _ in 0..3 {
            worker.submit(job(config()));
        }
        worker.keep_history(3);
        worker.keep_history(0);
        worker.keep_history(0);
        worker.keep_history(5);
        worker.submit(job(config()));
        assert_eq!(handle.clear_history_and_wait(), Ok(1));
        assert_eq!(handle.clear_history_and_wait(), Ok(0));
        worker.finish();

        let changed: Vec<usize> = received
            .try_iter()
            .filter_map(|event| match event {
                WorkerEvent::HistoryChanged(saved) => {
                    assert_eq!(saved.error, None);
                    Some(saved.state.history.entries().len())
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            changed,
            [0, 0, 0],
            "three kept are not lowered by 3; none lets them go at once; none again and 5 change \
             nothing; each clear reports"
        );
        assert!(
            files::read_state(&state_file)
                .unwrap()
                .history
                .entries()
                .is_empty()
        );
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
            "fake".into(),
            once(model),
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
        let WorkerEvent::HistoryChanged(corrected) = &events[3] else {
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
