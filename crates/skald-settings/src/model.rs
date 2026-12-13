//! What the app hands the settings window: everything the five tabs show.

use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

use skald_core::Config;
use skald_core::memory::{Memory, ModelInMemory};
use skald_core::state::State;
use skald_core::vocabulary::Form;
use skald_models::Status;
use skald_release::{Install, Release, Version};

use crate::config_file::BrokenConfig;

/// Everything the window shows. The app builds it from its own state and hands it over whenever any part
/// changes; the window keeps no setting of its own.
#[derive(Clone, Default)]
pub struct SettingsModel {
    pub config: Config,
    /// The history and how often each correction applied.
    pub state: State,
    pub microphones: Microphones,
    /// What of each model is on this machine, by the model's id. A model that can be downloaded and is
    /// missing here shows as not downloaded.
    pub models: BTreeMap<String, ModelState>,
    /// The model chosen here that waits for its download before the app switches to it.
    pub wanted_model: Option<String>,
    /// The model the app is loading, at start or in place of another; its row says so until it is ready.
    pub loading_model: Option<String>,
    /// Whether the model in use lies in memory, which Talemodell says and changes (D-111).
    pub model_in_memory: ModelInMemory,
    /// The memory the model computes in, as last asked; `None` until then, or where the system does not say.
    pub memory: Option<Memory>,
    /// The token meter's counter; `None` while no model is loaded to count with.
    pub tokens: Option<TokenCounter>,
    /// Skald's version, shown in Om.
    pub version: String,
    /// A release newer than this build, which Om tells of and marks its tab for (D-98). The app forgets it
    /// when Om's switch is turned off (D-107); a check by hand finds one with the switch off too
    /// (D-105).
    pub new_release: Option<Release>,
    /// The release was found by «Se etter ny versjon nå» while Om's switch was off, so Om
    /// tells of it all the same (D-105).
    pub release_by_hand: bool,
    /// What came of «Se etter ny versjon nå», which Om says beside the button until the window closes
    /// (D-105).
    pub checked_by_hand: Option<CheckByHand>,
    /// How this Skald was installed, which decides how Om says to update it.
    pub install: Install,
    /// How far Skald has come updating itself; `None` where it cannot replace itself, and Om says how to
    /// update it by hand (D-99).
    pub updating: Option<Updating>,
    /// «Oppdater nå» was clicked, so Skald downloads the release with «Oppdater Skald automatisk» off, and
    /// goes on when the switch is turned on and off (D-107).
    pub update_by_hand: bool,
    /// What the loaded model computes on, shown as a badge on Talemodell's «Modell» and named in Om (D-83,
    /// D-91); `None` until a model has loaded.
    pub compute: Option<Compute>,
    /// The window waits for the key the user presses to choose the hold key.
    pub capturing_hold_key: bool,
    /// The desktop's key binding holds the key, as on Linux, so the hold key's field shows the lines that
    /// bind it in place of «Velg tast …» (D-84). The app sets it on Linux; the settings example's `--linux`
    /// sets it on any system, so the Linux page can be seen on a Mac (D-94).
    pub desktop_holds_key: bool,
    /// The language Hyprland's configuration is written in on this desktop, which decides the lines the
    /// hold key's field shows where the desktop holds the key (D-84). The app reads it once at start.
    pub hyprland: HyprlandConfig,
    /// The configuration file as Skald last found it, while it cannot read it; the window says so above
    /// every tab.
    pub broken_config: Option<BrokenConfig>,
}

/// The language a Linux desktop's Hyprland configuration is written in, and so the lines that bind the hold
/// key (D-84).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HyprlandConfig {
    /// Hyprland's own configuration language: `bindn` and `bindrn` lines in its configuration.
    #[default]
    Hyprlang,
    /// Omarchy's configuration in Lua, with the helpers Omarchy defines: an `o.bind_hold` line in
    /// `~/.config/hypr/bindings.lua`.
    OmarchyLua,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compute {
    Metal,
    Vulkan,
    Cpu,
}

/// Microphones by the names the system gives them, the form the configuration keeps them in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Microphones {
    pub connected: Vec<String>,
    /// The microphone a take uses now; `None` when none is connected.
    pub in_use: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelState {
    /// What the models folder holds.
    OnDisk(Status),
    /// A download is running. Once every byte has arrived the file is checked against its SHA-256.
    Downloading { received: u64 },
}

/// Counts the tokens a prompt takes for the model in use, and the most the model keeps.
#[derive(Clone)]
pub struct TokenCounter {
    pub limit: usize,
    /// How the model in use is given Kenningar.
    pub form: Form,
    count: Rc<dyn Fn(&str) -> usize>,
}

impl TokenCounter {
    /// For a model given Kenningar in the sentence form.
    pub fn new(limit: usize, count: impl Fn(&str) -> usize + 'static) -> Self {
        Self {
            limit,
            form: Form::Sentence,
            count: Rc::new(count),
        }
    }

    pub fn with_form(self, form: Form) -> Self {
        Self { form, ..self }
    }

    pub fn count(&self, text: &str) -> usize {
        (self.count)(text)
    }
}

impl fmt::Debug for TokenCounter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenCounter")
            .field("limit", &self.limit)
            .field("form", &self.form)
            .finish_non_exhaustive()
    }
}

/// The check the user asked for with «Se etter ny versjon nå» (D-105).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckByHand {
    /// GitHub has not answered yet.
    Asking,
    /// GitHub names no release newer than this build.
    Newest,
    /// A newer release, which Om also tells of under the version.
    Newer(Version),
    /// No answer, an error status, or an answer Skald could not read; the terminal says which.
    NoAnswer,
}

/// Skald updating itself to a newer release, where it can replace itself (D-99).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Updating {
    /// Nothing downloaded: no newer release known, or «Oppdater Skald automatisk» off and «Oppdater nå» not
    /// clicked.
    #[default]
    Idle,
    Downloading(Version),
    /// Downloaded, checked and staged; it takes the running build's place when Skald restarts.
    Ready(Version),
    /// The download or a check failed, so Om says how to update by hand until the next check tries again.
    Failed(Version),
}
