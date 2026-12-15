//! The app's screen on the main thread, inside GPUI: the overlay, the menu bar item, the settings window
//! and, while the model or a permission is missing, the first-run window. The dictation loop's events
//! drive them through [`Screen`]; what the menu and the windows ask for is carried out here. A setting
//! changes the configuration file through the same running Skald the socket answers for, so the menu, the
//! settings window and `skald` change it alike. A model chosen in the settings window while it is not
//! downloaded becomes the configuration's model once its download is checked, and the loop loads it then.
//!
//! The first run comes before the loop: the loop starts when the window's test asks for it, or when the
//! window is done, and the menu bar item appears once the window is done and the loop is ready. A loop the
//! test started that stops, as when the model will not load, says why in the window, which can start it
//! again. What the window lets the user choose, Skriftspråk, start at login and the model, is written to the
//! configuration file as `skald config set` writes it while no Skald runs, or through the running Skald once
//! the test has started the loop; the loop applies it, start at login with it, when it starts (D-104).
//!
//! A little after start and then once a day, while Om's one switch is on, a thread asks GitHub for the
//! newest release: «Oppdater Skald automatisk» where Skald updates itself, «Se etter nye versjoner» elsewhere
//! (D-107). One newer than this build shows in Om and the menu, and a failure is one line in the terminal
//! (D-98). Turned off, nothing is asked by itself. «Se etter ny versjon nå» and `skald version check` ask at
//! once, switch or not, and count as the day's check; one asked while a check is under way waits for that
//! check's answer (D-105). Where Skald updates itself, the release is downloaded while the switch is on, or
//! once the user clicks «Oppdater nå» (D-99, D-107).
//!
//! The settings window opens as the screen appears when the user started Skald, on Om after «Start på nytt»;
//! a start at login, or a restart Skald made by itself, shows only the item. A second start of Skald, or on a
//! Mac Skald.app opened while it runs, brings the settings window to the front, or the first-run window
//! while that is open (D-106).
//!
//! The model must be dropped before the process exits, so quitting stops the loop first: «Avslutt Skald»
//! asks it to stop, and the app quits once it has. When the system ends the app, as at log out, the main
//! thread waits for the loop before it lets the process go.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use async_channel::Receiver;
use gpui_kit::{ActivationPolicy, App, ClipboardItem, QuitMode};
use skald_control::{Offline, Skald};
use skald_core::config::Language;
use skald_core::memory::Memory;
use skald_core::paths::Paths;
use skald_firstrun::{
    Action as FirstRunAction, Download as FirstRunDownload, FirstRunWindow, ModelCard,
    TestDictation, TestFailure,
};
use skald_models::{Cancel, Downloader, Status};
use skald_overlay::Overlay;
use skald_release::{
    Checker, Keys, Moment, Release, Schedule, Staged, Target, UpdateError, Updater, Version,
};
use skald_settings::{
    Action as SettingsAction, Change, SettingsWindow, Tab, TokenCounter, Updating,
};
use skald_tray::{Action as TrayAction, Tray};

use crate::app::{self, FirstRun, Launcher, LoopThread, Ready, Start};
use crate::control::{CheckReply, Control, LocalMachine};
use crate::events::Event;
use crate::permissions;
use crate::pipeline::WorkerHandle;
use crate::say::{self, Exit, Line, Printer};
use crate::screen::{self, Pill, Screen};
use crate::sounds::Player;
use crate::start::{Shows, Started};
use crate::update::{self, Restart};

/// The loop's thread while it runs, shared with the hook that waits for it as the app quits.
type Running = Rc<RefCell<Option<LoopThread>>>;

/// How often the wall clock is compared with the release check's schedule. A timer stands still while the
/// machine sleeps, so the schedule counts the day by the clock and this only looks at it.
const RELEASE_TICK: Duration = Duration::from_secs(15 * 60);

/// How often the memory the model computes in is asked for while the settings window is open, which shows it
/// (D-111). Otherwise it is asked for as the model comes and goes and after each take, for the menu.
const MEMORY_TICK: Duration = Duration::from_secs(2);

/// How long the memory is left alone once the model has gone. A Mac counted it as other programs' for 0.25 to
/// 0.75 s before it was free, and the window would show it going to them.
const MEMORY_SETTLES: Duration = Duration::from_secs(1);

/// How often Skald looks whether it is idle enough to restart by itself into a downloaded update (D-99).
const IDLE_TICK: Duration = Duration::from_secs(60);

