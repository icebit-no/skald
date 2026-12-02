//! Skald on macOS, Windows and Linux: the hold key, the microphones and the model joined into one loop. The
//! app runs the loop on a thread of its own and the screen (`shell`: the overlay, the menu bar item, the
//! settings window) on the main thread, which GPUI owns; with `--terminal` the loop runs on the main thread
//! alone. Either way each line a user reads is printed as it happens.
//!
//! Start-up checks what can stop Skald before the model takes seconds to load: the files, Accessibility,
//! then the microphone permission. When the app finds the model or a permission missing, it opens the
//! first-run window instead and starts the loop once the window is done with them; otherwise the screen
//! appears once the checks have passed. The model loads on the pipeline's thread while the keys already
//! work, so a take made meanwhile waits for it. When the configuration names another model, from the
//! settings window, the command line or the file, that model loads the same way in place of the one in use,
//! once it is downloaded and checked; until then the one in use stays. The command line's socket answers
//! for as long as the loop runs.

#[cfg(any(unix, windows))]
use skald_control::{BindError, Server, Serving};

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use skald_audio::MicrophoneAccess;
use skald_control::Skald;
use skald_core::config::HoldKey as ConfigHoldKey;
use skald_core::paths::Paths;
use skald_core::state::State;
use skald_engine::Engine;
use skald_firstrun::{FirstRunModel, ModelCard};
use skald_input::{HoldKey, HoldListener, Inserter, ListenerEvent, Unavailable};
use skald_models::Status;

use crate::cli::Options;
use crate::control::{Control, Settings, computes_on_vulkan};
use crate::dictation::{Dictation, Microphones, SystemMicrophones, microphone_order};
use crate::events::{Ending, Event, MicrophoneList};
use crate::files::{self, ConfigFile};
use crate::keys;
use crate::login;
use crate::models::{self, ModelFiles};
use crate::permissions;
use crate::pipeline::{Report, Worker, WorkerEvent, WorkerHandle};
use crate::say::{Exit, Line, Printer, report_lines};
use crate::shell;
use crate::signals;
use crate::sounds::{Chime, Player};
use crate::update::{self, AtStart};

/// The longest the loop waits for a key before it looks at everything else.
const TICK: Duration = Duration::from_millis(100);

/// The same while a take records, so each level reading reaches the overlay soon after it is taken.
const TICK_WHILE_RECORDING: Duration = Duration::from_millis(20);

const CONFIG_EVERY: Duration = Duration::from_secs(1);

/// How often the microphones connected are listed for the menu and the settings window. The system tells
/// the loop only when the microphone in use changes, not when another one comes or goes.
const MICROPHONES_EVERY: Duration = Duration::from_secs(3);

/// The key listener says within this time whether it may listen.
const FIRST_KEY_EVENT_WITHIN: Duration = Duration::from_secs(2);

pub(crate) fn run(options: Options) -> Result<(), Exit> {
    let result = if shows_screen(&options) {
        run_app(options)
    } else {
        dictate(options, None)
    };
    if let Err(exit) = &result {
        open_settings_for(exit);
    }
    result
}

fn shows_screen(options: &Options) -> bool {
    !options.terminal
}

/// Opens the pane of System Settings a missing permission is granted in, which saves the user looking for
/// it.
pub(crate) fn open_settings_for(exit: &Exit) {
    match exit {
        Exit::NoAccessibility => {
            let _ = skald_input::open_accessibility_settings();
        }
        Exit::MicrophoneDenied => {
            let _ = std::process::Command::new("open")
                .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone")
                .status();
        }
        _ => {}
    }
}

/// What the screen needs of the running loop: the same running Skald the socket answers for, and the
/// model's thread for what needs the model.
pub(crate) struct Ready {
    pub(crate) control: Arc<Control>,
    pub(crate) worker: WorkerHandle,
}

/// The loop's side of the screen: where its events go, the screen's wish that it stop, where it says it
/// is ready, and the screen's asking for the key the user presses to choose the hold key.
pub(crate) struct Link {
    events: async_channel::Sender<Event>,
    stop: Arc<AtomicBool>,
    ready: async_channel::Sender<Ready>,
    capture: async_channel::Receiver<bool>,
}

/// The loop's thread, which returns why the loop stopped.
pub(crate) type LoopThread = JoinHandle<Result<(), Exit>>;

/// Starts the dictation loop on a thread of its own, linked to the screen, as often as the screen asks:
/// once, or again after a loop the first run started has stopped.
pub(crate) struct Launcher {
    options: Options,
    events: async_channel::Sender<Event>,
    stop: Arc<AtomicBool>,
    capture: (async_channel::Sender<bool>, async_channel::Receiver<bool>),
}

