//! Opens the settings window with sample data and prints each action it sends. The example applies
//! them as the app would: a change goes into its configuration, «Last ned» runs a pretend download a
//! tenth of the model a second, a model chosen while it is missing is switched to once its pretend
//! download is done, «Bytt» corrects the history entry, and «Tøm historikken» empties it. Nothing is written to disk and nothing is
//! fetched. Closing the window ends it.
//!
//! ```sh
//! cargo run -p skald-settings --example settings
//! cargo run -p skald-settings --example settings -- --tab talemodell
//! ```
//!
//! `--tab generelt|talemodell|agenter|historikk|om` opens that tab. `--nynorsk` starts with Skriftspråk set
//! to nynorsk, so the window is in nynorsk (D-66), and `--switch` turns Skriftspråk between bokmål and
//! nynorsk every three seconds, as the menu would. `--ready` starts with NB-Whisper Large downloaded, as
//! after the first run, so only the other models, NB-Whisper Large Q5, NB-ASR Bokfink and Nordlyd 1.7B,
//! offer «Last ned».
//! `--want-bokfink` starts with NB-Whisper Large downloaded and NB-ASR Bokfink chosen while it is missing,
//! so its row offers the download. `--terms` counts Kenningar as for a model given the words alone, as
//! Bokfink and Nordlyd are. `--size 0|3|5|10` keeps that many
//! texts, and `--held` keeps none and holds one text that could not be inserted, as the app does until the
//! next take. `--compute metal|vulkan|cpu|none` sets what the model computes on, which Talemodell's badge and
//! Om show (D-91); Metal unless given. `--memory loaded|freed|loading|mac|unknown` sets whether the model lies
//! in memory and whose that is (D-111): a card's with 16 GB unless given, a Mac's with 48 GB, or not known.
//! «Frigjør minnet» and «Last inn nå» pretend to. `--linux` draws the hold key's field as on Linux on any system, for
//! right Ctrl, with the lines that bind it folded behind «Vis linjene» (D-94); on Linux it is drawn so
//! anyway.
//! `--omarchy` shows, with it, the hold key's line for Omarchy's Lua configuration in place of Hyprland's
//! own two (D-84). `--microphones <n>` lists that many microphones instead of the sample's four, the first
//! two in the order, so a Generelt taller than the window can be seen to scroll (D-94).
//! `--new-version homebrew|scoop|page` knows of a release 0.1.1 newer than this build, installed by
//! that package manager or by none, so Om tells of it and its tab carries the gold dot (D-98); nothing is
//! asked of GitHub. `--updating idle|downloading|ready|failed` makes it a Skald that replaces itself, with
//! «Oppdater Skald automatisk» in Om and that far with release 0.1.1 (D-99); nothing is downloaded.
//! `--updating none` makes it one that knows of no release.
//! `--switch-off` turns Om's one switch off, and a release known is then one the user found by hand; with
//! `--updating idle` Om offers «Oppdater nå», and a click pretends to download for three seconds and then has
//! the release ready with «Start på nytt» (D-107).
//! `--check asking|newest|newer|failed` opens with «Se etter ny versjon nå» that far: asking GitHub, or
//! answered that this build is the newest, that 0.1.3 is out, or that no answer came (D-105). A click on
//! the button pretends to ask for a second and a half and answers the same way, «newest» unless given;
//! nothing is asked of GitHub.
//! `--broken-config` shows the line above every tab that says the configuration file cannot be read (D-102).
//! Agenter looks at
//! this machine as the app does and installs the skill into the folder `skald skill install` uses, so give
//! it another one to try the button:
//! `CLAUDE_CONFIG_DIR=/tmp/claude cargo run -p skald-settings --example settings -- --tab agenter`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui_kit::{App, QuitMode};
use skald_core::Config;
use skald_core::config::{HoldKey, Language};
use skald_core::history::Entry;
use skald_core::memory::{Memory, ModelInMemory, Place};
use skald_core::state::State;
use skald_core::vocabulary::Form;
use skald_models::Status;
use skald_release::{Install, Release};
use skald_settings::{
    Action, BrokenConfig, Change, CheckByHand, Compute, HyprlandConfig, Microphones, ModelState,
    SettingsModel, SettingsWindow, Tab, TokenCounter, Updating,
};