/// Runs the screen until the app quits; on macOS the process ends inside, once the loop has stopped.
pub(crate) fn run(
    start: Start,
    launcher: Launcher,
    events: Receiver<Event>,
    paths: Paths,
    printer: Printer,
    target: Option<Target>,
    started: Started,
) -> Result<(), Exit> {
    let running: Running = Rc::default();
    let left = Rc::clone(&running);
    let (inbox, arriving) = async_channel::unbounded();
    // Without it GPUI quits on Windows and Linux when the overlay's window closes after a take.
    let application = gpui_kit::application().with_quit_mode(QuitMode::Explicit);
    // Finder, Spotlight or the Dock opening Skald.app while it runs, with no window of Skald's showing.
    let reopened = inbox.clone();
    application.on_reopen(move |_| {
        let _ = reopened.try_send(Message::Show);
    });
    application.run(move |cx: &mut App| {
        // No Dock icon and no app menu: Skald lives in the menu bar.
        cx.set_activation_policy(ActivationPolicy::Accessory);
        let started = told_apart(started);
        printer.say(Line::Started(started));
        let shell = Rc::new_cyclic(|this: &Weak<RefCell<Shell>>| {
            let acting = this.clone();
            let settings = SettingsWindow::new(
                move |action, cx| {
                    if let Some(shell) = acting.upgrade() {
                        shell.borrow_mut().on_settings_action(action, cx);
                    }
                },
                cx,
            );
            let mut screen = Screen::at_start();
            if target.is_some() {
                screen.can_update_itself();
            }
            RefCell::new(Shell {
                screen,
                overlay: Overlay::new(&Default::default(), cx),
                tray: None,
                settings,
                first_run: None,
                linked: None,
                launcher,
                running: Rc::clone(&running),
                quitting: false,
                paths,
                printer,
                tokens: Rc::default(),
                downloading: HashMap::new(),
                release_schedule: Schedule::new(SystemTime::now()),
                asking: None,
                target,
                staged: None,
                restart_wanted: false,
                restarting: false,
                last_take: Instant::now(),
                tried_idle_restart: false,
                asking_memory: false,
                ask_memory_again: false,
                inbox,
                this: this.clone(),
            })
        });
        // The first-run window, when it opens, opens in the settings window's place.
        match start {
            Start::Ready(ready, thread) => {
                *running.borrow_mut() = Some(thread);
                let mut shell = shell.borrow_mut();
                shell.on_ready(ready, cx);
                if let Some(tab) = opening_tab(started) {
                    shell.open_settings(Some(tab), cx);
                }
            }
            Start::FirstRun(first_run) => shell.borrow_mut().open_first_run(*first_run, cx),
        }

        // System takes Omarchy's current theme, which the windows' watch reads and follows (D-87).
        let desktop = skald_ui::omarchy_theme(cx);
        shell.borrow_mut().overlay.set_desktop_theme(desktop, cx);
        let following = Rc::clone(&shell);
        skald_ui::observe_omarchy_theme(cx, move |desktop, cx| {
            following
                .borrow_mut()
                .overlay
                .set_desktop_theme(desktop, cx);
        })
        .detach();

        let on_events = Rc::clone(&shell);
        cx.spawn(async move |cx| {
            while let Ok(event) = events.recv().await {
                cx.update(|cx| on_events.borrow_mut().on_event(event, cx));
            }
        })
        .detach();

        let on_inbox = Rc::clone(&shell);
        cx.spawn(async move |cx| {
            while let Ok(message) = arriving.recv().await {
                cx.update(|cx| on_inbox.borrow_mut().on_message(message, cx));
            }
        })
        .detach();

        // The first check waits until the start is long done, then the clock is looked at now and then. The
        // timer runs a second past the schedule's first wait, so the wall clock has passed it too.
        let checking = Rc::clone(&shell);
        cx.spawn(async move |cx| {
            cx.background_executor()
                .timer(skald_release::FIRST_AFTER + Duration::from_secs(1))
                .await;
            loop {
                cx.update(|_| checking.borrow_mut().look_for_release());
                cx.background_executor().timer(RELEASE_TICK).await;
            }
        })
        .detach();

        let idling = Rc::clone(&shell);
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor().timer(IDLE_TICK).await;
                cx.update(|cx| idling.borrow_mut().restart_if_idle(cx));
            }
        })
        .detach();

        let measuring = Rc::clone(&shell);
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor().timer(MEMORY_TICK).await;
                cx.update(|cx| {
                    let mut shell = measuring.borrow_mut();
                    if shell.settings.is_open() {
                        shell.look_at_memory(Duration::ZERO, cx);
                    }
                });
            }
        })
        .detach();

        let waited = Rc::clone(&running);
        let stopping = Rc::clone(&shell);
        cx.on_app_quit(move |_| {
            stopping.borrow().launcher.stop();
            if let Some(thread) = waited.borrow_mut().take() {
                let _ = thread.join();
            }
            stopping.borrow().install_at_quit();
            async {}
        })
        .detach();
    });
    let thread = left.borrow_mut().take();
    thread.map_or(Ok(()), |thread| thread.join().unwrap_or(Err(Exit::Stopped)))
}

/// Who started Skald. On a Mac the login item's start is told from the user's by the launch event, which is
/// the current one only while AppKit finishes launching, so this is asked then.
fn told_apart(started: Started) -> Started {
    #[cfg(target_os = "macos")]
    if started == Started::ByUser && crate::login::launched_as_login_item() {
        return Started::AtLogin;
    }
    started
}

/// The settings window's tab a start opens on, or `None` for a start that shows only the item (D-106).
fn opening_tab(started: Started) -> Option<Tab> {
    match started.shows() {
        Shows::Nothing => None,
        Shows::Settings => Some(Tab::General),
        Shows::About => Some(Tab::About),
    }
}

/// What reaches the main thread from elsewhere than the loop: the menu, downloads, the system's prompts.
#[derive(Debug)]
enum Message {
    Tray(TrayAction),
    Download(Download),
    /// The microphone's prompt was answered.
    Answered,
    /// What GitHub named as the newest release, or why it could not be asked.
    Release(Result<Release, skald_release::Error>),
    /// `skald version check` over the socket: check as «Se etter ny versjon nå» does, and reply.
    CheckByHand(CheckReply),
    /// The newer release downloaded, checked and staged, or why not (D-99).
    Update {
        version: Version,
        result: Result<Staged, UpdateError>,
    },
    /// What the system said of the memory the model computes in (D-111).
    Memory(Option<Memory>),
    /// Skald was started again, or Skald.app opened, while it runs (D-106).
    Show,
}

/// How far a model's download has come, as its thread reports it.
#[derive(Debug)]
enum Download {
    Event {
        model: &'static str,
        event: skald_models::Event,
    },
    Ended {
        model: &'static str,
        result: Result<(), skald_models::Error>,
    },
}

/// The first-run window and what it shows.
struct Window {
    window: FirstRunWindow,
    first_run: FirstRun,
}

/// The running loop as the screen reaches it once it is ready.
struct Linked {
    control: Arc<Control>,
    worker: WorkerHandle,
}

/// A check of GitHub under way.
#[derive(Default)]
struct Asking {
    /// The user asked for it, or for one while it ran, so Om says what came of it (D-105).
    by_hand: bool,
    /// The commands waiting for its answer.
    replies: Vec<CheckReply>,
}