impl Launcher {
    /// The loop's thread, and where it says it is ready; that ends without a word when the loop stops
    /// before it is ready, and the thread then holds the reason.
    pub(crate) fn start(&self) -> Result<(LoopThread, async_channel::Receiver<Ready>), Exit> {
        self.stop.store(false, Ordering::Release);
        let (ready, readied) = async_channel::bounded(1);
        let link = Link {
            events: self.events.clone(),
            stop: Arc::clone(&self.stop),
            ready,
            capture: self.capture.1.clone(),
        };
        let options = self.options.clone();
        let events = self.events.clone();
        let thread = thread::Builder::new()
            .name("skald-dictation".into())
            .spawn(move || {
                let result = dictate(options, Some(link));
                // The screen may already be gone, and then no one needs to know.
                let _ = events.send_blocking(Event::Stopped);
                result
            })
            .map_err(|error| Exit::CannotStart(error.to_string()))?;
        Ok((thread, readied))
    }

    /// Asks the running loop to stop; it says so with [`Event::Stopped`].
    pub(crate) fn stop(&self) {
        self.stop.store(true, Ordering::Release);
    }

    /// Asks the running loop for the next key the user presses to choose the hold key, which it tells
    /// with [`Event::HoldKeyCaptured`]; `false` stops looking.
    pub(crate) fn capture(&self, on: bool) {
        // The channel holds any number, and the launcher keeps its other end.
        let _ = self.capture.0.try_send(on);
    }
}

/// How the screen starts: with the loop running and ready, or with the first-run window, whose model is
/// boxed since it is several times the size of the other.
pub(crate) enum Start {
    Ready(Ready, LoopThread),
    FirstRun(Box<FirstRun>),
}

/// The first run, for a model or permission found missing.
pub(crate) struct FirstRun {
    pub(crate) model: FirstRunModel,
    /// The configured model, which the window downloads.
    pub(crate) model_id: &'static str,
}

/// Starts the screen on this thread. With nothing missing the loop starts first, and the screen appears
/// once it is ready, so a loop that stops before then never shows a screen and its reason is returned.
fn run_app(options: Options) -> Result<(), Exit> {
    let printer = Printer {
        verbose: options.verbose,
    };
    let paths = files::paths(options.dir.as_deref())?;
    let lock = paths.state_file().with_extension("lock");
    update::wait_for_the_one_before(&lock);
    // Only a Skald that runs alone touches its build; beside another, it stops at the loop's own lock.
    let alone = files::lock(&lock);
    let target = match alone.as_ref().map(|_| update::at_start(&printer)) {
        Ok(AtStart::Replaced) => return Ok(()),
        Ok(AtStart::Updatable(target)) => Some(target),
        Ok(AtStart::Fixed) | Err(_) => None,
    };
    drop(alone);
    let first_run = first_run(&options, &paths)?;
    let (events, inbox) = async_channel::unbounded();
    let launcher = Launcher {
        options,
        events,
        stop: Arc::new(AtomicBool::new(false)),
        capture: async_channel::unbounded(),
    };
    let start = match first_run {
        Some(first_run) => Start::FirstRun(Box::new(first_run)),
        None => {
            let (thread, readied) = launcher.start()?;
            match readied.recv_blocking() {
                Ok(ready) => Start::Ready(ready, thread),
                Err(_) => return thread.join().unwrap_or(Err(Exit::Stopped)),
            }
        }
    };
    shell::run(start, launcher, inbox, paths, printer, target)
}

/// The first-run window's model when the configured model or a permission is missing (docs/design.md,
/// First run). A model given with `--model` is the developer's to have in place.
fn first_run(options: &Options, paths: &Paths) -> Result<Option<FirstRun>, Exit> {
    if options.model.is_some() {
        return Ok(None);
    }
    let (_, config) = ConfigFile::open(paths.config_file()).map_err(Exit::Config)?;
    let Some(model) = skald_models::find(&config.model) else {
        return Ok(None);
    };
    let (Some(card), Some(status)) = (ModelCard::of(model), model.status(&paths.models_dir()))
    else {
        return Ok(None);
    };
    let needed = needs_first_run(
        status,
        skald_audio::microphone_access(),
        skald_input::accessibility_granted(),
    );
    Ok(needed.then(|| {
        let mut first_run = FirstRunModel::new(card, status);
        first_run.hold_key = config.hold_key.clone();
        first_run.language = config.language;
        first_run.listed_as = permissions::listed_as();
        // Asking loads the backends, which the model would load anyway; a Mac always has Metal.
        first_run.no_vulkan = computes_on_vulkan() && !skald_engine::gpu_available();
        FirstRun {
            model: first_run,
            model_id: model.id,
        }
    }))
}

/// Whether Skald cannot take dictation until the first run is done: the model is not in place and
/// checked, or a permission is not granted.
fn needs_first_run(status: Status, microphone: MicrophoneAccess, accessibility: bool) -> bool {
    status != Status::Ready || microphone != MicrophoneAccess::Granted || !accessibility
}

