//! The latest texts, newest first, kept on this machine only: as many as the user chose, none, 3, 5 or 10
//! (D-79). The caller reads the clock and keeps the file; this module holds the list and its TOML form.

use serde::{Deserialize, Serialize};

use crate::TomlError;

/// The numbers of texts the settings window and `skald config set` offer, «Ingen» first.
pub const SIZES: [u32; 4] = [0, 3, 5, 10];

/// The number a configuration without the setting keeps.
pub const DEFAULT_SIZE: u32 = 5;

/// The most texts this version keeps, whatever number the configuration names (D-19, D-79).
pub const MOST: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct History {
    /// Newest first.
    #[serde(default)]
    texts: Vec<Entry>,
    /// How many texts are kept and written; set from the configuration with [`History::keep`].
    #[serde(skip, default = "default_keep")]
    keep: usize,
    /// The newest text could not be inserted. While nothing is kept it stays in memory, never written,
    /// until the next text arrives, so the overlay's «ligger i Siste tekster» holds (D-79).
    #[serde(skip)]
    not_inserted: bool,
}

fn default_keep() -> usize {
    DEFAULT_SIZE as usize
}

impl Default for History {
    fn default() -> Self {
        Self {
            texts: Vec::new(),
            keep: default_keep(),
            not_inserted: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// The text as it was inserted, after corrections, or as the user corrected it afterwards.
    pub text: String,
    /// When the take ended, in milliseconds since 1970-01-01 00:00 UTC.
    #[serde(default)]
    pub unix_ms: i64,
    /// The name of the microphone the take was recorded with.
    #[serde(default)]
    pub microphone: String,
}

/// The texts written to the state file.
#[derive(Serialize)]
struct Written<'a> {
    texts: &'a [Entry],
}

impl History {
    /// Keeps `size` texts from now on, at most [`MOST`], and lets the oldest beyond that go at once. A
    /// newest text that could not be inserted stays in memory when `size` is 0. Returns whether the texts
    /// or those written changed, so the caller knows to write the file.
    pub fn keep(&mut self, size: u32) -> bool {
        let before = (self.texts.len(), self.written());
        self.keep = (size as usize).min(MOST);
        self.texts.truncate(self.in_memory());
        (self.texts.len(), self.written()) != before
    }

    /// The number of texts kept and written, as last set with [`History::keep`].
    pub fn size(&self) -> usize {
        self.keep
    }

    /// Puts the entry first and lets the oldest go beyond the number kept. A text that could not be
    /// inserted is held in memory even when nothing is kept, until the next text arrives.
    pub fn push(&mut self, entry: Entry, inserted: bool) {
        self.texts.insert(0, entry);
        self.not_inserted = !inserted;
        self.texts.truncate(self.in_memory());
    }

    /// Lets every text go, a text held because it could not be inserted too. Returns how many went.
    pub fn clear(&mut self) -> usize {
        self.not_inserted = false;
        std::mem::take(&mut self.texts).len()
    }

    /// Newest first, a text held in memory only included.
    pub fn entries(&self) -> &[Entry] {
        &self.texts
    }

    pub fn latest(&self) -> Option<&Entry> {
        self.texts.first()
    }

    /// Whether the texts are held in memory only, never written: one that could not be inserted while
    /// nothing is kept.
    pub fn unsaved(&self) -> bool {
        self.keep == 0 && !self.texts.is_empty()
    }

    fn in_memory(&self) -> usize {
        self.keep.max(usize::from(self.not_inserted))
    }

    fn written(&self) -> usize {
        self.texts.len().min(self.keep)
    }

    /// Gives the entry that ended at `unix_ms` with the text `before` the text `after`, as when a word in
    /// it is corrected. The entry is found by both, so a take that arrived meanwhile is never the one
    /// changed. Returns whether there was such an entry.
    pub fn replace(&mut self, unix_ms: i64, before: &str, after: &str) -> bool {
        match self
            .texts
            .iter_mut()
            .find(|entry| entry.unix_ms == unix_ms && entry.text == before)
        {
            Some(entry) => {
                entry.text = after.to_owned();
                true
            }
            None => false,
        }
    }

