//! What the command line asks of Skald (skald-control, D-28): [`LocalMachine`], the machine itself while
//! Skald is not running, and [`Control`], the running Skald's answers on its socket. Both give the same
//! microphones and models, transcribe a file the same way and ask GitHub with the same request, so a
//! command answers alike either way.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use skald_audio::Connected;
use skald_control::protocol::{TakeKind, Tokens, VersionCheck};
use skald_control::{
    Error, ErrorCode, Machine, Microphones, Model, Skald, TakeCommand, Took, Transcribed,
};
use skald_core::Config;
use skald_core::corrections::Counts;
use skald_core::history::History;
use skald_core::paths::Paths;
use skald_core::silence_gate::Decision;
use skald_core::state::State;
use skald_core::vocabulary::Prompt;
use skald_engine::{Decoding, Engine, Take, TakeOptions};
use skald_input::{PressRefused, Remote, RemoteAnswer, Taking};
use skald_models::{MODELS, Status};

use crate::dictation::microphone_order;
use crate::files;
use crate::models::ModelFiles;
use crate::pipeline::{Answer, AnswerTo, WorkerHandle, route_engine_logs};
use crate::say::{Exit, Line, capture_reason};
use crate::wav;

/// This machine, for the command line while Skald is not running. It writes nothing to standard output,
/// which carries the command's answer, and for `skald mcp` its protocol; what it has to say goes to
/// standard error.
pub(crate) struct LocalMachine {
    paths: Paths,
}

impl LocalMachine {
    pub(crate) fn new(paths: Paths) -> Self {
        Self { paths }
    }
}

impl Machine for LocalMachine {
    fn microphones(&self, config: &Config) -> Result<Microphones, Error> {
        microphones(config)
    }

    /// Asked by hand while no Skald runs: the same request, and nothing downloaded.
    fn check_for_new_version(&self) -> Result<VersionCheck, Error> {
        crate::check::here()
    }

    fn models(&self) -> Result<Vec<Model>, Error> {
        Ok(models(&self.paths))
    }

    /// Loads the model in this process for the one file, and drops it before returning, as the engine
    /// requires before the process exits.
    fn transcribe(&self, config: &Config, wav: &Path) -> Result<Transcribed, Error> {
        let files = ModelFiles::locate(&self.paths, &config.model, None, None).map_err(stopped)?;
        files
            .check(|| eprintln!("{}", Line::CheckingModel))
            .map_err(stopped)?;
        let samples = wav::read(wav).map_err(|message| Error::new(ErrorCode::Invalid, message))?;
        route_engine_logs();
        let mut engine = Engine::load(&files.model, &files.vad)
            .map_err(|error| stopped(Exit::ModelLoad(error.to_string())))?;
        if computes_on_vulkan() && !skald_engine::gpu_available() {
            eprintln!("{}", Line::NoVulkan);
        }
        let prompt = config.vocabulary.prompt();
        let options = TakeOptions {
            language: config.language,
            prompt: &prompt,
            decoding: Decoding::Greedy,
        };
        let take = engine.take(
            &samples,
            wav::loudest_dbfs(&samples),
            &options,
            &config.silence,
        );
        drop(engine);
        take.map(transcribed)
            .map_err(|error| failed(error.to_string()))
    }
}

/// Whether this system's GPU is reached through Vulkan, so a machine without a Vulkan driver computes on the
/// CPU and is told so; a Mac has Metal.
pub(crate) fn computes_on_vulkan() -> bool {
    cfg!(any(windows, target_os = "linux"))
}

/// The settings in use. The loop puts each configuration it reads here; the socket reads them, and tells
/// the loop when it has written the file, so the change applies at once.
#[derive(Debug)]
pub(crate) struct Settings {
    config: Mutex<Arc<Config>>,
    written: AtomicBool,
}

impl Settings {
    pub(crate) fn new(config: Arc<Config>) -> Self {
        Self {
            config: Mutex::new(config),
            written: AtomicBool::new(false),
        }
    }