/// Where the loop's news goes: the terminal, and the screen when there is one.
struct Out {
    printer: Printer,
    link: Option<Link>,
}

impl Out {
    fn say(&self, line: Line) {
        self.printer.say(line);
    }

    fn show(&self, event: Event) {
        if let Some(link) = &self.link {
            // The channel holds any number of events; it fails only once the screen is gone.
            let _ = link.events.try_send(event);
        }
    }

    fn has_screen(&self) -> bool {
        self.link.is_some()
    }

    fn stop_asked(&self) -> bool {
        self.link
            .as_ref()
            .is_some_and(|link| link.stop.load(Ordering::Acquire))
    }

    /// What the screen asked of the hold key's capture since it was last asked.
    fn captures_asked(&self) -> Vec<bool> {
        self.link
            .as_ref()
            .map(|link| std::iter::from_fn(|| link.capture.try_recv().ok()).collect())
            .unwrap_or_default()
    }

    fn ready(&self, ready: Ready) {
        if let Some(link) = &self.link {
            // A channel of its own for this loop, with room for the one message.
            let _ = link.ready.try_send(ready);
        }
    }
}

fn dictate(options: Options, link: Option<Link>) -> Result<(), Exit> {
    let out = Out {
        printer: Printer {
            verbose: options.verbose,
        },
        link,
    };
    out.say(Line::Version);
    let paths = files::paths(options.dir.as_deref())?;
    let _lock = files::lock(&paths.state_file().with_extension("lock"))?;
    let (config_file, config) = ConfigFile::open(paths.config_file()).map_err(Exit::Config)?;
    out.say(Line::ConfigFile {
        path: paths.config_file(),
        exists: config_file.exists(),
    });
    let models = ModelFiles::locate(
        &paths,
        &config.model,
        options.model.clone(),
        options.vad.clone(),
    )?;
    out.say(Line::ModelFiles {
        model: models.model.clone(),
        vad: models.vad.clone(),
    });
    out.say(Line::StateFile(paths.state_file()));
    models.check(|| out.say(Line::CheckingModel))?;
    let mut state = files::read_state(&paths.state_file()).unwrap_or_else(|reason| {
        out.say(Line::StateUnreadable {
            path: paths.state_file(),
            reason,
        });
        State::default()
    });
    // The number may have been lowered while Skald was not running, in a person's editor.
    if state.history.keep(config.history_size)
        && let Err(reason) = files::write_state(&paths.state_file(), &state)
    {
        out.say(Line::StateNotSaved(reason));
    }
    signals::install().map_err(|error| Exit::CannotStart(error.to_string()))?;

    let mut keys = Keys::start(hold_key(&config.hold_key, &out))?;
    keys.wait_until_known(&out)?;

    match skald_audio::microphone_access() {
        MicrophoneAccess::Denied => return Err(Exit::MicrophoneDenied),
        MicrophoneAccess::Restricted => return Err(Exit::MicrophoneRestricted),
        MicrophoneAccess::NotAsked => out.say(Line::MicrophoneNotAsked),
        MicrophoneAccess::Granted => {}
    }
    let microphones =
        SystemMicrophones::start(microphone_order(&config)).map_err(Exit::Microphones)?;
    out.say(Line::Microphone(microphones.active().map(|m| m.name)));
    if let Some(line) = login::apply(config.start_at_login) {
        out.say(line);
    }

    out.say(Line::LoadingModel);
    let chime: Arc<dyn Chime> = Arc::new(Player::new(paths.sounds_dir()));
    let (events, worker_events) = mpsc::channel();
    let model_in_use = config.model.clone();
    let loading = match &options.model {
        Some(given) => given.file_name().map_or_else(
            || given.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        ),
        None => model_name(&model_in_use),
    };
    let worker = Worker::spawn(
        model_in_use.clone(),
        loader(&paths, options.model.clone(), models.vad.clone()),
        Inserter::new(),
        Arc::clone(&chime),
        state.clone(),
        paths.state_file(),
        events,
    )
    .map_err(|error| Exit::CannotStart(error.to_string()))?;
    let config = Arc::new(config);
    let settings = Arc::new(Settings::new(Arc::clone(&config)));
    let control = Arc::new(Control::new(
        paths.clone(),
        Arc::clone(&settings),
        worker.handle(),
        options.model.is_none(),
    ));
    let serving = serve(&paths, Arc::clone(&control), &out)?;
    let dictation = Dictation::new(microphones, chime, Arc::clone(&config));

    out.show(Event::Settings(Arc::clone(&config)));
    out.show(Event::State(state));
    out.show(Event::ModelLoading(model_in_use.clone()));
    let mut running = Running {
        keys,
        dictation,
        worker: &worker,
        worker_events,
        config_file,
        settings,
        control: Arc::clone(&control),
        models_dir: paths.models_dir(),
        model_given: options.model.is_some(),
        model_in_use,
        loading: Some(loading),
        loaded_once: false,
        waiting_for: None,
        start_at_login: config.start_at_login,
        listed: None,
        next_listing: Instant::now(),
        ended_at_paste: None,
        out,
    };
    running.list_microphones();
    running.out.ready(Ready {
        control,
        worker: worker.handle(),
    });
    let result = running.listen();
    // The event tap goes first, then the socket and the microphones; the worker finishes the takes it has
    // and drops the model last.
    let Running {
        keys,
        dictation,
        control,
        ..
    } = running;
    drop(keys);
    control.stop_waiting();
    drop(serving);
    drop(dictation);
    worker.finish();
    result
}