const WHISPER: &str = "nb-whisper-large";
const BOKFINK: &str = "nb-asr-bokfink";
const PROMPT_TOKENS: usize = 223;
/// Microphones for `--microphones`, before numbered USB ones.
const SAMPLE_MICROPHONES: [&str; 4] = [
    "Shure MV7",
    "AirPods Pro",
    "MacBook Pro-mikrofon",
    "iPhone-mikrofon",
];

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let tab = match arguments
        .iter()
        .position(|argument| argument == "--tab")
        .and_then(|at| arguments.get(at + 1))
        .map(String::as_str)
    {
        Some("talemodell") => Tab::SpeechModel,
        Some("agenter") => Tab::Agents,
        Some("historikk") => Tab::History,
        Some("om") => Tab::About,
        _ => Tab::General,
    };
    let nynorsk = arguments.iter().any(|argument| argument == "--nynorsk");
    let switch = arguments.iter().any(|argument| argument == "--switch");
    let want_bokfink = arguments
        .iter()
        .any(|argument| argument == "--want-bokfink");
    let ready = arguments.iter().any(|argument| argument == "--ready");
    let terms = arguments.iter().any(|argument| argument == "--terms");
    let size: Option<u32> = arguments
        .iter()
        .position(|argument| argument == "--size")
        .and_then(|at| arguments.get(at + 1))
        .and_then(|size| size.parse().ok());
    let held = arguments.iter().any(|argument| argument == "--held");
    let switch_off = arguments.iter().any(|argument| argument == "--switch-off");
    let omarchy = arguments.iter().any(|argument| argument == "--omarchy");
    let linux = arguments.iter().any(|argument| argument == "--linux");
    let broken_config = arguments
        .iter()
        .any(|argument| argument == "--broken-config");
    let microphones: Option<usize> = arguments
        .iter()
        .position(|argument| argument == "--microphones")
        .and_then(|at| arguments.get(at + 1))
        .and_then(|count| count.parse().ok());
    let new_version = arguments
        .iter()
        .position(|argument| argument == "--new-version")
        .map(|at| match arguments.get(at + 1).map(String::as_str) {
            Some("homebrew") => Install::Homebrew,
            Some("scoop") => Install::Scoop,
            _ => Install::Other,
        });
    let updating = arguments
        .iter()
        .position(|argument| argument == "--updating")
        .map(|at| {
            let version: skald_release::Version = "0.1.1".parse().expect("a version");
            match arguments.get(at + 1).map(String::as_str) {
                Some("downloading") => (Updating::Downloading(version), true),
                Some("ready") => (Updating::Ready(version), true),
                Some("failed") => (Updating::Failed(version), true),
                Some("none") => (Updating::Idle, false),
                _ => (Updating::Idle, true),
            }
        });
    let check = arguments
        .iter()
        .position(|argument| argument == "--check")
        .map(|at| match arguments.get(at + 1).map(String::as_str) {
            Some("asking") => CheckByHand::Asking,
            Some("newer") => CheckByHand::Newer("0.1.3".parse().expect("a version")),
            Some("failed") => CheckByHand::NoAnswer,
            _ => CheckByHand::Newest,
        });
    let compute = match arguments
        .iter()
        .position(|argument| argument == "--compute")
        .and_then(|at| arguments.get(at + 1))
        .map(String::as_str)
    {
        Some("vulkan") => Some(Compute::Vulkan),
        Some("cpu") => Some(Compute::Cpu),
        Some("none") => None,
        _ => Some(Compute::Metal),
    };

    let memory = arguments
        .iter()
        .position(|argument| argument == "--memory")
        .and_then(|at| arguments.get(at + 1))
        .cloned();

    let application = gpui_kit::application().with_quit_mode(QuitMode::LastWindowClosed);
    application.run(move |cx: &mut App| {
        let mut model = sample();
        if nynorsk {
            model.config.language = Language::Nynorsk;
        }
        if omarchy {
            model.hyprland = HyprlandConfig::OmarchyLua;
        }
        if broken_config {
            model.broken_config = Some(BrokenConfig {
                path: "/Users/kari/Library/Application Support/Skald/config.toml".into(),
                line: Some(4),
            });
        }
        if linux {
            // Linux's own hold key, right Ctrl, named as this system's keyboard names it.
            model.desktop_holds_key = true;
            model.config.hold_key = HoldKey::RightControl;
        }
        if let Some(count) = microphones {
            let names: Vec<String> = SAMPLE_MICROPHONES
                .iter()
                .map(|name| (*name).to_owned())
                .chain((1..).map(|number| format!("USB-mikrofon {number}")))
                .take(count)
                .collect();
            model.config.microphones = names.iter().take(2).cloned().collect();
            model.microphones.in_use = names.first().cloned();
            model.microphones.connected = names;
        }
        model.compute = compute;
        match memory.as_deref() {
            Some("freed") => leave_memory(&mut model),
            Some("loading") => {
                leave_memory(&mut model);
                model.model_in_memory = ModelInMemory::Loading;
            }
            Some("mac") => {
                model.memory = Memory::new(Place::Machine, 48 << 30, 3_577 << 20, 21 << 30);
            }
            Some("unknown") => model.memory = None,
            _ => {}
        }
        if let Some(install) = new_version {
            model.new_release = Some(Release {
                version: "0.1.1".parse().expect("a version"),
            });
            model.install = install;
        }
        if let Some((updating, known)) = updating {
            if known {
                model.new_release = Some(Release {
                    version: "0.1.1".parse().expect("a version"),
                });
            }
            model.updating = Some(updating);
        }
        if let Some(check) = &check {
            if let CheckByHand::Newer(version) = check {
                model.new_release = Some(Release {
                    version: version.clone(),
                });
            }
            model.checked_by_hand = Some(check.clone());
        }
        if switch_off {
            // The switch Om shows for this install (D-107); a release known was found by hand.
            if model.updating.is_some() {
                model.config.set_update_automatically(false);
            } else {
                model.config.set_check_for_new_versions(false);
            }
            model.release_by_hand = model.new_release.is_some();
        }
        if want_bokfink || ready {
            model
                .models
                .insert(WHISPER.to_owned(), ModelState::OnDisk(Status::Ready));
        }
        if want_bokfink {
            model.wanted_model = Some(BOKFINK.to_owned());
        }
        if terms {
            model.tokens = model.tokens.map(|counter| counter.with_form(Form::Terms));
        }
        if let Some(size) = size {
            model.config.history_size = size;
            model.state.history.keep(size);
        }
        if held {
            // Nothing kept, and a text that could not be inserted held until the next take.
            model.config.history_size = 0;
            model.state.history.keep(0);
            model.state.history.push(
                Entry {
                    text: "Kan du sende meg notatene fra møtet i går?".into(),
                    unix_ms: now_ms() - 5_000,
                    microphone: "Shure MV7".into(),
                },
                false,
            );
        }
        let app = Rc::new(Example {
            model: RefCell::new(model),
            window: RefCell::new(None),
            download: Cell::new(0),
            answer: match check {
                None | Some(CheckByHand::Asking) => CheckByHand::Newest,
                Some(answer) => answer,
            },
        });
        let acting = app.clone();
        let window = SettingsWindow::new(move |action, cx| acting.act(action, cx), cx);
        app.window.replace(Some(window));
        if let Some(window) = app.window.borrow_mut().as_mut() {
            window.show(&app.model.borrow(), Some(tab), cx);
        }
        if switch {
            app.switch_language(cx);
        }
    });
}