    /// Reads a history in the order it was written, keeping the first [`MOST`]; the caller then sets the
    /// number the configuration keeps with [`History::keep`]. An empty text is an empty history; keys this
    /// version does not know are ignored, since the history is rewritten after every take.
    pub fn from_toml(text: &str) -> Result<Self, TomlError> {
        let mut history: Self = toml::from_str(text).map_err(TomlError::new)?;
        history.texts.truncate(MOST);
        Ok(history)
    }

    /// The texts kept, without one held in memory only.
    pub fn to_toml(&self) -> Result<String, TomlError> {
        toml::to_string(&Written {
            texts: &self.texts[..self.written()],
        })
        .map_err(TomlError::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(text: &str, unix_ms: i64) -> Entry {
        Entry {
            text: text.to_owned(),
            unix_ms,
            microphone: "Innebygd mikrofon".to_owned(),
        }
    }

    fn texts(history: &History) -> Vec<&str> {
        history.entries().iter().map(|e| e.text.as_str()).collect()
    }

    #[test]
    fn keeps_the_five_latest_newest_first_by_default() {
        let mut history = History::default();
        assert!(history.latest().is_none());
        for n in 1..=7 {
            history.push(entry(&format!("Tekst {n}"), n), true);
        }
        assert_eq!(
            texts(&history),
            ["Tekst 7", "Tekst 6", "Tekst 5", "Tekst 4", "Tekst 3"]
        );
        assert_eq!(history.latest().unwrap().unix_ms, 7);
    }

    #[test]
    fn keeps_as_many_as_set_and_lowering_it_lets_the_oldest_go_at_once() {
        let mut history = History::default();
        assert!(!history.keep(10), "nothing to let go");
        for n in 1..=12 {
            history.push(entry(&format!("Tekst {n}"), n), true);
        }
        assert_eq!(history.entries().len(), 10);
        assert!(history.keep(3));
        assert_eq!(texts(&history), ["Tekst 12", "Tekst 11", "Tekst 10"]);
        assert!(!history.keep(5), "raising it brings nothing back");
        assert_eq!(history.entries().len(), 3);
        assert_eq!(
            History::from_toml(&history.to_toml().unwrap())
                .unwrap()
                .entries()
                .len(),
            3,
            "the file holds what is kept"
        );
    }

    #[test]
    fn a_number_this_version_does_not_offer_keeps_that_many_up_to_ten() {
        let mut history = History::default();
        history.keep(20);
        assert_eq!(history.size(), MOST);
        for n in 1..=12 {
            history.push(entry(&format!("Tekst {n}"), n), true);
        }
        assert_eq!(history.entries().len(), MOST);
        history.keep(7);
        assert_eq!(history.entries().len(), 7);
    }

    #[test]
    fn none_keeps_nothing_and_writes_nothing() {
        let mut history = History::default();
        history.push(entry("Tekst 1", 1), true);
        history.push(entry("Tekst 2", 2), true);
        assert!(history.keep(0));
        assert!(history.entries().is_empty());
        history.push(entry("Tekst 3", 3), true);
        assert!(history.entries().is_empty());
        assert!(!history.unsaved());
        assert_eq!(
            History::from_toml(&history.to_toml().unwrap())
                .unwrap()
                .entries(),
            []
        );
    }

    #[test]
    fn with_none_a_text_not_inserted_stays_in_memory_until_the_next_text() {
        let mut history = History::default();
        history.keep(0);
        history.push(entry("Ikke satt inn", 1), false);
        assert_eq!(texts(&history), ["Ikke satt inn"]);
        assert!(history.unsaved());
        assert!(
            History::from_toml(&history.to_toml().unwrap())
                .unwrap()
                .entries()
                .is_empty(),
            "never written"
        );
        assert!(!history.keep(0), "setting none again keeps it");

        history.push(entry("Heller ikke", 2), false);
        assert_eq!(
            texts(&history),
            ["Heller ikke"],
            "the next text takes its place"
        );
        history.push(entry("Satt inn", 3), true);
        assert!(
            history.entries().is_empty(),
            "and goes once one is inserted"
        );
    }

    #[test]
    fn choosing_none_keeps_a_newest_text_not_inserted_in_memory() {
        let mut history = History::default();
        history.push(entry("Satt inn", 1), true);
        history.push(entry("Ikke satt inn", 2), false);
        assert!(history.keep(0));
        assert_eq!(texts(&history), ["Ikke satt inn"]);
        assert!(history.unsaved());

        assert!(history.keep(3), "kept again, so written again");
        assert!(!history.unsaved());
        assert_eq!(
            History::from_toml(&history.to_toml().unwrap())
                .unwrap()
                .latest()
                .unwrap()
                .text,
            "Ikke satt inn"
        );
    }

    #[test]
    fn clearing_lets_every_text_go_one_held_in_memory_too() {
        let mut history = History::default();
        history.push(entry("Tekst 1", 1), true);
        history.push(entry("Tekst 2", 2), false);
        assert_eq!(history.clear(), 2);
        assert!(history.entries().is_empty());
        assert_eq!(history.clear(), 0);

        history.keep(0);
        history.push(entry("Ikke satt inn", 3), false);
        assert_eq!(history.clear(), 1);
        assert!(history.entries().is_empty());
        assert!(!history.keep(3), "nothing comes back when kept again");
    }

    #[test]
    fn replaces_the_text_of_the_entry_named_by_its_time_and_text() {
        let mut history = History::default();
        history.push(entry("Vi mercha den.", 1), true);
        history.push(entry("Vi mercha den.", 2), true);
        assert!(history.replace(1, "Vi mercha den.", "Vi merget den."));
        assert_eq!(texts(&history), ["Vi mercha den.", "Vi merget den."]);
        assert_eq!(history.entries()[1].unix_ms, 1, "the entry keeps its place");

        assert!(
            !history.replace(1, "Vi mercha den.", "Noe annet."),
            "the text has changed since"
        );
        assert!(!history.replace(3, "Vi mercha den.", "Noe annet."));
        assert_eq!(history.entries()[1].text, "Vi merget den.");
    }

    #[test]
    fn round_trips_through_toml_with_æøå() {
        let mut history = History::default();
        history.push(
            Entry {
                text: "Vi merget pull-requesten.".to_owned(),
                unix_ms: 1_764_250_000_000,
                microphone: "Shure MV7".to_owned(),
            },
            true,
        );
        history.push(
            Entry {
                text: "Hei, dette er en prøve med «æøå» og \"sitat\"\npå to linjer.".to_owned(),
                unix_ms: 1_764_250_060_000,
                microphone: "MacBook Pro-mikrofon".to_owned(),
            },
            true,
        );
        let toml = history.to_toml().unwrap();
        assert_eq!(History::from_toml(&toml).unwrap(), history);
    }

    #[test]
    fn reads_an_empty_file_as_an_empty_history() {
        assert_eq!(History::from_toml("").unwrap(), History::default());
    }

    #[test]
    fn reads_entries_missing_a_time_or_microphone() {
        let history = History::from_toml(
            r#"
            [[texts]]
            text = "Hei, dette er en prøve"
            "#,
        )
        .unwrap();
        let latest = history.latest().unwrap();
        assert_eq!(latest.text, "Hei, dette er en prøve");
        assert_eq!(latest.unix_ms, 0);
        assert_eq!(latest.microphone, "");
    }

    #[test]
    fn reads_only_the_first_ten_of_a_longer_file() {
        let file: String = (1..=12)
            .map(|n| format!("[[texts]]\ntext = \"Tekst {n}\"\nunix_ms = {n}\nfavoritt = true\n"))
            .collect();
        let history = History::from_toml(&file).unwrap();
        assert_eq!(history.entries().len(), MOST);
        assert_eq!(history.latest().unwrap().text, "Tekst 1");
    }

    #[test]
    fn a_broken_file_says_where() {
        let error = History::from_toml("[[texts]]\ntext = \"uten slutt\n").unwrap_err();
        assert!(error.to_string().contains("line 2"), "{error}");
    }
}