/// Loads a model by its id: the file given on the command line whatever the id, else the registry's file in
/// the models folder, checked against its pinned SHA-256 first when that was never done. It runs on the
/// pipeline's thread, so a check that reads the whole file keeps no key waiting.
fn loader(
    paths: &Paths,
    given: Option<PathBuf>,
    vad: PathBuf,
) -> impl FnMut(&str) -> Result<Engine, String> + Send + 'static {
    let paths = paths.clone();
    move |id| {
        crate::pipeline::route_engine_logs();
        let files = ModelFiles::locate(&paths, id, given.clone(), Some(vad.clone()))
            .map_err(|exit| exit.to_string())?;
        files.check(|| {}).map_err(|exit| exit.to_string())?;
        Engine::load(&files.model, &files.vad).map_err(|error| error.to_string())
    }
}

/// The model's name as the registry gives it, else its id.
fn model_name(id: &str) -> String {
    skald_models::find(id).map_or_else(|| id.to_owned(), |model| model.name.to_owned())
}

/// Answers the command line on the socket. Without it Skald still takes dictation, and the commands work
/// on the files, which the loop reads again when they change.
#[cfg(any(unix, windows))]
fn serve(paths: &Paths, control: Arc<Control>, out: &Out) -> Result<Option<Serving>, Exit> {
    match Server::bind(&paths.socket()) {
        Ok(server) => Ok(Some(server.serve(control))),
        Err(BindError::AlreadyRunning) => Err(Exit::AlreadyRunning),
        Err(error) => {
            out.say(Line::NoSocket(error.to_string()));
            Ok(None)
        }
    }
}

struct Running<'w> {
    keys: Keys,
    dictation: Dictation<SystemMicrophones>,
    worker: &'w Worker,
    worker_events: Receiver<WorkerEvent>,
    config_file: ConfigFile,
    settings: Arc<Settings>,
    /// Writes the configuration as the command line does, to name the model in use again when the one
    /// asked for will not load.
    control: Arc<Control>,
    models_dir: PathBuf,
    /// A model file was given on the command line, so the configuration's model is not followed.
    model_given: bool,
    /// The id of the model loaded, or loading, on the pipeline's thread, as it last said.
    model_in_use: String,
    /// The name of the model loading, while one does.
    loading: Option<String>,
    /// A model has loaded since start, so the next is loaded in place of another.
    loaded_once: bool,
    /// The model the configuration names that cannot be loaded yet, once that has been said.
    waiting_for: Option<String>,
    /// The setting the login item was last brought to.
    start_at_login: bool,
    /// The microphones last shown on the screen.
    listed: Option<MicrophoneList>,
    next_listing: Instant,
    /// The take the screen was shown the end of as its text was pasted, so its report does not end it
    /// again.
    ended_at_paste: Option<u64>,
    out: Out,
}