struct Shell {
    screen: Screen,
    overlay: Overlay,
    tray: Option<Tray>,
    settings: SettingsWindow,
    first_run: Option<Window>,
    linked: Option<Linked>,
    launcher: Launcher,
    running: Running,
    /// The user asked to quit, so the loop's end is the app's.
    quitting: bool,
    paths: Paths,
    printer: Printer,
    /// Token counts the model gave, by text, so the meter asks it once per text.
    tokens: Rc<RefCell<HashMap<String, usize>>>,
    /// The downloads running, by model id, with how to stop each and how much has arrived.
    downloading: HashMap<String, (Cancel, u64)>,
    /// When GitHub is next asked for the newest release.
    release_schedule: Schedule,
    /// The check of GitHub under way, if one is.
    asking: Option<Asking>,
    /// Where this Skald replaces itself; `None` where it cannot (D-99).
    target: Option<Target>,
    /// The newer release, downloaded, checked and staged beside the installed build.
    staged: Option<Staged>,
    /// «Start på nytt» was asked during a take, and happens when it ends.
    restart_wanted: bool,
    /// The staged build is in place and starts once this one has ended, so the quit installs nothing.
    restarting: bool,
    /// When a take last ran, or when Skald started if none has.
    last_take: Instant,
    /// Skald restarts by itself once per staged update; a restart that failed is not tried again.
    tried_idle_restart: bool,
    /// The system is being asked for its memory, and answers with [`Message::Memory`].
    asking_memory: bool,
    /// It was to be asked meanwhile, so the answer may be from before the model came or went: it is asked again.
    ask_memory_again: bool,
    inbox: async_channel::Sender<Message>,
    this: Weak<RefCell<Shell>>,
}

impl Shell {
    fn on_event(&mut self, event: Event, cx: &mut App) {
        if event == Event::Stopped {
            self.on_stopped(cx);
            return;
        }
        if let Event::HoldKeyCaptured(Some(key)) = &event {
            self.change(&Change::HoldKey(key.clone()), cx);
        }
        if let Event::ModelLoaded(_) = &event {
            // Counted by the model before, whose tokenizer may count otherwise.
            self.tokens.borrow_mut().clear();
        }
        if let Some(window) = &mut self.first_run
            && window.first_run.model.test != TestDictation::NotStarted
            && let Some(test) = screen::test_dictation(&event)
        {
            window.first_run.model.test = test;
            window.window.update(&window.first_run.model, cx);
        }
        let memory_after = match &event {
            Event::ModelLoaded(_) | Event::Ended { .. } => Some(Duration::ZERO),
            Event::ModelFreed => Some(MEMORY_SETTLES),
            _ => None,
        };
        let changed = self.screen.apply(event);
        self.carry_out(changed, cx);
        if let Some(wait) = memory_after {
            self.look_at_memory(wait, cx);
        }
        if self.screen.taking() {
            self.last_take = Instant::now();
        } else if self.restart_wanted {
            self.restart_now(Started::ToUpdate, cx);
        }
    }

    fn on_message(&mut self, message: Message, cx: &mut App) {
        match message {
            Message::Tray(action) => self.on_tray_action(action, cx),
            Message::Download(download) => self.on_download(download, cx),
            Message::Answered => {
                if let Some(window) = &mut self.first_run {
                    window.window.prompt_answered(cx);
                }
            }
            Message::Release(result) => self.on_release(result, cx),
            Message::CheckByHand(reply) => self.check_by_hand(Some(reply), cx),
            Message::Update { version, result } => self.on_update(version, result, cx),
            Message::Memory(memory) => {
                self.asking_memory = false;
                let changed = self.screen.set_memory(memory);
                self.carry_out(changed, cx);
                if std::mem::take(&mut self.ask_memory_again) {
                    self.look_at_memory(Duration::ZERO, cx);
                }
            }
            Message::Show => self.show(cx),
        }
    }

    /// Asks the system for the memory the model computes in once `wait` is over, away from the main thread. While
    /// it is being asked already, it is asked again after that.
    fn look_at_memory(&mut self, wait: Duration, cx: &App) {
        if std::mem::replace(&mut self.asking_memory, true) {
            self.ask_memory_again = true;
            return;
        }
        let inbox = self.inbox.clone();
        let executor = cx.background_executor().clone();
        cx.background_executor()
            .spawn(async move {
                if !wait.is_zero() {
                    executor.timer(wait).await;
                }
                let _ = inbox.try_send(Message::Memory(skald_engine::memory()));
            })
            .detach();
    }

    /// Skald was started again while it runs: the first-run window comes to the front while it is open, and
    /// otherwise the settings window opens on Generelt, or comes to the front on the tab it shows (D-106).
    fn show(&mut self, cx: &mut App) {
        if let Some(window) = &mut self.first_run {
            window.window.show(&window.first_run.model, cx);
            return;
        }
        self.open_settings(None, cx);
    }

    /// GitHub's answer: a newer release shows in Om and the menu and is downloaded where Skald updates
    /// itself; a failure is a line in the terminal. A check asked for by hand also says what came of it
    /// beside its button, and the commands waiting get the answer (D-105).
    fn on_release(&mut self, result: Result<Release, skald_release::Error>, cx: &mut App) {
        let asked = self.asking.take().unwrap_or_default();
        let answer = match result {
            Ok(release) => {
                let page = release.page();
                let version = release.version.to_string();
                let (changed, news) = self.screen.release_found(release, asked.by_hand);
                if news {
                    self.printer.say(Line::NewVersion { version, page });
                }
                self.carry_out(changed, cx);
                self.start_update(cx);
                Ok(())
            }
            Err(error) => {
                self.printer
                    .say(Line::ReleaseCheckFailed(error.to_string()));
                Err(error)
            }
        };
        if asked.by_hand {
            let changed = self.screen.answered_by_hand_with(answer.is_ok());
            self.carry_out(changed, cx);
        }
        let reply = answer
            .map(|()| self.screen.version_check())
            .map_err(crate::check::no_answer);
        for waiting in asked.replies {
            let _ = waiting.send(reply.clone());
        }
    }

    /// Asks GitHub for the newest release when the switch that rules here is on, a check is due and none is
    /// under way (D-107).
    fn look_for_release(&mut self) {
        let now = SystemTime::now();
        if self.asking.is_some() || !self.release_schedule.due(now, self.screen.checks_daily()) {
            return;
        }
        self.ask_github(Asking::default());
    }

    /// «Se etter ny versjon nå», or `skald version check` with its `reply`: asks GitHub at once, switch or
    /// not, unless a check is under way, whose answer it then waits for (D-105).
    fn check_by_hand(&mut self, reply: Option<CheckReply>, cx: &mut App) {
        let changed = self.screen.asking_by_hand();
        self.carry_out(changed, cx);
        match &mut self.asking {
            Some(asking) => {
                asking.by_hand = true;
                asking.replies.extend(reply);
            }
            None => self.ask_github(Asking {
                by_hand: true,
                replies: reply.into_iter().collect(),
            }),
        }
    }

