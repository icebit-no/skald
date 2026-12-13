//! What the app tells the menu bar item, and what the item asks of the app.

use skald_core::config::{HoldKey, Language};
use skald_core::memory::{Memory, ModelInMemory};

/// Everything the item and its menu show. The app builds it from its own state and hands it to
/// [`Tray::update`](crate::Tray::update) whenever any part changes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrayModel {
    pub activity: Activity,
    /// Whether the speech model lies in memory, which the menu says and frees or fills (D-111).
    pub model: ModelInMemory,
    /// The memory the model computes in; `None` until it has been asked for, or where the system does not say.
    pub memory: Option<Memory>,
    /// The key the app listens for, which the menu's hint names.
    pub hold_key: HoldKey,
    pub language: Language,
    /// In the order the «Mikrofon» submenu lists them.
    pub microphones: Vec<Microphone>,
    /// The id of the microphone a take uses now.
    pub in_use: Option<String>,
    /// The id of the microphone chosen in the menu, put ahead of the user's order until the pin is
    /// removed (D-20).
    pub pinned: Option<String>,
    /// Newest first.
    pub latest_texts: Vec<String>,
    /// A release newer than this build, as «0.1.1», while one is known (D-98).
    pub new_version: Option<String>,
    /// A release Skald has downloaded and staged, as «0.1.1», which a restart installs (D-99).
    pub restart_version: Option<String>,
}

impl TrayModel {
    /// The model is out of memory and no take runs, so the rune is dimmed.
    pub(crate) fn is_resting(&self) -> bool {
        self.model == ModelInMemory::Freed && self.activity == Activity::Idle
    }
}

/// How much of the rune shows while the model is out of memory, where the icon is a bitmap. A Mac dims it as
/// it dims any item that rests.
#[cfg(any(windows, target_os = "linux", test))]
pub(crate) const RESTING: f32 = 0.45;

/// What a take is doing, shown as a dot beside the rune.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Activity {
    #[default]
    Idle,
    /// Held or hands-free: a red dot.
    Recording,
    /// A gold dot.
    Transcribing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Microphone {
    /// The app's key for it, handed back in [`Action::PinMicrophone`].
    pub id: String,
    /// The system's name for it, which the menu shows.
    pub name: String,
    /// A microphone that is not connected is listed greyed, so a pinned one that is unplugged still
    /// shows its pin.
    pub connected: bool,
}

/// What an entry of the menu asks of the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Put this microphone ahead of the order, by its [`Microphone::id`].
    PinMicrophone(String),
    /// «Bruk den første som er koblet til»: the order applies again.
    UnpinMicrophone,
    /// One of «Siste tekster», whole, for the clipboard.
    CopyText(String),
    SetLanguage(Language),
    /// «Frigjør minnet»: the model leaves memory, and the next take loads it again (D-111).
    FreeMemory,
    /// «Last inn talemodellen nå»
    LoadModel,
    /// «Innstillinger …»
    OpenSettings,
    /// «Versjon 0.1.1 er ute …»: the settings window on Om, which says how to update (D-98).
    OpenAbout,
    /// «Start på nytt med versjon 0.1.1»: restart into the downloaded release once no take runs (D-99).
    RestartToUpdate,
    Quit,
}