impl Running<'_> {
    fn listen(&mut self) -> Result<(), Exit> {
        let mut next_config_look = Instant::now() + CONFIG_EVERY;
        let mut wanted_key = self.keys.key;
        loop {
            if signals::received() || self.out.stop_asked() {
                self.out.say(Line::Stopping);
                return Ok(());
            }
            let tick = if self.dictation.is_recording() {
                TICK_WHILE_RECORDING
            } else {
                TICK
            };
            if let Some(event) = self.keys.next(tick)? {
                self.on_key_event(event)?;
            }
            self.dictation.poll();
            for line in self.dictation.take_lines() {
                self.out.say(line);
            }
            let mut microphone_changed = false;
            for event in self.dictation.take_events() {
                microphone_changed |= matches!(event, Event::MicrophoneChanged(_));
                self.out.show(event);
            }
            if self.dictation.take_hands_free_ended() {
                self.keys.listener.hands_free_ended();
            }
            for on in self.out.captures_asked() {
                self.keys.listener.capture(on);
            }
            for job in self.dictation.take_jobs() {
                if let Some(model) = &self.loading {
                    self.out.say(Line::TakeWaitsForModel(model.clone()));
                }
                self.worker.submit(job);
            }
            let worker_events: Vec<WorkerEvent> = self.worker_events.try_iter().collect();
            for event in worker_events {
                self.on_worker_event(event)?;
            }
            if self.settings.take_written() || Instant::now() >= next_config_look {
                next_config_look = Instant::now() + CONFIG_EVERY;
                if let Some(key) = self.look_at_config() {
                    wanted_key = key;
                }
                self.follow_model();
            }
            if microphone_changed || Instant::now() >= self.next_listing {
                self.list_microphones();
            }
            if wanted_key != self.keys.key && self.dictation.is_idle() {
                self.keys = Keys::start(wanted_key)?;
                self.out.say(Line::HoldKeyChanged(wanted_key));
            }
        }
    }

    fn on_key_event(&mut self, event: ListenerEvent) -> Result<(), Exit> {
        match event {
            ListenerEvent::Hold(event) => {
                self.out.say(Line::Hold(event));
                self.dictation.on_hold(event)?;
            }
            ListenerEvent::Remote { event, tag } => {
                self.out.say(Line::Hold(event));
                match self.control.waiting_for(tag) {
                    Some(answer_to) => self.dictation.on_hold_answering(event, answer_to)?,
                    None => self.dictation.on_hold(event)?,
                }
            }
            ListenerEvent::Ready => {
                self.out.say(Line::Listening);
                if std::mem::take(&mut self.keys.unavailable) {
                    self.out.say(Line::ListenerBack);
                }
            }
            ListenerEvent::Seen(seen) => self.out.say(Line::Seen(seen)),
            ListenerEvent::Shortcuts(shortcuts) => self.out.say(Line::Shortcuts(shortcuts)),
            ListenerEvent::Captured(key) => {
                self.out
                    .show(Event::HoldKeyCaptured(key.map(keys::configured)));
            }
            ListenerEvent::Unavailable(Unavailable::NoAccessibility) => {
                return Err(Exit::NoAccessibility);
            }
            ListenerEvent::Unavailable(Unavailable::ListenerFailed(reason)) => {
                self.keys.unavailable = true;
                self.out.say(Line::ListenerFailed(reason));
            }
        }
        Ok(())
    }

    fn on_worker_event(&mut self, event: WorkerEvent) -> Result<(), Exit> {
        match event {
            WorkerEvent::Switching { model, from } => {
                let to = model_name(&model);
                self.out.say(Line::SwitchingModel {
                    from: model_name(&from),
                    to: to.clone(),
                });
                self.loading = Some(to);
                self.out.show(Event::ModelLoading(model.clone()));
                self.model_in_use = model;
            }
            WorkerEvent::Loaded {
                model,
                device,
                took,
            } => {
                let compute = skald_engine::Compute::of_device(&device);
                self.loading = None;
                self.out.say(Line::ModelLoaded { device, took });
                if std::mem::replace(&mut self.loaded_once, true) {
                    self.out.say(Line::ModelSwitched(model_name(&model)));
                } else {
                    if computes_on_vulkan() && !skald_engine::gpu_available() {
                        self.out.say(Line::NoVulkan);
                    }
                    self.out.say(Line::Ready(self.keys.key));
                }
                self.out.show(Event::ModelLoaded(compute));
            }
            WorkerEvent::LoadFailed {
                reason,
                previous: None,
                ..
            } => return Err(Exit::ModelLoad(reason)),
            WorkerEvent::LoadFailed {
                model,
                reason,
                previous: Some(previous),
            } => self.go_back_to(&model, reason, previous),
            WorkerEvent::Pasted { take, text } => {
                self.ended_at_paste = Some(take);
                self.out.show(Event::Ended {
                    take,
                    ending: Ending::Inserted(text),
                });
            }
            WorkerEvent::Done(report) => {
                for line in report_lines(&report) {
                    self.out.say(line);
                }
                if let Some(ended) = ended(&report, self.ended_at_paste) {
                    self.out.show(ended);
                }
                self.out.show(Event::State(report.state));
            }
            WorkerEvent::HistoryChanged(saved) => {
                if let Some(reason) = saved.error {
                    self.out.say(Line::StateNotSaved(reason));
                }
                self.out.show(Event::State(saved.state));
            }
        }
        Ok(())
    }

    /// Takes a changed configuration; returns the hold key it asks for.
    fn look_at_config(&mut self) -> Option<HoldKey> {
        let config = match self.config_file.changed()? {
            Ok(config) => config,
            Err(error) => {
                self.out.say(Line::ConfigBroken(error));
                return None;
            }
        };
        self.out.say(Line::ConfigReloaded);
        if config.start_at_login != self.start_at_login {
            self.start_at_login = config.start_at_login;
            if let Some(line) = login::apply(config.start_at_login) {
                self.out.say(line);
            }
        }
        let key = hold_key(&config.hold_key, &self.out);
        self.worker.keep_history(config.history_size);
        let config = Arc::new(config);
        self.settings.set(Arc::clone(&config));
        self.dictation.set_config(Arc::clone(&config));
        self.out.show(Event::Settings(config));
        Some(key)
    }

    /// Asks for the model the configuration names in place of the one in use, once it is downloaded and
    /// checked; until then the one in use stays, and why is said once. The running Skald asks as it
    /// writes the change, so this catches a change made in the file; the pipeline loads a model asked for
    /// twice once, and says when it starts.
    fn follow_model(&mut self) {
        let chosen = &self.dictation.config().model;
        if self.model_given || *chosen == self.model_in_use {
            self.waiting_for = None;
            return;
        }
        let chosen = chosen.clone();
        match models::waits(&chosen, &self.models_dir) {
            Some(why) => {
                if self.waiting_for.as_ref() != Some(&chosen) {
                    self.out.say(Line::ModelWaits {
                        chosen: model_name(&chosen),
                        why,
                        in_use: model_name(&self.model_in_use),
                    });
                    self.waiting_for = Some(chosen);
                }
            }
            None => {
                self.waiting_for = None;
                self.worker.load(&chosen);
            }
        }
    }

    /// The model asked for would not load, so the pipeline loads the one before again: the configuration
    /// names that one again, unless it has moved on to a third meanwhile.
    fn go_back_to(&mut self, failed: &str, reason: String, previous: String) {
        self.out.say(Line::ModelNotLoaded {
            model: model_name(failed),
            reason,
            previous: model_name(&previous),
        });
        self.loading = Some(model_name(&previous));
        self.out.show(Event::ModelLoading(previous.clone()));
        let named_again = self.control.change_config(&mut |config| {
            if config.model == failed {
                config.model = previous.clone();
            }
            Ok(())
        });
        if let Err(error) = named_again {
            self.out.say(Line::SettingNotChanged(error.message));
        }
        self.model_in_use = previous;
    }

    /// Shows the microphones connected when they differ from those last shown; only with a screen.
    fn list_microphones(&mut self) {
        self.next_listing = Instant::now() + MICROPHONES_EVERY;
        if !self.out.has_screen() {
            return;
        }
        let Ok(connected) = skald_audio::connected_microphones() else {
            return;
        };
        let list = MicrophoneList {
            connected: connected.microphones.into_iter().map(|m| m.name).collect(),
            in_use: self.dictation.microphones().active().map(|m| m.name),
        };
        if self.listed.as_ref() != Some(&list) {
            self.listed = Some(list.clone());
            self.out.show(Event::Microphones(list));
        }
    }
}

