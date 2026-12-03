//! What the window asks of the app. The app does the work and hands the window its model again.

use skald_core::config::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Skriftspråk was picked in the welcome step: the window's words switch to it at once, and it is
    /// written with the step's other choice when the user goes on.
    Language(Language),
    /// «Start Skald ved innlogging» was ticked or unticked in the welcome step.
    StartAtLogin(bool),
    /// The user went on from the welcome step: write Skriftspråk and start at login to the configuration,
    /// as the settings window does, and count the step done.
    WelcomeDone,
    /// Another model was chosen in the model step, by its id: the configuration names it, and «Last ned»
    /// fetches it. Never sent while a download runs.
    ChooseModel(&'static str),
    /// Fetch the model, go on from where its download stopped, or check a file already there. Also the
    /// retry after an error.
    StartDownload,
    /// Stop the download and keep what arrived.
    CancelDownload,
    /// Ask the system for the permission, which shows its own prompt.
    RequestAccess(Permission),
    /// Open the permission's pane in the system's settings, where a refusal is undone.
    OpenSettings(Permission),
    /// Load the model and listen for the hold key; each take's result goes into the model's test.
    RunTest,
    /// The user is done, with the test or without it; the window has closed itself.
    Done,
    /// The user closed the window before they were done.
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    Microphone,
    /// macOS only: the key listener and the paste both need it.
    Accessibility,
}