    /// Asks GitHub for the newest release on a thread of its own, and counts it as the day's check. It never
    /// downloads anything.
    fn ask_github(&mut self, asking: Asking) {
        self.release_schedule.checked(SystemTime::now());
        self.asking = Some(asking);
        let inbox = self.inbox.clone();
        let started = thread::Builder::new()
            .name("skald-release-check".into())
            .spawn(move || {
                let latest = Checker::new(env!("CARGO_PKG_VERSION")).latest();
                let _ = inbox.send_blocking(Message::Release(latest));
            });
        if let Err(error) = started {
            // Answered as any failed check, so a check asked for by hand is not left asking.
            let _ = self
                .inbox
                .try_send(Message::Release(Err(skald_release::Error::Connection(
                    error.to_string(),
                ))));
        }
    }

    /// Downloads the newer release on a thread of its own, where Skald updates itself with its switch on or
    /// «Oppdater nå» clicked, and has no release downloaded or downloading (D-99, D-107). A release newer
    /// than the one staged waits for the restart, so the staged folder never changes while a quit may swap
    /// it in.
    fn start_update(&mut self, cx: &mut App) {
        let (Some(target), Some(release)) = (&self.target, self.screen.new_release()) else {
            return;
        };
        if !self.screen.downloads() {
            return;
        }
        let version = release.version.clone();
        let busy = matches!(
            self.screen.updating(),
            Some(Updating::Downloading(_) | Updating::Ready(_))
        );
        // A staged build whose swap failed stays for the quit and the next start to try again.
        if busy || self.staged.is_some() {
            return;
        }
        let target = target.clone();
        let inbox = self.inbox.clone();
        let downloading = version.clone();
        let started = thread::Builder::new()
            .name("skald-update".into())
            .spawn(move || {
                let updater = Updater::new(
                    skald_release::Downloader::new(env!("CARGO_PKG_VERSION")),
                    Keys::built_in(),
                );
                let result = updater.stage(&target, &downloading);
                let _ = inbox.send_blocking(Message::Update {
                    version: downloading,
                    result,
                });
            });
        let updating = match started {
            Ok(_) => Updating::Downloading(version),
            Err(error) => {
                self.printer.say(Line::UpdateFailed(error.to_string()));
                Updating::Failed(version)
            }
        };
        let changed = self.screen.set_updating(updating);
        self.carry_out(changed, cx);
    }

    /// The download's end. What arrives after the user turned updating off is deleted, unless they asked for
    /// it with «Oppdater nå».
    fn on_update(&mut self, version: Version, result: Result<Staged, UpdateError>, cx: &mut App) {
        let awaited = self.screen.downloads()
            && matches!(self.screen.updating(), Some(Updating::Downloading(wanted)) if *wanted == version);
        let updating = match result {
            Ok(staged) if awaited => {
                self.printer.say(Line::UpdateReady(version.to_string()));
                self.staged = Some(staged);
                self.tried_idle_restart = false;
                Updating::Ready(version)
            }
            Ok(_) => {
                self.staged = None;
                if let Some(target) = &self.target {
                    skald_release::discard(target);
                }
                return;
            }
            Err(error) => {
                self.printer.say(Line::UpdateFailed(error.to_string()));
                if !awaited {
                    return;
                }
                Updating::Failed(version)
            }
        };
        let changed = self.screen.set_updating(updating);
        self.carry_out(changed, cx);
    }

    /// Updating by itself was turned on or off. Turned on, a newer release known is downloaded; turned off,
    /// nothing is downloaded, and a release that was is deleted, unless the user asked for it with
    /// «Oppdater nå» (D-107).
    fn self_update_switched(&mut self, cx: &mut App) {
        if self.screen.downloads() {
            self.start_update(cx);
            return;
        }
        if let (Some(target), Some(_)) = (&self.target, self.staged.take()) {
            skald_release::discard(target);
        }
        let changed = self.screen.set_updating(Updating::Idle);
        self.carry_out(changed, cx);
    }

    /// «Oppdater nå» in Om: the release known is downloaded, checked and staged as the switch would, with the
    /// switch off (D-107).
    fn update_now(&mut self, cx: &mut App) {
        let changed = self.screen.update_now();
        self.carry_out(changed, cx);
        self.start_update(cx);
    }

    /// «Start på nytt» in Om or the menu: now, or when the take running ends.
    fn restart_to_update(&mut self, cx: &mut App) {
        if self.staged.is_none() {
            return;
        }
        if self.screen.taking() {
            self.restart_wanted = true;
        } else {
            self.restart_now(Started::ToUpdate, cx);
        }
    }

    /// The staged build takes this one's place and starts once the app has quit, as `started`: on Om when the
    /// user asked for it, quietly when Skald restarts by itself (D-106).
    fn restart_now(&mut self, started: Started, cx: &mut App) {
        self.restart_wanted = false;
        let (Some(target), Some(staged)) = (&self.target, &self.staged) else {
            return;
        };
        let version = staged.version.clone();
        let updating = match update::restart(target, staged, started) {
            Ok(()) => {
                self.restarting = true;
                self.staged = None;
                self.quit(cx);
                return;
            }
            Err(Restart::NotSwapped(reason)) => {
                self.printer.say(Line::UpdateFailed(reason));
                Updating::Failed(version)
            }
            // The new build is in place and starts the next time Skald does; this one runs on meanwhile.
            Err(Restart::NotStarted(reason)) => {
                self.printer.say(Line::UpdateFailed(reason));
                self.staged = None;
                Updating::Idle
            }
        };
        let changed = self.screen.set_updating(updating);
        self.carry_out(changed, cx);
    }