struct Example {
    model: RefCell<SettingsModel>,
    window: RefCell<Option<SettingsWindow>>,
    /// Counts the downloads started, so a stopped one's timer knows it is no longer wanted.
    download: Cell<u64>,
    /// What «Se etter ny versjon nå» pretends GitHub answered.
    answer: CheckByHand,
}

impl Example {
    fn act(self: &Rc<Self>, action: Action, cx: &mut App) {
        println!("{action:?}");
        match action {
            Action::Change(change) => {
                if let Change::Model(id) = &change {
                    self.switch_to(id.clone(), cx);
                }
                let mut model = self.model.borrow_mut();
                let updates_itself = model.updating.is_some();
                let checked_daily = model.config.checks_daily(updates_itself);
                let changed = change.apply(&mut model.config);
                // Turned off, the app forgets the release the daily check found, and stops a download the
                // switch started (D-98, D-105, D-107).
                if checked_daily && !model.config.checks_daily(updates_itself) {
                    model.new_release = None;
                    model.release_by_hand = false;
                    if !model.update_by_hand
                        && matches!(
                            model.updating,
                            Some(Updating::Downloading(_) | Updating::Failed(_))
                        )
                    {
                        model.updating = Some(Updating::Idle);
                    }
                }
                // The app's pipeline lets the oldest texts go when the number is lowered.
                let size = model.config.history_size;
                model.state.history.keep(size);
                drop(model);
                println!(
                    "  {}",
                    if changed {
                        "config.toml would be written"
                    } else {
                        "nothing changed"
                    }
                );
            }
            Action::DownloadModel(id) => self.download(id, cx),
            Action::WantModel(id) => self.model.borrow_mut().wanted_model = Some(id),
            Action::FreeMemory => leave_memory(&mut self.model.borrow_mut()),
            Action::LoadModel => {
                self.model.borrow_mut().model_in_memory = ModelInMemory::Loading;
                let app = self.clone();
                cx.spawn(async move |cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(800))
                        .await;
                    cx.update(|cx| {
                        let mut model = app.model.borrow_mut();
                        model.model_in_memory = ModelInMemory::Loaded;
                        model.memory = sample_memory();
                        model.tokens = Some(sample_tokens());
                        drop(model);
                        app.show(cx);
                    });
                })
                .detach();
            }
            // The app plays the set's start and end; the example only prints the action.
            Action::PlaySounds(_) => {}
            Action::CaptureHoldKey(on) => {
                // The app's key listener would report the key pressed; here the field only shows that
                // it waits, until «Avbryt».
                self.model.borrow_mut().capturing_hold_key = on;
            }
            Action::StopDownload(id) => {
                self.download.set(self.download.get() + 1);
                let mut model = self.model.borrow_mut();
                if let Some(ModelState::Downloading { received }) = model.models.get(&id).copied() {
                    model
                        .models
                        .insert(id, ModelState::OnDisk(Status::Partial { received }));
                }
            }
            Action::ClearHistory => {
                let cleared = self.model.borrow_mut().state.history.clear();
                println!("  {cleared} texts cleared");
            }
            Action::RestartToUpdate => println!("  the app restarts into the downloaded release"),
            Action::UpdateNow => self.update_now(cx),
            Action::CheckForNewVersion => self.check_for_new_version(cx),
            Action::CorrectHistory {
                unix_ms,
                before,
                after,
            } => {
                let replaced = self
                    .model
                    .borrow_mut()
                    .state
                    .history
                    .replace(unix_ms, &before, &after);
                if !replaced {
                    println!("  the entry has changed since");
                }
            }
        }
        self.show(cx);
    }

    /// Turns Skriftspråk to the other written standard, and again three seconds later, as choosing it in
    /// the menu would.
    fn switch_language(self: &Rc<Self>, cx: &mut App) {
        let app = self.clone();
        cx.spawn(async move |cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            cx.update(|cx| {
                {
                    let mut model = app.model.borrow_mut();
                    model.config.language = model
                        .config
                        .language
                        .pick(Language::Nynorsk, Language::Bokmal);
                    println!("── {:?}", model.config.language);
                }
                app.show(cx);
                app.switch_language(cx);
            });
        })
        .detach();
    }

    /// Pretends to load the model chosen, which takes a second, as the app loads it in place of the other.
    fn switch_to(self: &Rc<Self>, id: String, cx: &mut App) {
        {
            let mut model = self.model.borrow_mut();
            model.wanted_model = None;
            model.loading_model = Some(id);
        }
        let app = self.clone();
        cx.spawn(async move |cx| {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            app.model.borrow_mut().loading_model = None;
            cx.update(|cx| app.show(cx));
        })
        .detach();
    }

    fn show(&self, cx: &mut App) {
        if let Some(window) = self.window.borrow_mut().as_mut() {
            window.update(&self.model.borrow(), cx);
        }
    }

    /// Pretends to ask GitHub for a second and a half, then answers as `--check` said.
    fn check_for_new_version(self: &Rc<Self>, cx: &mut App) {
        self.model.borrow_mut().checked_by_hand = Some(CheckByHand::Asking);
        let app = self.clone();
        cx.spawn(async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1500))
                .await;
            let answer = app.answer.clone();
            println!("  GitHub would have answered: {answer:?}");
            {
                let mut model = app.model.borrow_mut();
                if let CheckByHand::Newer(version) = &answer {
                    model.new_release = Some(Release {
                        version: version.clone(),
                    });
                    model.release_by_hand = !model.config.checks_daily(model.updating.is_some());
                }
                model.checked_by_hand = Some(answer);
            }
            cx.update(|cx| app.show(cx));
        })
        .detach();
    }

    /// «Oppdater nå»: pretends to download, check and stage the release for three seconds, then has it ready
    /// for «Start på nytt».
    fn update_now(self: &Rc<Self>, cx: &mut App) {
        let Some(version) = self
            .model
            .borrow()
            .new_release
            .as_ref()
            .map(|release| release.version.clone())
        else {
            return;
        };
        {
            let mut model = self.model.borrow_mut();
            model.update_by_hand = true;
            model.updating = Some(Updating::Downloading(version.clone()));
        }
        let app = self.clone();
        cx.spawn(async move |cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            println!("  {version} would be downloaded, checked and staged");
            app.model.borrow_mut().updating = Some(Updating::Ready(version));
            cx.update(|cx| app.show(cx));
        })
        .detach();
    }

    /// Pretends to fetch the model, a tenth of it each second, then to check it, and switches to it when
    /// it was chosen while missing.
    fn download(self: &Rc<Self>, id: String, cx: &mut App) {
        let size = skald_models::find(&id)
            .and_then(|model| model.file())
            .map_or(1, |file| file.size);
        let started = self.download.get() + 1;
        self.download.set(started);
        let from = match self.model.borrow().models.get(&id) {
            Some(ModelState::OnDisk(Status::Partial { received })) => *received,
            _ => 0,
        };
        self.model
            .borrow_mut()
            .models
            .insert(id.clone(), ModelState::Downloading { received: from });
        let app = self.clone();
        cx.spawn(async move |cx| {
            let mut received = from;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                if app.download.get() != started {
                    return;
                }
                let done = received >= size;
                received = (received + size / 40).min(size);
                let state = if done {
                    ModelState::OnDisk(Status::Ready)
                } else {
                    ModelState::Downloading { received }
                };
                app.model.borrow_mut().models.insert(id.clone(), state);
                cx.update(|cx| {
                    let wanted = app.model.borrow().wanted_model.as_deref() == Some(id.as_str());
                    if done && wanted {
                        println!("  {id} downloaded and checked; switching to it");
                        app.act(Action::Change(Change::Model(id.clone())), cx);
                    }
                    app.show(cx);
                });
                if done {
                    println!("  {id} downloaded and checked");
                    return;
                }
            }
        })
        .detach();
    }
}

