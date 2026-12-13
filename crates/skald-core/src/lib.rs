//! Configuration, vocabulary, corrections and history: the rules of a take, with no I/O, so every one of
//! them is tested without a microphone, a model or a window. Callers read and write the files, read the
//! clock and measure the audio, and pass the text, timestamps and durations in. The Younger Futhark table
//! is here too, so the overlay's carved text and the windows' rune echo share it, and so are Omarchy's
//! current theme and the colour rules its palette is held to (D-86): the one place that reads files itself,
//! Omarchy's own, which the windows look at while Skald runs.

use std::fmt;

pub mod color;
pub mod config;
pub mod corrections;
pub mod futhark;
pub mod history;
pub mod hold_key;
pub mod memory;
#[cfg(any(test, feature = "test-support"))]
pub mod nynorsk_check;
pub mod omarchy;
pub mod paths;
pub mod silence;
pub mod silence_gate;
pub mod state;
mod text;
pub mod vocabulary;

pub use config::Config;

/// A TOML document that could not be read or written, with the reason and, when reading, the line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TomlError {
    message: String,
    line: Option<usize>,
}

impl TomlError {
    fn new(error: impl fmt::Display) -> Self {
        Self {
            message: error.to_string(),
            line: None,
        }
    }

    /// The reason `text` could not be read, with the line the parser stopped at.
    fn reading(error: &toml::de::Error, text: &str) -> Self {
        let line = error.span().map(|span| {
            text.get(..span.start)
                .map_or(0, |before| before.matches('\n').count())
                + 1
        });
        Self {
            message: error.to_string(),
            line,
        }
    }

    /// The line, counted from 1, where reading stopped; `None` when writing, or when the parser names none.
    pub fn line(&self) -> Option<usize> {
        self.line
    }
}

impl fmt::Display for TomlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for TomlError {}