    pub(crate) fn current(&self) -> Arc<Config> {
        Arc::clone(&self.config.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub(crate) fn set(&self, config: Arc<Config>) {
        *self.config.lock().unwrap_or_else(PoisonError::into_inner) = config;
    }

    /// Whether the socket wrote the configuration file since last asked.
    pub(crate) fn take_written(&self) -> bool {
        self.written.swap(false, Ordering::AcqRel)
    }
}

/// Where the socket sends a version check for the app to make as «Se etter ny versjon nå» does, and the
/// answer comes back on (D-105).
pub(crate) type CheckReply = mpsc::Sender<Result<VersionCheck, Error>>;

/// Hands a version check to the app; false when the app is gone.
type AskApp = Box<dyn Fn(CheckReply) -> bool + Send>;

/// Asks the app to show its window; false when the app is gone.
type ShowApp = Box<dyn Fn() -> bool + Send>;

/// How long a version check through the app may take: GitHub's own timeout, with room for a check already
/// under way, inside the command line's wait for an answer.
const CHECK_WITHIN: Duration = Duration::from_secs(25);

/// The running Skald as the command line sees it over the socket.
pub(crate) struct Control {
    paths: Paths,
    settings: Arc<Settings>,
    worker: WorkerHandle,
    /// The configuration's model is the one loaded, rather than a file given on the command line.
    follows_model: bool,
    /// Held from reading the configuration file to writing it, so two commands at once do not lose each
    /// other's change.
    writing: Mutex<()>,
    waiting: Waiting,
    /// The app with its menu bar item, which makes a version check as its button does, so Om and the menu
    /// show what it finds. `None` in `skald --terminal`, where the socket asks GitHub itself.
    checks: Mutex<Option<AskApp>>,
    /// The app, which shows its window when Skald is started again (D-106). `None` in `skald --terminal`,
    /// which has no window to show.
    shows: Mutex<Option<ShowApp>>,
}

/// As long as the command line waits for the answer.
const TEXT_WITHIN: Duration = Duration::from_secs(600);

/// The commands waiting for a take's text, by the tag their press was given, until the loop takes each
/// with the event its press made.
#[derive(Debug, Default)]
struct Waiting {
    next: AtomicU64,
    commands: Mutex<HashMap<u64, AnswerTo>>,
}

impl Waiting {
    fn add(&self) -> (u64, Receiver<Answer>) {
        let tag = self.next.fetch_add(1, Ordering::Relaxed);
        let (answer_to, answered) = mpsc::channel();
        self.commands().insert(tag, answer_to);
        (tag, answered)
    }

    fn take(&self, tag: u64) -> Option<AnswerTo> {
        self.commands().remove(&tag)
    }

    fn commands(&self) -> std::sync::MutexGuard<'_, HashMap<u64, AnswerTo>> {
        self.commands.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Control {
    pub(crate) fn new(
        paths: Paths,
        settings: Arc<Settings>,
        worker: WorkerHandle,
        follows_model: bool,
    ) -> Self {
        Self {
            paths,
            settings,
            worker,
            follows_model,
            writing: Mutex::new(()),
            waiting: Waiting::default(),
            checks: Mutex::new(None),
            shows: Mutex::new(None),
        }
    }

    /// Once given, a second start of Skald has the app show its window through it (D-106).
    pub(crate) fn show_through(&self, show: impl Fn() -> bool + Send + 'static) {
        *self.shows.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(show));
    }

    /// From now on a version check goes to the app through `ask`, which sends the reply on once the app
    /// has the answer (D-105).
    pub(crate) fn check_through(&self, ask: impl Fn(CheckReply) -> bool + Send + 'static) {
        *self.checks.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(ask));
    }

    /// The command waiting for the take the event tagged `tag` starts or stops.
    pub(crate) fn waiting_for(&self, tag: u64) -> Option<AnswerTo> {
        self.waiting.take(tag)
    }

    /// The loop has stopped, so no take will answer the commands still waiting; letting them go tells
    /// them so.
    pub(crate) fn stop_waiting(&self) {
        self.waiting.commands().clear();
    }

    /// [`Skald::take`] through `press`, which stands for the hold-key listener.
    fn take_with(
        &self,
        command: TakeCommand,
        print: bool,
        press: impl FnOnce(Remote, Option<u64>) -> Result<RemoteAnswer, PressRefused>,
    ) -> Result<Took, Error> {
        let remote = remote(command);
        if !print {
            let answer = press(remote, None).map_err(refused)?;
            return Ok(took(answer, None));
        }
        let (tag, answered) = self.waiting.add();
        let answer = press(remote, Some(tag)).map_err(refused);
        match answer {
            Ok(answer) if answer.changed => {
                let heard = answered.recv_timeout(TEXT_WITHIN);
                self.waiting.take(tag);
                let heard = heard.map_err(|_| failed("Opptaket ga ingen tekst.".to_owned()))?;
                Ok(took(answer, Some(heard_or_why_not(heard)?)))
            }
            // No take started or stopped, so none will answer.
            answer => {
                self.waiting.take(tag);
                answer.map(|answer| took(answer, None))
            }
        }
    }

    fn state(&self) -> Result<State, Error> {
        let path = self.paths.state_file();
        files::read_state(&path).map_err(|reason| {
            Error::new(
                ErrorCode::Unreadable,
                format!("Kan ikke lese {}: {reason}", path.display()),
            )
        })
    }
}

impl Skald for Control {
    fn config(&self) -> Result<Config, Error> {
        Ok((*self.settings.current()).clone())
    }

