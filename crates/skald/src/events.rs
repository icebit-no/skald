//! What the dictation loop tells the app's screen, the overlay and the menu bar item, as it happens. In
//! the terminal nobody is told; the lines in `say` carry the same news in words.

use std::sync::Arc;

use skald_audio::CaptureError;
use skald_core::Config;
use skald_core::config::HoldKey;
use skald_core::state::State;

use skald_input::InsertError;

use crate::files::ConfigError;
use crate::pipeline::{Outcome, Report};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Event {
    /// A take started recording. Takes are numbered as they start, so a late end reaches the overlay only
    /// while its take is the one on screen.
    Recording {
        take: u64,
        hands_free: bool,
    },
    /// One level reading of the take recording, in dBFS.
    Level(f32),
    /// The take ended and waits for its text.
    Carving {
        take: u64,
    },
    Cancelled {
        take: u64,
    },
    /// A take armed with no microphone connected, so none started.
    NoMicrophone,
    /// A take armed on a microphone that could not be opened, so none started.
    MicrophoneNotOpened {
        microphone: String,
        error: CaptureError,
    },
    /// The take's text was inserted, or why not.
    Ended {
        take: u64,
        ending: Ending,
    },
    /// The microphone takes are made with changed to this one.
    MicrophoneChanged(String),
    Microphones(MicrophoneList),
    /// The history and the correction counts, read at start and again after each take or correction.
    State(State),
    /// The app loads the model with this id, at start or in place of another; a take made meanwhile
    /// waits for it.
    ModelLoading(String),
    /// The speech model has loaded, on this, so it can count the tokens of Kenningar.
    ModelLoaded(skald_engine::Compute),
    /// The speech model has left memory, and the next take loads it again (D-111).
    ModelFreed,
    /// The settings in use, read at start and again whenever they change.
    Settings(Arc<Config>),
    /// The configuration file changed and could not be read; the settings in use stay until it can be.
    ConfigBroken(ConfigError),
    /// The key the user pressed to choose the hold key; none when they gave up with Esc, or where the
    /// desktop holds the key.
    HoldKeyCaptured(Option<HoldKey>),
    /// The loop has ended and the model is dropped; the process may exit.
    Stopped,
}

/// How a take ended, as the overlay shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Ending {
    Inserted(String),
    HeardNothing {
        microphone: String,
    },
    /// The text, which is in the history but could not be inserted.
    NotInserted(String),
    /// The text, which is in the history: the window in front runs as administrator and refused it.
    AdministratorWindow(String),
    /// Why the model failed on the take.
    Failed(String),
    /// The text, which went to the commands waiting for it rather than where the cursor is.
    Answered(String),
}

impl Ending {
    pub(crate) fn of(report: &Report) -> Self {
        match &report.outcome {
            Outcome::Inserted { text, .. } => Self::Inserted(text.clone()),
            Outcome::HeardNothing(_) => Self::HeardNothing {
                microphone: report.microphone.clone(),
            },
            Outcome::NotInserted {
                text,
                error: InsertError::ElevatedWindow,
                ..
            } => Self::AdministratorWindow(text.clone()),
            Outcome::NotInserted { text, .. } => Self::NotInserted(text.clone()),
            Outcome::Failed(reason) => Self::Failed(reason.clone()),
            Outcome::Answered { text, .. } => Self::Answered(text.clone()),
        }
    }
}

/// The microphones connected, by the names the system gives them, in its order, and the one a take started
/// now would use.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct MicrophoneList {
    pub(crate) connected: Vec<String>,
    pub(crate) in_use: Option<String>,
}

#[cfg(test)]
mod tests {
    use skald_core::silence_gate::Reason;
    use skald_input::Inserted;

    use super::*;
    use crate::pipeline::Timings;

    fn report(outcome: Outcome) -> Report {
        Report {
            take: 3,
            microphone: "Shure MV7".into(),
            outcome,
            timings: Timings::default(),
            state_error: None,
            state: State::default(),
        }
    }

    #[test]
    fn a_take_s_end_is_its_text_the_microphone_it_heard_nothing_on_or_what_went_wrong() {
        assert_eq!(
            Ending::of(&report(Outcome::Inserted {
                text: "Hei.".into(),
                inserted: Inserted::PreviousRestored,
                complete: true,
            })),
            Ending::Inserted("Hei.".into())
        );
        assert_eq!(
            Ending::of(&report(Outcome::HeardNothing(Reason::TooLittleSpeech))),
            Ending::HeardNothing {
                microphone: "Shure MV7".into()
            }
        );
        assert_eq!(
            Ending::of(&report(Outcome::NotInserted {
                text: "Hei.".into(),
                error: InsertError::KeysHeld,
                complete: true,
            })),
            Ending::NotInserted("Hei.".into())
        );
        assert_eq!(
            Ending::of(&report(Outcome::NotInserted {
                text: "Hei.".into(),
                error: InsertError::ElevatedWindow,
                complete: true,
            })),
            Ending::AdministratorWindow("Hei.".into())
        );
        assert_eq!(
            Ending::of(&report(Outcome::Failed("out of memory".into()))),
            Ending::Failed("out of memory".into())
        );
    }
}
