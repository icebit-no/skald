//! The first-run window: choose Skriftspråk and start at login, choose and download the model, grant the
//! permissions, try a dictation (docs/design.md, First run).
//!
//! The window is a view over a [`FirstRunModel`] the app hands it, and each thing the user asks for goes
//! back to the app as an [`Action`]. It touches no file and no network: the app runs the download, asks
//! the system for the permissions, opens its settings and runs the test take, and hands the window the
//! model again whenever any of it moves on. The permissions the window reads itself, through the
//! [`PermissionChecks`] the app passes in, when it opens, each time it comes to the front, and each second
//! while one is missing; when one is granted, it comes back to the front by itself. What each step shows
//! is decided in [`welcome`], [`model_list`], [`download`], [`permissions`], [`test_step`] and [`steps`],
//! as data with no window in it, so it is tested without a screen. The window draws them with GPUI in skald-ui's colours,
//! following the system's light or dark mode, and in the written standard the model names: every word it
//! shows is written in bokmål and in nynorsk where it is used (D-66).
//!
//! # Wiring it into the app
//!
//! ```ignore
//! let card = ModelCard::of(skald_models::find(&config.model)?)?;
//! let mut model = FirstRunModel::new(card, skald_model.status(&models_dir)?);
//! model.models = ModelOption::all(|model| model.status(&models_dir));
//! model.hold_key = config.hold_key.clone();
//! model.language = config.language;
//! // For a user who has never run Skald: the welcome step, in the system's language.
//! model.welcome = Some(Welcome::default());
//! model.language = proposed_language(sys_locale::get_locales());
//! let checks = PermissionChecks {
//!     microphone: Box::new(|| /* skald_audio::microphone_access(), value for value */),
//!     accessibility: Box::new(|| /* skald-input's Accessibility check */),
//! };
//! let mut window = FirstRunWindow::new(checks, move |action, cx| app.first_run(action, cx), cx);
//! window.show(&model, cx);
//!
//! // Action::StartDownload: model.download.start(card.size), then on the download's thread
//! // Downloader::download(…, |event| send(event)), and on the main thread for each event:
//! model.download.event(event, Instant::now());
//! window.update(&model, cx);
//! // and when it returns:
//! model.download.finish(&result);
//! window.update(&model, cx);
//! // Action::CancelDownload: cancel.cancel(); model.download.stopping(); window.update(&model, cx).
//! // Action::ChooseModel(id): write `model = id`, then model.choose_model(card, status); window.update(…).
//! // Action::Language(l) and Action::StartAtLogin(on): change the model and hand it back; the window's
//! // words switch at once. Action::WelcomeDone: write both to the configuration, as the settings window
//! // does, and set model.welcome's `done`.
//! ```
//!
//! The test take is inserted where the cursor is, as every take is: into the window's text field, which
//! has the focus. The window reads that paste on the main thread while the insertion waits to put the
//! clipboard back, so the insertion has to run on another thread. [`Action::Done`] closes the window;
//! [`Action::Closed`] says the user closed it before they were done.

mod action;
mod button;
pub mod download;
mod format;
mod model;
pub mod model_list;
pub mod permissions;
pub mod steps;
pub mod test_step;
mod ui;
pub mod welcome;

pub use action::{Action, Permission};
pub use button::ButtonSpec;
pub use download::{Download, DownloadError, Retry, Throughput};
pub use model::{
    Access, FirstRunModel, ListedAs, MicrophoneProblem, ModelCard, ModelOption, PermissionChecks,
    Permissions, Platform, TestDictation, TestFailure, no_vulkan,
};
pub use steps::Step;
pub use ui::FirstRunWindow;
pub use welcome::{Welcome, proposed_language};