    /// Changes the file as it is now, not the settings last read from it, so an edit not yet picked up is
    /// kept, and a file broken by an edit in progress is left alone.
    fn change_config(
        &self,
        change: &mut dyn FnMut(&mut Config) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let path = self.paths.config_file();
        let before = files::read_config(&path)
            .map_err(|error| Error::new(ErrorCode::Unreadable, error.to_string()))?;
        let mut config = before.clone();
        change(&mut config)?;
        if config != before {
            files::write_config(&path, &config).map_err(|reason| {
                Error::new(ErrorCode::Io, format!("Kan ikke skrive til {reason}"))
            })?;
            // Asked before the change is answered, so a file sent to transcribe next waits for the model.
            if self.follows_model
                && config.model != before.model
                && crate::models::waits(&config.model, &self.paths.models_dir()).is_none()
            {
                self.worker.load(&config.model);
            }
            self.settings.set(Arc::new(config));
            self.settings.written.store(true, Ordering::Release);
        }
        Ok(())
    }

    fn history(&self) -> Result<History, Error> {
        Ok(self.state()?.history)
    }

    /// The pipeline's thread keeps the history, so it clears it, after the take it may be busy with.
    fn clear_history(&self) -> Result<usize, Error> {
        self.worker
            .clear_history_and_wait()
            .map_err(|reason| Error::new(ErrorCode::Io, format!("Kan ikke skrive til {reason}")))
    }

    fn correction_counts(&self) -> Result<Counts, Error> {
        Ok(self.state()?.counts)
    }

    /// Counts the prompt in the form the loaded model is given it, against that model's limit.
    fn prompt_tokens(&self, prompt: &Prompt) -> Option<Tokens> {
        let counter = self.worker.counter()?;
        let used = counter.count(&prompt.in_form(counter.form).text())?;
        Some(Tokens {
            used,
            limit: counter.limit,
        })
    }

    fn microphones(&self) -> Result<Microphones, Error> {
        microphones(&self.settings.current())
    }

    fn models(&self) -> Result<Vec<Model>, Error> {
        Ok(models(&self.paths))
    }

    fn free_model(&self) -> Result<(), Error> {
        self.worker.free_and_wait().map_err(failed)
    }

    fn load_model(&self) -> Result<(), Error> {
        self.worker.wake_and_wait().map_err(failed)
    }

    fn transcribe(&self, wav: &Path) -> Result<Transcribed, Error> {
        let samples = wav::read(wav).map_err(|message| Error::new(ErrorCode::Invalid, message))?;
        self.worker
            .transcribe(samples, self.settings.current())
            .map(transcribed)
            .map_err(failed)
    }

    /// The hold-key listener carries the command out beside the keys, so the two never fight over a take.
    fn take(&self, command: TakeCommand, print: bool) -> Result<Took, Error> {
        self.take_with(command, print, skald_input::remote)
    }

    /// The app checks as «Se etter ny versjon nå» does; without it, the socket asks GitHub itself.
    fn check_for_new_version(&self) -> Result<VersionCheck, Error> {
        let (reply, answer) = mpsc::channel();
        let asked = self
            .checks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_some_and(|ask| ask(reply));
        if !asked {
            return crate::check::here();
        }
        answer
            .recv_timeout(CHECK_WITHIN)
            .unwrap_or_else(|_| Err(crate::check::no_answer("Skald got no answer in time")))
    }