/// The model leaves memory, as the app would report it: the card has its room again, and nothing counts tokens.
fn leave_memory(model: &mut SettingsModel) {
    model.model_in_memory = ModelInMemory::Freed;
    model.memory = Memory::new(Place::Card, 16_303 << 20, 40 << 20, 1_494 << 20);
    model.tokens = None;
}

/// An RTX 5080 with NB-Whisper Large on it.
fn sample_memory() -> Option<Memory> {
    Memory::new(Place::Card, 16_303 << 20, 3_271 << 20, 1_494 << 20)
}

/// A rough stand-in for the model's tokenizer: about four letters a token.
fn sample_tokens() -> TokenCounter {
    TokenCounter::new(PROMPT_TOKENS, |text: &str| {
        text.split_whitespace()
            .map(|word| 1 + word.chars().count() / 4)
            .sum()
    })
}

fn sample() -> SettingsModel {
    let mut config = Config::default();
    config.microphones = vec!["Shure MV7".into(), "AirPods Pro".into()];
    config.vocabulary.sentence =
        "Ingrid og Sindre hentet ungene i barnehagen på Lade før kampen til Rosenborg.".into();
    for word in [
        "Skald",
        "Nasjonalbiblioteket",
        "Sindre",
        "Lade",
        "Rosenborg",
    ] {
        config.vocabulary.add_word(word);
    }
    for (from, to) in [
        ("Sin dre", "Sindre"),
        ("Rosen borg", "Rosenborg"),
        ("barne hagen", "barnehagen"),
    ] {
        config
            .corrections
            .add(from, to)
            .expect("the sample rules have words");
    }

    let now = now_ms();
    let mut state = State::default();
    let takes = [
        (42, "AirPods Pro", "Husk å kjøpe brød og melk på vei hjem."),
        (
            31,
            "Shure MV7",
            "Møtet er flyttet til torsdag klokka ti, og vi tar det på Teams.",
        ),
        (
            12,
            "Shure MV7",
            "Sin dre henter ungene i barne hagen etter jobb.",
        ),
        (3, "Shure MV7", "Kampen til Rosen borg starter klokka sju."),
        (0, "Shure MV7", "Kan du sende meg notatene fra møtet i går?"),
    ];
    for (minutes_ago, microphone, said) in takes {
        let text = config.corrections.apply_and_count(said, &mut state.counts);
        state.history.push(
            Entry {
                text,
                unix_ms: now - minutes_ago * 60_000,
                microphone: microphone.to_owned(),
            },
            true,
        );
    }
    // A text the model got wrong that no rule covers yet, for «Bytt».
    state.history.push(
        Entry {
            text: "Skal vi merka den i dag eller vente til Skald er ferdig?".into(),
            unix_ms: now - 20_000,
            microphone: "Shure MV7".into(),
        },
        true,
    );

    SettingsModel {
        config,
        state,
        microphones: Microphones {
            connected: vec![
                "MacBook Pro-mikrofon".into(),
                "Shure MV7".into(),
                "iPhone-mikrofon".into(),
            ],
            in_use: Some("Shure MV7".into()),
        },
        models: [(
            WHISPER.to_owned(),
            ModelState::OnDisk(Status::Partial {
                received: 1_100_000_000,
            }),
        )]
        .into(),
        wanted_model: None,
        loading_model: None,
        model_in_memory: ModelInMemory::Loaded,
        memory: sample_memory(),
        tokens: Some(sample_tokens()),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        new_release: None,
        release_by_hand: false,
        checked_by_hand: None,
        install: Install::Other,
        updating: None,
        update_by_hand: false,
        compute: Some(Compute::Metal),
        capturing_hold_key: false,
        desktop_holds_key: cfg!(target_os = "linux"),
        hyprland: HyprlandConfig::Hyprlang,
        broken_config: None,
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}