    /// Restarts into the staged build when nobody would notice (D-99), once per staged build.
    fn restart_if_idle(&mut self, cx: &mut App) {
        if self.staged.is_none() || self.tried_idle_restart || self.restarting || self.quitting {
            return;
        }
        let moment = Moment {
            taking: self.screen.taking(),
            since_take: self.last_take.elapsed(),
            since_input: skald_input::since_input(),
            window_open: self.settings.is_open() || self.first_run.is_some(),
            model_busy: !self.downloading.is_empty() || self.screen.loading_model(),
        };
        if skald_release::quiet(&moment) {
            self.tried_idle_restart = true;
            self.restart_now(Started::ByItself, cx);
        }
    }

    /// As the app quits, the staged build takes this one's place, unless a restart has put it there.
    fn install_at_quit(&self) {
        if self.restarting {
            return;
        }
        if let (Some(target), Some(staged)) = (&self.target, &self.staged)
            && let Err(error) = skald_release::swap(target, staged)
        {
            self.printer.say(Line::UpdateFailed(error.to_string()));
        }
    }

    /// The loop is ready: the menu bar item appears, unless the first run is still open.
    fn on_ready(&mut self, ready: Ready, cx: &mut App) {
        // `skald version check` checks as Om's button does, so what it finds shows here too (D-105).
        let inbox = self.inbox.clone();
        ready
            .control
            .check_through(move |reply| inbox.try_send(Message::CheckByHand(reply)).is_ok());
        let inbox = self.inbox.clone();
        ready
            .control
            .show_through(move || inbox.try_send(Message::Show).is_ok());
        self.linked = Some(Linked {
            control: ready.control,
            worker: ready.worker,
        });
        if self.first_run.is_none() {
            self.show_tray();
        }
        self.refresh_settings(cx);
    }

    fn show_tray(&mut self) {
        if self.tray.is_some() {
            return;
        }
        let inbox = self.inbox.clone();
        match Tray::new(&self.screen.tray(), move |action| {
            // AppKit calls this outside any GPUI update, so the action waits for the inbox's task.
            let _ = inbox.try_send(Message::Tray(action));
        }) {
            Ok(tray) => self.tray = Some(tray),
            Err(error) => self
                .printer
                .say(Line::NoMenuBarItem(say::tray_reason(&error))),
        }
    }

    /// Starts the loop, and hands the screen its running Skald once it is ready.
    fn start_loop(&mut self, cx: &mut App) {
        if self.running.borrow().is_some() {
            return;
        }
        let (thread, readied) = match self.launcher.start() {
            Ok(started) => started,
            Err(exit) => {
                self.loop_failed(exit, cx);
                return;
            }
        };
        *self.running.borrow_mut() = Some(thread);
        let this = self.this.clone();
        cx.spawn(async move |cx| {
            if let Ok(ready) = readied.recv().await {
                cx.update(|cx| {
                    if let Some(shell) = this.upgrade() {
                        shell.borrow_mut().on_ready(ready, cx);
                    }
                });
            }
        })
        .detach();
    }

    /// The loop has stopped and dropped the model. While the first run is open its test says why; else
    /// the app quits, or on an error says why and exits with it.
    fn on_stopped(&mut self, cx: &mut App) {
        let thread = self.running.borrow_mut().take();
        let result = thread.map_or(Ok(()), |thread| thread.join().unwrap_or(Err(Exit::Stopped)));
        self.linked = None;
        if self.quitting {
            cx.quit();
            return;
        }
        match result {
            Err(exit) if self.first_run.is_some() => self.loop_failed(exit, cx),
            Ok(()) => cx.quit(),
            Err(exit) => {
                eprintln!("{exit}");
                app::open_settings_for(&exit);
                std::process::exit(i32::from(exit.code()));
            }
        }
    }

    fn loop_failed(&mut self, exit: Exit, cx: &mut App) {
        self.printer.say(Line::LoopStopped(exit.to_string()));
        if let Some(window) = &mut self.first_run {
            window.first_run.model.test =
                TestDictation::Failed(TestFailure::Stopped(exit.to_string()));
            window.window.update(&window.first_run.model, cx);
        }
    }

    fn open_first_run(&mut self, first_run: FirstRun, cx: &mut App) {
        let acting = self.this.clone();
        let mut window = FirstRunWindow::new(
            permissions::checks(),
            move |action, cx| {
                if let Some(shell) = acting.upgrade() {
                    shell.borrow_mut().on_first_run_action(action, cx);
                }
            },
            cx,
        );
        window.show(&first_run.model, cx);
        self.first_run = Some(Window { window, first_run });
    }

    fn on_first_run_action(&mut self, action: FirstRunAction, cx: &mut App) {
        match action {
            FirstRunAction::StartDownload => {
                if let Some(window) = &mut self.first_run {
                    let size = window.first_run.model.model.size;
                    window.first_run.model.download.start(size);
                    window.window.update(&window.first_run.model, cx);
                    let id = window.first_run.model_id;
                    self.download(id, cx);
                }
            }
            FirstRunAction::CancelDownload => {
                if let Some(window) = &mut self.first_run {
                    if let Some((cancel, _)) = self.downloading.get(window.first_run.model_id) {
                        cancel.cancel();
                    }
                    window.first_run.model.download.stopping();
                    window.window.update(&window.first_run.model, cx);
                }
            }
            FirstRunAction::RequestAccess(permission) => {
                let inbox = self.inbox.clone();
                permissions::request(permission, move || {
                    let _ = inbox.try_send(Message::Answered);
                });
            }
            FirstRunAction::OpenSettings(permission) => permissions::open_settings(permission),
            FirstRunAction::RunTest => {
                if let Some(window) = &mut self.first_run {
                    window.first_run.model.test = if self.running.borrow().is_some() {
                        TestDictation::Listening
                    } else {
                        TestDictation::Loading
                    };
                    window.window.update(&window.first_run.model, cx);
                }
                self.start_loop(cx);
            }
            FirstRunAction::Language(language) => {
                if let Some(window) = &mut self.first_run {
                    window.first_run.model.language = language;
                    window.window.update(&window.first_run.model, cx);
                }
            }
            FirstRunAction::StartAtLogin(on) => {
                if let Some(window) = &mut self.first_run
                    && let Some(welcome) = &mut window.first_run.model.welcome
                {
                    welcome.start_at_login = on;
                    window.window.update(&window.first_run.model, cx);
                }
            }
            FirstRunAction::WelcomeDone => self.welcome_done(cx),
            FirstRunAction::ChooseModel(id) => self.choose_first_run_model(id, cx),
            FirstRunAction::Done => self.first_run_done(cx),
            FirstRunAction::Closed => {
                if self.can_take_dictation() {
                    self.first_run_done(cx);
                } else {
                    self.quit(cx);
                }
            }
        }
    }