    /// The app shows its window on its own thread; `skald --terminal` has none.
    fn show(&self) -> Result<(), Error> {
        let shown = self
            .shows
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_some_and(|show| show());
        if shown {
            Ok(())
        } else {
            Err(Error::new(
                ErrorCode::NotRunning,
                "Skald kjører i terminalen, uten vinduer.",
            ))
        }
    }
}

fn remote(command: TakeCommand) -> Remote {
    match command {
        TakeCommand::Start => Remote::Start,
        TakeCommand::Stop => Remote::Stop,
        TakeCommand::Toggle => Remote::Toggle,
    }
}

fn took(answer: RemoteAnswer, heard: Option<Transcribed>) -> Took {
    Took {
        take: match answer.taking {
            Taking::Idle => TakeKind::None,
            Taking::Held => TakeKind::Held,
            Taking::HandsFree => TakeKind::HandsFree,
        },
        changed: answer.changed,
        heard,
    }
}

/// What a take heard, or why it gave no text, for the command line.
fn heard_or_why_not(answer: Answer) -> Result<Transcribed, Error> {
    match answer {
        Answer::Heard(text) => Ok(Transcribed::Text(text)),
        Answer::HeardNothing(reason) => Ok(Transcribed::HeardNothing(reason)),
        Answer::Failed(reason) => Err(failed(format!("Transkriberingen feilet: {reason}"))),
        Answer::Cancelled => Err(failed("Opptaket ble avbrutt.".to_owned())),
        Answer::NoMicrophone => Err(failed("Ingen mikrofon er koblet til.".to_owned())),
        Answer::MicrophoneNotOpened(microphone) => {
            Err(failed(format!("{microphone} kunne ikke åpnes.")))
        }
    }
}

/// Why a take asked for reached no listener, for the command line.
fn refused(refused: PressRefused) -> Error {
    match refused {
        PressRefused::NotListening => {
            Error::new(ErrorCode::Failed, "Skald lytter ikke etter tasten nå.")
        }
    }
}

/// The microphones connected now, and the one a take would use with the configuration's order and pin.
fn microphones(config: &Config) -> Result<Microphones, Error> {
    let connected = skald_audio::connected_microphones().map_err(|error| {
        failed(format!(
            "Får ikke lest mikrofonene: {}.",
            capture_reason(&error)
        ))
    })?;
    Ok(microphones_in(&connected, config))
}

fn microphones_in(connected: &Connected, config: &Config) -> Microphones {
    Microphones {
        connected: connected
            .microphones
            .iter()
            .map(|microphone| microphone.name.clone())
            .collect(),
        active: skald_audio::choose(&microphone_order(config), connected)
            .map(|microphone| microphone.name.clone()),
    }
}

/// The registry's models, a file of the pinned size counting as downloaded: Skald checks one put there by
/// hand before it uses it.
fn models(paths: &Paths) -> Vec<Model> {
    let dir = paths.models_dir();
    MODELS
        .iter()
        .map(|model| Model {
            id: model.id.to_owned(),
            name: model.name.to_owned(),
            beta: model.beta,
            downloaded: matches!(model.status(&dir), Some(Status::Ready | Status::Unchecked)),
        })
        .collect()
}

fn transcribed(take: Take) -> Transcribed {
    match (take.decision, take.transcript) {
        (Decision::HeardNothing(reason), _) => Transcribed::HeardNothing(reason),
        (Decision::Insert, transcript) => {
            Transcribed::Text(transcript.map(|t| t.text).unwrap_or_default())
        }
    }
}

fn failed(message: String) -> Error {
    Error::new(ErrorCode::Failed, message)
}

/// A reason Skald would not start, as the command line's error.
fn stopped(exit: Exit) -> Error {
    let code = match exit {
        Exit::UnknownModel(_) | Exit::ModelMissing { .. } | Exit::VadMissing { .. } => {
            ErrorCode::NotFound
        }
        _ => ErrorCode::Failed,
    };
    Error::new(code, exit.to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::mpsc;

    use skald_audio::{MicId, Microphone};
    use skald_core::config::Language;
    use skald_core::history::Entry;
    use skald_core::silence_gate::Reason;

    use super::*;
    use crate::files::tests::Scratch;
    use crate::pipeline::Worker;
    use crate::pipeline::tests::{FakeInserter, FakeModel, heard, once, quiet, silent};
    use skald_input::Inserted;

    struct Running {
        control: Control,
        settings: Arc<Settings>,
        worker: Worker,
        paths: Paths,
        _scratch: Scratch,
    }

    /// A running Skald whose model has loaded, so its counts answer.
    fn running(name: &str, takes: Vec<Take>) -> Running {
        running_model(name, FakeModel::new(takes.into_iter().map(Ok)))
    }

    fn running_model(name: &str, model: FakeModel) -> Running {
        let scratch = Scratch::new(name);
        let paths = Paths::in_one_folder(&scratch.0);
        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            "fake".into(),
            once(model),
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            paths.state_file(),
            events,
        )
        .unwrap();
        assert!(matches!(
            received.recv_timeout(std::time::Duration::from_secs(5)),
            Ok(crate::pipeline::WorkerEvent::Loaded { .. })
        ));
        let settings = Arc::new(Settings::new(Arc::new(Config::default())));
        let control = Control::new(paths.clone(), Arc::clone(&settings), worker.handle(), true);
        Running {
            control,
            settings,
            worker,
            paths,
            _scratch: scratch,
        }
    }

    #[test]
    fn a_version_check_goes_to_the_app_and_answers_with_what_it_found() {
        let run = running("version-check", Vec::new());
        let asked = Arc::new(AtomicU64::new(0));
        let counting = Arc::clone(&asked);
        run.control.check_through(move |reply| {
            counting.fetch_add(1, Ordering::SeqCst);
            // The app answers on its own thread once GitHub has.
            std::thread::spawn(move || {
                let _ = reply.send(Ok(VersionCheck {
                    version: "0.1.0".into(),
                    newer: None,
                }));
            });
            true
        });
        assert_eq!(
            run.control.check_for_new_version().unwrap(),
            VersionCheck {
                version: "0.1.0".into(),
                newer: None,
            }
        );
        run.control.check_through(|reply| {
            let _ = reply.send(Err(crate::check::no_answer("GitHub answered HTTP 403")));
            true
        });
        assert_eq!(
            run.control.check_for_new_version().unwrap_err().message,
            "Fikk ikke svar fra GitHub. Prøv igjen senere. (GitHub answered HTTP 403)"
        );
        assert_eq!(asked.load(Ordering::SeqCst), 1);
        run.worker.finish();
    }

    fn add_word(word: &'static str) -> impl FnMut(&mut Config) -> Result<(), Error> {
        move |config| {
            config.vocabulary.add_word(word);
            Ok(())
        }
    }

    #[test]
    fn a_change_writes_the_file_once_and_tells_the_loop() {
        let run = running("control-change", Vec::new());
        let path = run.paths.config_file();
        run.control.change_config(&mut add_word("merget")).unwrap();
        let written = fs::read_to_string(&path).unwrap();
        assert!(written.contains("merget"), "{written}");
        assert_eq!(run.settings.current().vocabulary.words, ["merget"]);
        assert!(run.settings.take_written());
        assert!(!run.settings.take_written(), "said once");
        assert_eq!(run.control.config().unwrap().vocabulary.words, ["merget"]);

        // The same change again changes nothing, so the file is not written.
        fs::write(&path, format!("# a comment\n{written}")).unwrap();
        run.control.change_config(&mut add_word("merget")).unwrap();
        assert!(
            fs::read_to_string(&path)
                .unwrap()
                .starts_with("# a comment")
        );
        assert!(!run.settings.take_written());
    }

    #[test]
    fn a_change_starts_from_the_file_and_leaves_a_broken_one_alone() {
        let run = running("control-file", Vec::new());
        let path = run.paths.config_file();
        fs::write(&path, "language = \"nynorsk\"\n").unwrap();
        run.control.change_config(&mut add_word("Skald")).unwrap();
        let config = run.settings.current();
        assert_eq!(
            config.language,
            Language::Nynorsk,
            "the edit not yet read is kept"
        );
        assert_eq!(config.vocabulary.words, ["Skald"]);

        fs::write(&path, "language = \"svensk\"\n").unwrap();
        let error = run
            .control
            .change_config(&mut add_word("merget"))
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::Unreadable);
        assert!(error.message.contains("svensk"), "{}", error.message);
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "language = \"svensk\"\n"
        );