/// The end of a take for the screen once its report is in, unless the screen was shown it as the text was
/// pasted.
fn ended(report: &Report, ended_at_paste: Option<u64>) -> Option<Event> {
    (ended_at_paste != Some(report.take)).then(|| Event::Ended {
        take: report.take,
        ending: Ending::of(report),
    })
}

/// The hold-key listener, and whether it last said it could not listen.
struct Keys {
    listener: HoldListener,
    key: HoldKey,
    unavailable: bool,
}

impl Keys {
    fn start(key: HoldKey) -> Result<Self, Exit> {
        let listener =
            HoldListener::start(key).map_err(|error| Exit::CannotStart(error.to_string()))?;
        Ok(Self {
            listener,
            key,
            unavailable: false,
        })
    }

    fn next(&self, timeout: Duration) -> Result<Option<ListenerEvent>, Exit> {
        match self.listener.events().recv_timeout(timeout) {
            Ok(event) => Ok(Some(event)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(Exit::KeysStopped),
        }
    }

    /// Waits for the listener's first word on whether it may listen, so a missing permission is told
    /// before the model loads.
    fn wait_until_known(&mut self, out: &Out) -> Result<(), Exit> {
        match self.next(FIRST_KEY_EVENT_WITHIN)? {
            Some(ListenerEvent::Unavailable(Unavailable::NoAccessibility)) => {
                Err(Exit::NoAccessibility)
            }
            Some(ListenerEvent::Unavailable(Unavailable::ListenerFailed(reason))) => {
                self.unavailable = true;
                out.say(Line::ListenerFailed(reason));
                Ok(())
            }
            Some(ListenerEvent::Ready) => {
                out.say(Line::Listening);
                Ok(())
            }
            Some(ListenerEvent::Seen(seen)) => {
                out.say(Line::Seen(seen));
                Ok(())
            }
            Some(ListenerEvent::Shortcuts(shortcuts)) => {
                out.say(Line::Shortcuts(shortcuts));
                Ok(())
            }
            Some(
                ListenerEvent::Hold(_) | ListenerEvent::Remote { .. } | ListenerEvent::Captured(_),
            )
            | None => Ok(()),
        }
    }
}

/// The configuration's hold key, or the platform's own, said, for a key this version or system cannot
/// listen for.
fn hold_key(key: &ConfigHoldKey, out: &Out) -> HoldKey {
    keys::listened(key).unwrap_or_else(|name| {
        out.say(Line::UnknownHoldKey(name));
        HoldKey::PLATFORM_DEFAULT
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::models::ModelWait;

    #[test]
    fn skald_runs_with_its_screen_on_every_system_unless_asked_for_the_terminal() {
        assert!(shows_screen(&Options::default()));
        let terminal = Options {
            terminal: true,
            ..Options::default()
        };
        assert!(!shows_screen(&terminal));
    }

    fn linked() -> (
        Out,
        async_channel::Receiver<Event>,
        Arc<AtomicBool>,
        async_channel::Receiver<Ready>,
    ) {
        let (events, inbox) = async_channel::unbounded();
        let stop = Arc::new(AtomicBool::new(false));
        let (ready, started) = async_channel::bounded(1);
        let out = Out {
            printer: Printer { verbose: false },
            link: Some(Link {
                events,
                stop: Arc::clone(&stop),
                ready,
                capture: async_channel::unbounded().1,
            }),
        };
        (out, inbox, stop, started)
    }

    #[test]
    fn the_screen_hears_the_loop_and_can_ask_it_to_stop() {
        let (out, inbox, stop, _started) = linked();
        assert!(out.has_screen());
        out.show(Event::ModelLoaded(skald_engine::Compute::Cpu));
        out.show(Event::Level(-20.0));
        assert_eq!(
            inbox.try_recv(),
            Ok(Event::ModelLoaded(skald_engine::Compute::Cpu))
        );
        assert_eq!(inbox.try_recv(), Ok(Event::Level(-20.0)));
        assert!(!out.stop_asked());
        stop.store(true, Ordering::Release);
        assert!(out.stop_asked());

        // The screen gone, the loop still runs.
        drop(inbox);
        out.show(Event::ModelLoaded(skald_engine::Compute::Cpu));
    }

    #[test]
    fn the_first_run_opens_while_the_model_or_a_permission_is_missing() {
        use MicrophoneAccess::{Denied, Granted, NotAsked, Restricted};
        assert!(!needs_first_run(Status::Ready, Granted, true));
        for status in [
            Status::Missing,
            Status::Unchecked,
            Status::Partial { received: 9 },
            Status::Other { size: 3 },
        ] {
            assert!(needs_first_run(status, Granted, true), "{status:?}");
        }
        for microphone in [NotAsked, Denied, Restricted] {
            assert!(needs_first_run(Status::Ready, microphone, true));
        }
        assert!(needs_first_run(Status::Ready, Granted, false));
    }

    #[test]
    fn a_model_given_on_the_command_line_or_one_unknown_has_no_first_run() {
        let scratch = crate::files::tests::Scratch::new("app-first-run");
        let paths = Paths::in_one_folder(&scratch.0);
        let given = Options {
            model: Some("/m.bin".into()),
            ..Options::default()
        };
        assert!(first_run(&given, &paths).unwrap().is_none());

        std::fs::write(paths.config_file(), "model = \"nordlyd-large\"\n").unwrap();
        assert!(first_run(&Options::default(), &paths).unwrap().is_none());

        std::fs::write(paths.config_file(), "hold_key = \"right-control\"\n").unwrap();
        let first = first_run(&Options::default(), &paths).unwrap().unwrap();
        assert_eq!(first.model_id, "nb-whisper-large");
        assert_eq!(first.model.model.name, "NB-Whisper Large");
        assert_eq!(
            first.model.hold_key,
            skald_core::config::HoldKey::RightControl
        );
        assert_eq!(first.model.download, skald_firstrun::Download::NotStarted);

        std::fs::write(paths.config_file(), "sounds = \"ja\"\n").unwrap();
        assert!(matches!(
            first_run(&Options::default(), &paths),
            Err(Exit::Config(_))
        ));
    }

    #[test]
    fn the_first_run_offers_another_model_when_it_is_chosen_and_missing() {
        let scratch = crate::files::tests::Scratch::new("app-first-run-bokfink");
        let paths = Paths::in_one_folder(&scratch.0);
        for (id, name, size) in [
            ("nb-whisper-large-q5", "NB-Whisper Large Q5", 1_081_140_203),
            ("nb-asr-bokfink", "NB-ASR Bokfink", 850_423_648),
            ("nordlyd", "Nordlyd 1.7B", 2_185_030_880),
        ] {
            std::fs::write(paths.config_file(), format!("model = \"{id}\"\n")).unwrap();
            let first = first_run(&Options::default(), &paths).unwrap().unwrap();
            assert_eq!(first.model_id, id);
            assert_eq!(first.model.model.name, name);
            assert_eq!(first.model.model.size, size);
            assert_eq!(first.model.download, skald_firstrun::Download::NotStarted);
        }
    }

    /// Puts a file of the model's pinned size in its folder, recorded as checked or not, without writing
    /// its bytes.
    fn place(models_dir: &Path, id: &str, checked: bool) {
        let model = skald_models::find(id).unwrap();
        let file = model.file().unwrap();
        let path = model.path(models_dir).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::File::create(&path)
            .unwrap()
            .set_len(file.size)
            .unwrap();
        if checked {
            std::fs::write(
                path.with_file_name(format!("{}.sha256", file.name)),
                &*file.sha256,
            )
            .unwrap();
        }
    }

    #[test]
    fn another_model_is_loaded_once_it_is_downloaded() {
        let scratch = crate::files::tests::Scratch::new("app-model-waits");
        let models_dir = scratch.0.join("models");
        assert_eq!(
            models::waits("nb-asr-bokfink", &models_dir),
            Some(ModelWait::NotDownloaded)
        );
        assert_eq!(
            models::waits("nordlyd", &models_dir),
            Some(ModelWait::NotDownloaded)
        );
        assert_eq!(
            models::waits("nordlyd-large", &models_dir),
            Some(ModelWait::Unknown)
        );
        place(&models_dir, "nb-asr-bokfink", false);
        assert_eq!(
            models::waits("nb-asr-bokfink", &models_dir),
            None,
            "a file of the pinned size is checked as it loads"
        );
        place(&models_dir, "nb-asr-bokfink", true);
        assert_eq!(models::waits("nb-asr-bokfink", &models_dir), None);
        place(&models_dir, "nordlyd", true);
        assert_eq!(models::waits("nordlyd", &models_dir), None);
        assert_eq!(
            models::waits("nb-whisper-large-q5", &models_dir),
            Some(ModelWait::NotDownloaded)
        );
        place(&models_dir, "nb-whisper-large-q5", true);
        assert_eq!(models::waits("nb-whisper-large-q5", &models_dir), None);

        assert_eq!(model_name("nb-asr-bokfink"), "NB-ASR Bokfink");
        assert_eq!(model_name("nordlyd"), "Nordlyd 1.7B");
        assert_eq!(model_name("nb-whisper-large-q5"), "NB-Whisper Large Q5");
        assert_eq!(model_name("nordlyd-large"), "nordlyd-large");
    }

    #[test]
    fn the_loader_says_why_a_model_is_not_there_before_the_engine_is_asked() {
        let scratch = crate::files::tests::Scratch::new("app-loader");
        let paths = Paths::in_one_folder(&scratch.0);
        let vad = scratch.0.join("vad.gguf");
        std::fs::write(&vad, b"vad").unwrap();
        let mut load = loader(&paths, None, vad);
        let reason = load("nb-asr-bokfink").map(|_| ()).unwrap_err();
        assert!(reason.starts_with("Fant ikke talemodellen"), "{reason}");
        assert!(reason.contains("nb-asr-bokfink02-Q8_0.gguf"), "{reason}");

        place(&paths.models_dir(), "nb-asr-bokfink", false);
        let reason = load("nb-asr-bokfink").map(|_| ()).unwrap_err();
        assert!(reason.contains("sjekksummen stemmer ikke"), "{reason}");
    }

    #[test]
    fn in_the_terminal_nobody_is_shown_anything_or_stops_the_loop() {
        let out = Out {
            printer: Printer { verbose: false },
            link: None,
        };
        assert!(!out.has_screen());
        out.show(Event::ModelLoaded(skald_engine::Compute::Cpu));
        assert!(!out.stop_asked());
    }

    #[test]
    fn a_take_shown_ended_as_its_text_was_pasted_is_not_ended_again_by_its_report() {
        use crate::pipeline::{Outcome, Timings};
        use skald_core::silence_gate::Reason;
        use skald_input::Inserted;

        let report = |take, outcome| Report {
            take,
            microphone: "Yeti".into(),
            outcome,
            timings: Timings::default(),
            state_error: None,
            state: State::default(),
        };
        let inserted = report(
            4,
            Outcome::Inserted {
                text: "Hei.".into(),
                inserted: Inserted::PreviousRestored,
                complete: true,
            },
        );
        assert_eq!(ended(&inserted, Some(4)), None);
        assert_eq!(
            ended(&inserted, Some(3)),
            Some(Event::Ended {
                take: 4,
                ending: Ending::Inserted("Hei.".into())
            }),
            "a report of a take whose paste the screen never heard of"
        );
        let silent = report(5, Outcome::HeardNothing(Reason::TooLittleSpeech));
        assert_eq!(
            ended(&silent, Some(4)),
            Some(Event::Ended {
                take: 5,
                ending: Ending::HeardNothing {
                    microphone: "Yeti".into()
                }
            })
        );
    }
}