    /// The user went on from the welcome step: its Skriftspråk and start at login are written, and the
    /// step counts as done. Going back and on again writes them again.
    fn welcome_done(&mut self, cx: &mut App) {
        let Some(window) = &mut self.first_run else {
            return;
        };
        let Some(welcome) = &mut window.first_run.model.welcome else {
            return;
        };
        welcome.done = true;
        let changes = welcome_changes(window.first_run.model.language, welcome.start_at_login);
        window.window.update(&window.first_run.model, cx);
        self.first_run_change(&changes, cx);
    }

    /// Another model was chosen in the first run: the configuration names it, and the window shows what of
    /// it is on disk, so «Last ned» fetches it. Refused while a download runs, as the window refuses it.
    fn choose_first_run_model(&mut self, id: &'static str, cx: &mut App) {
        let Some(model) = skald_models::find(id) else {
            return;
        };
        let (Some(card), Some(status)) =
            (ModelCard::of(model), model.status(&self.paths.models_dir()))
        else {
            return;
        };
        let Some(window) = &mut self.first_run else {
            return;
        };
        if window.first_run.model_id == model.id || !window.first_run.model.can_choose_model() {
            return;
        }
        window.first_run.model_id = model.id;
        window.first_run.model.choose_model(card, status);
        window.window.update(&window.first_run.model, cx);
        self.first_run_change(&[Change::Model(model.id.to_owned())], cx);
    }

    /// Writes what the first-run window chose: through the running Skald once the test has started it, as
    /// the settings window does, and else to the file as `skald config set` does while no Skald runs. The
    /// loop reads the file when it starts.
    fn first_run_change(&mut self, changes: &[Change], cx: &mut App) {
        if self.linked.is_some() {
            self.change_all(changes, cx);
            return;
        }
        let machine = LocalMachine::new(self.paths.clone());
        if let Err(error) = apply_all(changes, &Offline::new(&self.paths, &machine)) {
            self.printer.say(Line::SettingNotChanged(error.message));
        }
    }

    /// The window has closed itself: the loop starts if the test has not started it, and the menu bar
    /// item appears once it is ready.
    fn first_run_done(&mut self, cx: &mut App) {
        self.first_run = None;
        if self.linked.is_some() {
            self.show_tray();
        } else {
            self.start_loop(cx);
        }
    }

    /// The model is in place and checked, and every permission is granted, as the first run asks.
    fn can_take_dictation(&self) -> bool {
        let Some(window) = &self.first_run else {
            return true;
        };
        let checks = permissions::checks();
        window.first_run.model.download == FirstRunDownload::Ready
            && (checks.microphone)() == skald_firstrun::Access::Granted
            && (checks.accessibility)()
    }

    /// Ends the app: the loop stops first and the app quits once it has; without a loop, at once.
    fn quit(&mut self, cx: &mut App) {
        self.quitting = true;
        if self.running.borrow().is_some() {
            self.launcher.stop();
        } else {
            cx.quit();
        }
    }

    fn carry_out(&mut self, changed: screen::Changed, cx: &mut App) {
        if changed.theme {
            self.overlay.set_theme(self.screen.theme(), cx);
        }
        if changed.hold_key {
            self.overlay.set_hold_key(self.screen.hold_key(), cx);
        }
        if changed.language {
            // The menu and the settings window follow through their models below (D-66).
            let language = self.screen.language();
            self.overlay.set_language(language, cx);
            if let Some(window) = &mut self.first_run {
                window.first_run.model.language = language;
                window.window.update(&window.first_run.model, cx);
            }
        }
        for pill in changed.pills {
            match pill {
                Pill::Record { hands_free: false } => self.overlay.record(cx),
                Pill::Record { hands_free: true } => self.overlay.record_hands_free(cx),
                Pill::Level(dbfs) => self.overlay.level(dbfs, cx),
                Pill::Release => self.overlay.release(cx),
                Pill::ReleaseBeforeModel => self.overlay.release_before_model(cx),
                Pill::ModelLoaded => self.overlay.model_loaded(cx),
                Pill::Inserted(text) => self.overlay.inserted(&text, cx),
                Pill::HeardNothing(microphone) => self.overlay.heard_nothing(&microphone, cx),
                Pill::NotInserted => self.overlay.not_inserted(cx),
                Pill::AdministratorWindow => self.overlay.administrator_window(cx),
                Pill::TranscriptionFailed => self.overlay.transcription_failed(cx),
                Pill::NoMicrophone => self.overlay.no_microphone(cx),
                Pill::MicrophoneNotOpened(microphone) => {
                    self.overlay.microphone_not_opened(&microphone, cx);
                }
                Pill::MicrophoneChanged(microphone) => {
                    self.overlay.microphone_changed(&microphone, cx);
                }
                Pill::Cancel => self.overlay.cancel(cx),
            }
        }
        if let Some(tray) = &mut self.tray {
            tray.update(&self.screen.tray());
        }
        if changed.release_check {
            self.look_for_release();
        }
        if changed.self_update {
            self.self_update_switched(cx);
        }
        if changed.settings {
            self.refresh_settings(cx);
        }
    }