        fs::write(&path, "language = \"bokmal\"\n").unwrap();
        let refused = run
            .control
            .change_config(&mut |_| Err(Error::new(ErrorCode::Invalid, "nei")));
        assert_eq!(refused.unwrap_err().code, ErrorCode::Invalid);
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "language = \"bokmal\"\n"
        );
    }

    #[test]
    fn clearing_waits_for_the_take_before_it_and_answers_once_the_file_is_written() {
        let run = running("control-clear", vec![heard("Vi merget den.")]);
        run.worker
            .submit(crate::pipeline::tests::job_at(1_795_800_000_000));
        assert_eq!(run.control.clear_history(), Ok(1), "the take counts");
        assert!(run.control.history().unwrap().entries().is_empty());
        assert_eq!(run.control.clear_history(), Ok(0));
    }

    #[test]
    fn the_history_and_counts_come_from_the_state_file() {
        let run = running("control-state", Vec::new());
        assert!(run.control.history().unwrap().latest().is_none());
        let mut state = State::default();
        state.history.push(
            Entry {
                text: "Hei.".into(),
                unix_ms: 1,
                microphone: "Shure MV7".into(),
            },
            true,
        );
        files::write_state(&run.paths.state_file(), &state).unwrap();
        assert_eq!(
            run.control.history().unwrap().latest().unwrap().text,
            "Hei."
        );
        assert_eq!(run.control.correction_counts().unwrap(), Counts::default());

        fs::write(run.paths.state_file(), "[[texts]\n").unwrap();
        assert_eq!(
            run.control.history().unwrap_err().code,
            ErrorCode::Unreadable
        );
    }

    #[test]
    fn the_meter_and_a_file_go_through_the_loaded_model() {
        let run = running(
            "control-model",
            vec![
                heard("Hei, dette er en prøve."),
                silent(Reason::TooLittleSpeech),
            ],
        );
        let mut prompt_source = Config::default();
        prompt_source.vocabulary.sentence = "Vi merget den.".into();
        assert_eq!(
            run.control
                .prompt_tokens(&prompt_source.vocabulary.prompt()),
            Some(Tokens {
                used: 3,
                limit: skald_engine::PROMPT_TOKENS
            })
        );

        let wav_path = run.paths.models_dir().with_file_name("take.wav");
        crate::wav::tests::write_tone(&wav_path, 16_000, 1, false);
        assert_eq!(
            run.control.transcribe(&wav_path).unwrap(),
            Transcribed::Text("Hei, dette er en prøve.".into())
        );
        assert_eq!(
            run.control.transcribe(&wav_path).unwrap(),
            Transcribed::HeardNothing(Reason::TooLittleSpeech)
        );
        let error = run
            .control
            .transcribe(&wav_path.with_file_name("borte.wav"))
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::Invalid);

        run.worker.finish();
        assert_eq!(
            run.control
                .prompt_tokens(&prompt_source.vocabulary.prompt()),
            None
        );
    }

    #[test]
    fn the_meter_counts_the_terms_a_model_given_terms_is_sent() {
        let run = running_model("control-terms", FakeModel::new([]).taking_terms());
        let mut prompt_source = Config::default();
        prompt_source.vocabulary.sentence = "Vi merget pull-requesten i går.".into();
        let tokens = |vocabulary: &skald_core::vocabulary::Vocabulary| {
            run.control.prompt_tokens(&vocabulary.prompt())
        };
        // The sentence is not sent, so it takes nothing.
        assert_eq!(
            tokens(&prompt_source.vocabulary),
            Some(Tokens {
                used: 0,
                limit: 223
            })
        );
        prompt_source.vocabulary.add_word("Ola Nordmann");
        prompt_source.vocabulary.add_word("PostgreSQL");
        assert_eq!(
            tokens(&prompt_source.vocabulary),
            Some(Tokens {
                used: 3,
                limit: 223
            })
        );
        run.worker.finish();
    }

    #[test]
    fn a_model_chosen_through_the_running_skald_is_asked_for_before_the_answer() {
        let scratch = Scratch::new("control-model-use");
        let paths = Paths::in_one_folder(&scratch.0);
        let bokfink = skald_models::find("nb-asr-bokfink").unwrap();
        let file = bokfink.file().unwrap();
        let path = bokfink.path(&paths.models_dir()).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::File::create(&path)
            .unwrap()
            .set_len(file.size)
            .unwrap();
        std::fs::write(
            path.with_file_name(format!("{}.sha256", file.name)),
            &*file.sha256,
        )
        .unwrap();

        let (events, received) = mpsc::channel();
        let worker = Worker::spawn(
            "nb-whisper-large".into(),
            |_: &str| Ok(FakeModel::new([])),
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            paths.state_file(),
            events,
        )
        .unwrap();
        let settings = Arc::new(Settings::new(Arc::new(Config::default())));
        let given = Control::new(paths.clone(), Arc::clone(&settings), worker.handle(), false);
        let control = Control::new(paths.clone(), Arc::clone(&settings), worker.handle(), true);
        let choose = |control: &Control, id: &str| {
            control
                .change_config(&mut |config| {
                    config.model = id.to_owned();
                    Ok(())
                })
                .unwrap();
        };
        choose(&given, "nordlyd");
        choose(&control, "nb-whisper-large");
        choose(&control, "nordlyd");
        choose(&control, "nb-asr-bokfink");
        choose(&given, "nb-whisper-large");
        worker.finish();

        let switches: Vec<String> = received
            .try_iter()
            .filter_map(|event| match event {
                crate::pipeline::WorkerEvent::Switching { model, from } => {
                    Some(format!("{from} to {model}"))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            switches,
            ["nb-whisper-large to nb-asr-bokfink"],
            "only a model that can load, and only where the configuration's model is the one loaded"
        );
    }

    #[test]
    fn the_command_line_talks_to_the_running_skald_over_its_socket() {
        let run = running("control-socket", Vec::new());
        let serving = skald_control::Server::bind(&run.paths.socket())
            .unwrap()
            .serve(Arc::new(Control::new(
                run.paths.clone(),
                Arc::clone(&run.settings),
                run.worker.handle(),
                true,
            )));
        let machine = LocalMachine::new(run.paths.clone());
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let args = ["vocab", "add", "merget", "--json"].map(std::ffi::OsString::from);
        let code = skald_control::run_with(args, &run.paths, &machine, &mut out, &mut err);
        let out = String::from_utf8(out).unwrap();
        assert_eq!(code, 0, "{out} {}", String::from_utf8_lossy(&err));
        assert!(out.contains("\"running\":true"), "{out}");
        assert!(run.settings.take_written());
        assert!(
            fs::read_to_string(run.paths.config_file())
                .unwrap()
                .contains("merget")
        );
        serving.stop();
        assert!(!run.paths.socket().exists());
    }

    #[test]
    fn the_models_are_the_registry_s_with_what_is_here() {
        let scratch = Scratch::new("control-models");
        let models = models(&Paths::in_one_folder(&scratch.0));
        let ids: Vec<&str> = models.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "nb-whisper-large",
                "nb-whisper-large-q5",
                "nb-asr-bokfink",
                "nordlyd",
                "pianissimo"
            ]
        );
        assert_eq!(models[0].name, "NB-Whisper Large");
        assert_eq!(models[1].name, "NB-Whisper Large Q5");
        assert_eq!(models[3].name, "Nordlyd 1.7B");
        assert_eq!(models[4].name, "Pianissimo");
        let betas: Vec<bool> = models.iter().map(|m| m.beta).collect();
        assert_eq!(betas, [false, false, true, true, true]);
        assert!(models.iter().all(|m| !m.downloaded));
    }

    #[test]
    fn the_microphone_in_use_follows_the_pin_and_the_order() {
        let mic = |name: &str| Microphone {
            id: MicId::new(format!("id-{name}")),
            name: name.to_owned(),
        };
        let connected = Connected {
            microphones: vec![mic("MacBook Pro-mikrofon"), mic("Yeti")],
            default: Some(MicId::new("id-MacBook Pro-mikrofon")),
        };
        let mut config = Config::default();
        assert_eq!(
            microphones_in(&connected, &config),
            Microphones {
                connected: vec!["MacBook Pro-mikrofon".into(), "Yeti".into()],
                active: Some("MacBook Pro-mikrofon".into()),
            }
        );
        config.microphones = vec!["Yeti".into()];
        assert_eq!(
            microphones_in(&connected, &config).active.as_deref(),
            Some("Yeti")
        );
        config.pinned_microphone = Some("MacBook Pro-mikrofon".into());
        assert_eq!(
            microphones_in(&connected, &config).active.as_deref(),
            Some("MacBook Pro-mikrofon")
        );
    }

    #[test]
    fn a_take_asked_for_goes_to_the_hold_key_listener_on_every_system() {
        let run = running("control-take", Vec::new());
        for command in [TakeCommand::Start, TakeCommand::Stop, TakeCommand::Toggle] {
            for print in [false, true] {
                // No listener runs in the test, so the command reaches nothing.
                let refused = run.control.take(command, print).unwrap_err();
                assert_eq!(refused.code, ErrorCode::Failed, "{command:?}");
            }
        }
        assert!(run.control.waiting.commands().is_empty());

        let took = run
            .control
            .take_with(TakeCommand::Toggle, false, |remote, tag| {
                assert_eq!((remote, tag), (Remote::Toggle, None));
                Ok(RemoteAnswer {
                    changed: false,
                    taking: Taking::Held,
                })
            })
            .unwrap();
        assert_eq!(
            took,
            Took {
                take: TakeKind::Held,
                changed: false,
                heard: None
            }
        );
    }

    /// A stop that ended a take, whose take answers at once with `answer` once the loop has handed it the
    /// command waiting; with none, the take lets the command go.
    fn stopped_answering(control: &Control, answer: Option<Answer>) -> Result<Took, Error> {
        control.take_with(TakeCommand::Stop, true, |_, tag| {
            let answer_to = control.waiting_for(tag.unwrap()).unwrap();
            if let Some(answer) = answer {
                answer_to.send(answer).unwrap();
            }
            Ok(RemoteAnswer {
                changed: true,
                taking: Taking::Idle,
            })
        })
    }

    #[test]
    fn a_command_waiting_for_a_take_gets_what_it_heard_or_why_not() {
        let run = running("control-take-text", Vec::new());
        assert_eq!(
            stopped_answering(&run.control, Some(Answer::Heard("Vi mercha den.".into()))),
            Ok(Took {
                take: TakeKind::None,
                changed: true,
                heard: Some(Transcribed::Text("Vi mercha den.".into()))
            })
        );
        assert_eq!(
            stopped_answering(
                &run.control,
                Some(Answer::HeardNothing(Reason::TooLittleSpeech))
            )
            .unwrap()
            .heard,
            Some(Transcribed::HeardNothing(Reason::TooLittleSpeech))
        );
        for (answer, message) in [
            (Some(Answer::Cancelled), "Opptaket ble avbrutt."),
            (Some(Answer::NoMicrophone), "Ingen mikrofon er koblet til."),
            (
                Some(Answer::MicrophoneNotOpened("Yeti".into())),
                "Yeti kunne ikke åpnes.",
            ),
            (
                Some(Answer::Failed("out of memory".into())),
                "Transkriberingen feilet: out of memory",
            ),
            (None, "Opptaket ga ingen tekst."),
        ] {
            let error = stopped_answering(&run.control, answer).unwrap_err();
            assert_eq!(error.code, ErrorCode::Failed);
            assert_eq!(error.message, message);
        }

        // A press that started or stopped no take waits for none.
        let took = run
            .control
            .take_with(TakeCommand::Start, true, |_, tag| {
                assert!(tag.is_some());
                Ok(RemoteAnswer {
                    changed: false,
                    taking: Taking::HandsFree,
                })
            })
            .unwrap();
        assert_eq!(took.heard, None);
        assert!(run.control.waiting.commands().is_empty());

        // When the loop stops, a command still waiting is let go.
        let (tag, answered) = run.control.waiting.add();
        run.control.stop_waiting();
        assert!(answered.recv().is_err());
        assert!(run.control.waiting_for(tag).is_none());
    }

    #[test]
    fn a_missing_model_is_not_found_for_the_command_line() {
        let scratch = Scratch::new("control-machine");
        let machine = LocalMachine::new(Paths::in_one_folder(&scratch.0));
        let error = machine
            .transcribe(&Config::default(), &scratch.0.join("take.wav"))
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::NotFound);
        assert!(
            error.message.starts_with("Fant ikke talemodellen"),
            "{}",
            error.message
        );
    }
}