    fn on_tray_action(&mut self, action: TrayAction, cx: &mut App) {
        if let Some(change) = screen::change_for(&action) {
            self.change(&change, cx);
            return;
        }
        match action {
            TrayAction::CopyText(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            TrayAction::FreeMemory => self.free_memory(),
            TrayAction::LoadModel => self.load_model(),
            TrayAction::OpenSettings => self.open_settings(None, cx),
            TrayAction::OpenAbout => self.open_settings(Some(Tab::About), cx),
            TrayAction::RestartToUpdate => self.restart_to_update(cx),
            TrayAction::Quit => self.quit(cx),
            TrayAction::PinMicrophone(_)
            | TrayAction::UnpinMicrophone
            | TrayAction::SetLanguage(_) => {}
        }
    }

    fn on_settings_action(&mut self, action: SettingsAction, cx: &mut App) {
        match action {
            SettingsAction::Change(change) => self.change(&change, cx),
            SettingsAction::DownloadModel(id) => self.download(&id, cx),
            SettingsAction::StopDownload(id) => {
                if let Some((cancel, _)) = self.downloading.get(&id) {
                    cancel.cancel();
                }
            }
            SettingsAction::DeleteModel(id) => self.delete_model(&id, cx),
            SettingsAction::FreeMemory => self.free_memory(),
            SettingsAction::LoadModel => self.load_model(),
            SettingsAction::PlaySounds(set) => Player::new(self.paths.sounds_dir()).preview(&set),
            SettingsAction::CaptureHoldKey(on) => {
                self.screen.capture_hold_key(on);
                self.launcher.capture(on);
                self.refresh_settings(cx);
            }
            SettingsAction::CorrectHistory {
                unix_ms,
                before,
                after,
            } => {
                if let Some(linked) = &self.linked {
                    linked.worker.correct_history(unix_ms, before, after);
                }
            }
            SettingsAction::ClearHistory => {
                if let Some(linked) = &self.linked {
                    linked.worker.clear_history();
                }
            }
            SettingsAction::RestartToUpdate => self.restart_to_update(cx),
            SettingsAction::UpdateNow => self.update_now(cx),
            SettingsAction::CheckForNewVersion => self.check_by_hand(None, cx),
        }
    }

    /// «Frigjør minnet»: the loop tells when the model has gone (D-111).
    fn free_memory(&self) {
        if let Some(linked) = &self.linked {
            linked.worker.free();
        }
    }

    /// «Last inn nå» in the settings window, «Last inn talemodellen nå» in the menu.
    fn load_model(&self) {
        if let Some(linked) = &self.linked {
            linked.worker.wake();
        }
    }

    /// Writes the change to the configuration file, only if it changes anything (D-19), and shows the
    /// result at once; the loop takes it in within a tenth of a second.
    fn change(&mut self, change: &Change, cx: &mut App) {
        self.change_all(std::slice::from_ref(change), cx);
    }

    /// Writes the changes as one, as [`Shell::change`] writes one.
    fn change_all(&mut self, changes: &[Change], cx: &mut App) {
        let Some(linked) = &self.linked else {
            return;
        };
        let control = linked.control.as_ref();
        match apply_all(changes, control).and_then(|()| control.config()) {
            Ok(config) => {
                let changed = self.screen.set_config(Arc::new(config));
                self.carry_out(changed, cx);
            }
            Err(error) => self.printer.say(Line::SettingNotChanged(error.message)),
        }
    }

    /// Opens the settings window, on `tab` when one is given.
    fn open_settings(&mut self, tab: Option<Tab>, cx: &mut App) {
        // What the button said last time stays with the window it was said in.
        if !self.settings.is_open() {
            self.screen.forget_answer_by_hand();
        }
        let model = self.settings_model();
        self.settings.show(&model, tab, cx);
        cx.activate(true);
    }

    fn refresh_settings(&mut self, cx: &mut App) {
        let model = self.settings_model();
        self.settings.update(&model, cx);
    }

    fn settings_model(&self) -> skald_settings::SettingsModel {
        let downloading = self
            .downloading
            .iter()
            .map(|(id, (_, received))| (id.clone(), *received))
            .collect();
        let models = screen::model_states(&self.paths.models_dir(), &downloading);
        self.screen.settings(models, self.token_counter())
    }

    /// Counts with the loaded model's tokenizer, once per text, in the form the model is given Kenningar
    /// and against its limit; `None` while the model loads. It answers at once, also while a take is
    /// transcribed, so the main thread never waits for the pipeline.
    fn token_counter(&self) -> Option<TokenCounter> {
        let counter = self.linked.as_ref()?.worker.counter()?;
        let (form, limit) = (counter.form, counter.limit);
        let counted = Rc::clone(&self.tokens);
        let count = move |text: &str| {
            if let Some(&tokens) = counted.borrow().get(text) {
                return tokens;
            }
            let Some(tokens) = counter.count(text) else {
                return 0;
            };
            counted.borrow_mut().insert(text.to_owned(), tokens);
            tokens
        };
        Some(TokenCounter::new(limit, count).with_form(form))
    }

    /// Fetches the model on a thread of its own, from where an earlier download stopped, or checks a file
    /// already there.
    fn download(&mut self, id: &str, cx: &mut App) {
        let Some(model) = skald_models::find(id) else {
            return;
        };
        let Some(file) = model.file() else {
            return;
        };
        if self.downloading.contains_key(model.id) {
            return;
        }
        let models_dir = self.paths.models_dir();
        let received = match model.status(&models_dir) {
            Some(Status::Partial { received }) => received,
            _ => 0,
        };
        let cancel = Cancel::new();
        self.downloading
            .insert(model.id.to_owned(), (cancel.clone(), received));
        let dir = model.dir(&models_dir);
        let inbox = self.inbox.clone();
        let started = thread::Builder::new()
            .name("skald-download".into())
            .spawn(move || {
                let result = Downloader::new().download(file, &dir, &cancel, |event| {
                    let _ = inbox.send_blocking(Message::Download(Download::Event {
                        model: model.id,
                        event,
                    }));
                });
                let _ = inbox.send_blocking(Message::Download(Download::Ended {
                    model: model.id,
                    result: result.map(|_| ()),
                }));
            });
        if let Err(error) = started {
            self.downloading.remove(model.id);
            self.printer.say(Line::DownloadFailed {
                model: model.name,
                reason: error.to_string(),
            });
        }
        self.refresh_settings(cx);
    }

    /// «Slett»: deletes what is on disk of the model, downloaded or part of a download. The model the
    /// configuration names or that is loading stays, and so does one downloading, whatever the window
    /// last showed (D-117).
    fn delete_model(&mut self, id: &str, cx: &mut App) {
        let Some(model) = skald_models::find(id) else {
            return;
        };
        if self.screen.uses_model(model.id) || self.downloading.contains_key(model.id) {
            return;
        }
        match model.remove(&self.paths.models_dir()) {
            Ok(()) => self.printer.say(Line::ModelDeleted(model.name)),
            Err(error) => self.printer.say(Line::ModelNotDeleted {
                model: model.name,
                reason: error.to_string(),
            }),
        }
        self.refresh_settings(cx);
    }

    fn on_download(&mut self, download: Download, cx: &mut App) {
        let first_run = self
            .first_run
            .as_mut()
            .filter(|window| window.first_run.model_id == download.model());
        match download {
            Download::Event { model, event } => {
                if let skald_models::Event::Progress { received, .. } = event
                    && let Some((_, arrived)) = self.downloading.get_mut(model)
                {
                    *arrived = received;
                }
                if let Some(window) = first_run {
                    window.first_run.model.download.event(event, Instant::now());
                    window.window.update(&window.first_run.model, cx);
                }
            }
            Download::Ended { model, result } => {
                self.downloading.remove(model);
                if let Some(window) = first_run {
                    window.first_run.model.download.finish(&result);
                    window.window.update(&window.first_run.model, cx);
                }
                let name = skald_models::find(model).map_or(model, |model| model.name);
                match result {
                    Ok(()) => self.printer.say(Line::Downloaded(name)),
                    Err(skald_models::Error::Cancelled) => {}
                    Err(error) => self.printer.say(Line::DownloadFailed {
                        model: name,
                        reason: error.to_string(),
                    }),
                }
            }
        }
        self.refresh_settings(cx);
    }
}

impl Download {
    fn model(&self) -> &'static str {
        match self {
            Download::Event { model, .. } | Download::Ended { model, .. } => model,
        }
    }
}

/// Applies a change from the menu or the settings window to the configuration file, as `skald` does.
#[cfg(test)]
fn apply(change: &Change, skald: &dyn Skald) -> Result<(), skald_control::Error> {
    apply_all(std::slice::from_ref(change), skald)
}

/// Applies the changes to the configuration file in one write, as `skald` does, and only if they change
/// anything (D-19).
fn apply_all(changes: &[Change], skald: &dyn Skald) -> Result<(), skald_control::Error> {
    skald.change_config(&mut |config| {
        for change in changes {
            change.apply(config);
        }
        Ok(())
    })
}

/// What going on from the first run's welcome step writes: the two settings Generelt holds them as.
fn welcome_changes(language: Language, start_at_login: bool) -> [Change; 2] {
    [
        Change::Language(language),
        Change::StartAtLogin(start_at_login),
    ]
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::mpsc;

    use skald_core::Config;
    use skald_core::state::State;
    use skald_input::Inserted;

    use super::*;
    use crate::control::Settings;
    use crate::files::tests::Scratch;
    use crate::pipeline::Worker;
    use crate::pipeline::tests::{FakeInserter, FakeModel, quiet};

    #[test]
    fn the_user_s_start_opens_generelt_the_restart_they_asked_for_om_and_the_rest_nothing() {
        assert_eq!(opening_tab(Started::ByUser), Some(Tab::General));
        assert_eq!(opening_tab(Started::ToUpdate), Some(Tab::About));
        assert_eq!(opening_tab(Started::AtLogin), None);
        assert_eq!(opening_tab(Started::ByItself), None);
        assert_eq!(told_apart(Started::ByItself), Started::ByItself);
        assert_eq!(
            told_apart(Started::ByUser),
            Started::ByUser,
            "a test has no launch event"
        );
    }

    #[test]
    fn the_welcome_writes_its_choices_as_skald_config_set_does_while_no_skald_runs() {
        let scratch = Scratch::new("shell-welcome");
        let paths = Paths::in_one_folder(&scratch.0);
        let machine = LocalMachine::new(paths.clone());
        let offline = Offline::new(&paths, &machine);

        // The defaults change nothing, so no file is made (D-19).
        apply_all(&welcome_changes(Language::Bokmal, false), &offline).unwrap();
        assert!(!paths.config_file().exists());

        apply_all(&welcome_changes(Language::Nynorsk, true), &offline).unwrap();
        let config = crate::files::read_config(&paths.config_file()).unwrap();
        assert_eq!(config.language, Language::Nynorsk);
        assert!(config.start_at_login);
        assert_eq!(config.model, skald_core::config::DEFAULT_MODEL);

        apply_all(&[Change::Model("nb-asr-bokfink".into())], &offline).unwrap();
        let config = crate::files::read_config(&paths.config_file()).unwrap();
        assert_eq!(config.model, "nb-asr-bokfink");
        assert_eq!(config.language, Language::Nynorsk, "kept");
    }

    #[test]
    fn a_change_from_the_menu_or_the_window_writes_the_file_once_and_tells_the_loop() {
        let scratch = Scratch::new("shell-change");
        let paths = Paths::in_one_folder(&scratch.0);
        let (events, _) = mpsc::channel();
        let worker = Worker::spawn(
            "fake".into(),
            |_: &str| Ok(FakeModel::new([])),
            FakeInserter::answering(Ok(Inserted::PreviousRestored)),
            quiet(),
            State::default(),
            paths.state_file(),
            events,
        )
        .unwrap();
        let settings = Arc::new(Settings::new(Arc::new(Config::default())));
        let control = Control::new(paths.clone(), Arc::clone(&settings), worker.handle(), true);

        let menu = screen::change_for(&TrayAction::SetLanguage(Language::Nynorsk)).unwrap();
        apply(&menu, &control).unwrap();
        let written = fs::read_to_string(paths.config_file()).unwrap();
        assert!(written.contains("language = \"nynorsk\""), "{written}");
        assert!(settings.take_written());
        assert_eq!(control.config().unwrap().language, Language::Nynorsk);

        // The same again changes nothing, so the file is left as it is (D-19).
        fs::write(paths.config_file(), format!("# kept\n{written}")).unwrap();
        apply(&Change::Language(Language::Nynorsk), &control).unwrap();
        assert!(
            fs::read_to_string(paths.config_file())
                .unwrap()
                .starts_with("# kept")
        );
        assert!(!settings.take_written());

        apply(&Change::PinMicrophone(Some("Yeti".into())), &control).unwrap();
        assert_eq!(
            control.config().unwrap().pinned_microphone.as_deref(),
            Some("Yeti")
        );
        worker.finish();
    }
}
