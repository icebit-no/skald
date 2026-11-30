//! Historikk: how many texts Skald keeps, «Tøm historikken», the latest texts with «Kopier», and
//! correcting a word: «Bytt "mercha" med [merget]», with «Rett dette automatisk neste gang» and «Legg til
//! "merget" i Kenningar» (docs/design.md, History).

use skald_core::config::Language;
use skald_core::history;

use crate::action::{Action, Change};
use crate::general::{Choice, Choices};
use crate::model::SettingsModel;
use crate::words;

#[derive(Debug, Clone, PartialEq)]
pub struct HistoryTab {
    /// The written standard of the tab's words and messages (D-66).
    pub say: Language,
    /// «Ingen», «3», «5», «10»; the one Skald keeps is selected.
    pub size: Choices<u32>,
    /// Under the choices when the configuration names a number they do not offer.
    pub size_note: Option<String>,
    /// Nothing is kept, so a text shown is one held in memory because it could not be inserted.
    pub keeps_none: bool,
    /// Newest first.
    pub entries: Vec<HistoryRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRow {
    pub text: String,
    pub unix_ms: i64,
    /// When and with which microphone: «for 2 minutter siden · Shure MV7».
    pub details: String,
    /// The text cut into words and what stands between them, so a word can be clicked.
    pub pieces: Vec<Piece>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    pub text: String,
    pub is_word: bool,
}

/// The words picked in one entry, from the first piece to the last, both words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pick {
    pub entry: usize,
    pub first: usize,
    pub last: usize,
}

impl HistoryTab {
    /// `now_ms` is the clock's time, so the tab says how long ago each take ended.
    pub fn of(model: &SettingsModel, now_ms: i64) -> Self {
        let say = model.config.language;
        let size = model.config.history_size;
        let kept = (size as usize).min(history::MOST);
        Self {
            say,
            size: Choices {
                options: history::SIZES
                    .into_iter()
                    .map(|value| Choice {
                        selected: value as usize == kept,
                        label: match value {
                            0 => say.pick("Ingen", "Ingen").into(),
                            n => n.to_string().into(),
                        },
                        value,
                    })
                    .collect(),
                unknown: (!history::SIZES.contains(&size)).then(|| size.to_string()),
            },
            size_note: (!history::SIZES.contains(&size)).then(|| {
                say.pick(
                    format!("Satt til {size} i filen, så Skald tar vare på {kept}."),
                    format!("Sett til {size} i fila, så Skald tek vare på {kept}."),
                )
            }),
            keeps_none: kept == 0,
            entries: model
                .state
                .history
                .entries()
                .iter()
                .map(|entry| {
                    let mut details: Vec<String> =
                        words::ago(entry.unix_ms, now_ms, say).into_iter().collect();
                    if !entry.microphone.is_empty() {
                        details.push(entry.microphone.clone());
                    }
                    HistoryRow {
                        text: entry.text.clone(),
                        unix_ms: entry.unix_ms,
                        details: details.join(" · "),
                        pieces: pieces(&entry.text),
                    }
                })
                .collect(),
        }
    }

    /// Choosing how many texts to keep, by the choice's place; `None` when it is the number already set.
    pub fn choose_size(&self, index: usize) -> Option<Change> {
        self.size.choose(index, Change::HistorySize)
    }

    /// «Tøm historikken» has something to clear.
    pub fn can_clear(&self) -> bool {
        !self.entries.is_empty()
    }

    /// Clicking a word picks it. With `extend`, a pick in the same entry grows to reach the word, so a
    /// correction can cover words the model split, as «Post gres SQL».
    pub fn pick(&self, entry: usize, piece: usize, extend: Option<Pick>) -> Option<Pick> {
        let row = self.entries.get(entry)?;
        if !row.pieces.get(piece)?.is_word {
            return None;
        }
        Some(match extend {
            Some(pick) if pick.entry == entry => Pick {
                entry,
                first: pick.first.min(piece),
                last: pick.last.max(piece),
            },
            _ => Pick {
                entry,
                first: piece,
                last: piece,
            },
        })
    }

    /// The picked words as the text has them.
    pub fn picked(&self, pick: Pick) -> Option<String> {
        let row = self.entries.get(pick.entry)?;
        Some(
            row.pieces
                .get(pick.first..=pick.last)?
                .iter()
                .map(|piece| piece.text.as_str())
                .collect(),
        )
    }

    /// «Bytt»: the entry with the picked words replaced, and what the two boxes ask for. A replacement
    /// written in lower case takes a capital first letter where the picked words had one, as a correction
    /// does.
    pub fn fix(
        &self,
        pick: Pick,
        replacement: &str,
        correct_next_time: bool,
        add_to_vocabulary: bool,
    ) -> Result<Vec<Action>, String> {
        let replacement = replacement.trim();
        if replacement.is_empty() {
            return Err(self
                .say
                .pick(
                    "Skriv hva det skal byttes med.",
                    "Skriv kva det skal bytast med.",
                )
                .to_owned());
        }
        let (Some(row), Some(wrong)) = (self.entries.get(pick.entry), self.picked(pick)) else {
            return Ok(Vec::new());
        };
        let mut actions = Vec::new();
        if replacement != wrong {
            let written = capitalised_like(replacement, &wrong);
            let after: String = row.pieces[..pick.first]
                .iter()
                .map(|piece| piece.text.as_str())
                .chain([written.as_str()])
                .chain(row.pieces[pick.last + 1..].iter().map(|p| p.text.as_str()))
                .collect();
            actions.push(Action::CorrectHistory {
                unix_ms: row.unix_ms,
                before: row.text.clone(),
                after,
            });
            if correct_next_time {
                actions.push(Action::Change(Change::AddCorrection {
                    from: wrong,
                    to: replacement.to_owned(),
                }));
            }
        }
        if add_to_vocabulary {
            actions.push(Action::Change(Change::AddWord(replacement.to_owned())));
        }
        Ok(actions)
    }
}

pub fn size_title(say: Language) -> &'static str {
    say.pick("Tekster Skald tar vare på", "Tekstar Skald tek vare på")
}

pub fn size_help(say: Language) -> &'static str {
    say.pick(
        "Bare på denne maskinen, i Siste tekster i menyen og her.",
        "Berre på denne maskina, i Siste tekstar i menyen og her.",
    )
}

/// «Tøm historikken», which asks «Tøm nå?» once before it clears, so a slip of the mouse loses nothing.
pub fn clear_label(asking: bool, say: Language) -> &'static str {
    if asking {
        say.pick("Tøm nå?", "Tøm no?")
    } else {
        say.pick("Tøm historikken", "Tøm historikken")
    }
}

/// What the list says in place of texts, or above the one text held while nothing is kept.
pub fn empty_or_held(keeps_none: bool, held: bool, say: Language) -> &'static str {
    match (keeps_none, held) {
        (true, true) => say.pick(
            "Teksten ble ikke satt inn, så den ligger her til neste opptak.",
            "Teksten vart ikkje sett inn, så han ligg her til neste opptak.",
        ),
        (true, false) => say.pick(
            "Skald tar ikke vare på tekstene.",
            "Skald tek ikkje vare på tekstane.",
        ),
        (false, _) => say.pick("Ingen tekster ennå.", "Ingen tekstar enno."),
    }
}

/// «Bytt "mercha" med», «Byt "mercha" med» in nynorsk.
pub fn replace_label(wrong: &str, say: Language) -> String {
    say.pick(
        format!("Bytt \"{wrong}\" med"),
        format!("Byt \"{wrong}\" med"),
    )
}

/// «Legg til "merget" i Kenningar», which reads the same in nynorsk.
pub fn add_word_label(replacement: &str) -> String {
    format!("Legg til \"{}\" i Kenningar", replacement.trim())
}

pub fn correct_next_time(say: Language) -> &'static str {
    say.pick(
        "Rett dette automatisk neste gang",
        "Rett dette automatisk neste gong",
    )
}

/// Letters and digits make a word, as corrections see them; everything else stands between words.
fn pieces(text: &str) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    for c in text.chars() {
        let is_word = c.is_alphanumeric();
        match pieces.last_mut() {
            Some(last) if last.is_word == is_word => last.text.push(c),
            _ => pieces.push(Piece {
                text: c.to_string(),
                is_word,
            }),
        }
    }
    pieces
}

fn capitalised_like(replacement: &str, original: &str) -> String {
    let starts_upper = original.chars().next().is_some_and(char::is_uppercase);
    if !starts_upper || replacement.chars().any(char::is_uppercase) {
        return replacement.to_owned();
    }
    let mut chars = replacement.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use skald_core::history::Entry;

    use super::*;

    const NOW: i64 = 1_795_800_000_000;

    fn tab(texts: &[&str]) -> HistoryTab {
        let mut model = SettingsModel::default();
        for (age, text) in texts.iter().enumerate().rev() {
            model.state.history.push(
                Entry {
                    text: (*text).to_owned(),
                    unix_ms: NOW - age as i64 * 120_000,
                    microphone: "Shure MV7".to_owned(),
                },
                true,
            );
        }
        HistoryTab::of(&model, NOW)
    }

    #[test]
    fn shows_the_texts_newest_first_with_when_and_where() {
        let tab = tab(&["Vi mercha den.", "Hei, dette er en prøve."]);
        let rows: Vec<(&str, &str)> = tab
            .entries
            .iter()
            .map(|row| (row.text.as_str(), row.details.as_str()))
            .collect();
        assert_eq!(
            rows,
            [
                ("Vi mercha den.", "nå nettopp · Shure MV7"),
                (
                    "Hei, dette er en prøve.",
                    "for 2 minutter siden · Shure MV7"
                )
            ]
        );
        assert!(
            HistoryTab::of(&SettingsModel::default(), NOW)
                .entries
                .is_empty()
        );
    }

    fn with_size(size: u32, language: Language) -> HistoryTab {
        let mut model = SettingsModel::default();
        model.config.history_size = size;
        model.config.language = language;
        HistoryTab::of(&model, NOW)
    }

    fn chosen(tab: &HistoryTab) -> Vec<&str> {
        tab.size
            .options
            .iter()
            .filter(|choice| choice.selected)
            .map(|choice| choice.label.as_ref())
            .collect()
    }

    #[test]
    fn the_number_kept_is_a_row_of_four_choices_five_by_default() {
        let tab = HistoryTab::of(&SettingsModel::default(), NOW);
        let labels: Vec<&str> = tab.size.options.iter().map(|c| c.label.as_ref()).collect();
        assert_eq!(labels, ["Ingen", "3", "5", "10"]);
        assert_eq!(chosen(&tab), ["5"]);
        assert_eq!(tab.size_note, None);
        assert!(!tab.keeps_none);
        assert_eq!(tab.choose_size(2), None, "already set");
        assert_eq!(tab.choose_size(0), Some(Change::HistorySize(0)));
        assert_eq!(tab.choose_size(3), Some(Change::HistorySize(10)));

        let none = with_size(0, Language::Bokmal);
        assert_eq!(chosen(&none), ["Ingen"]);
        assert!(none.keeps_none);
    }

    #[test]
    fn a_number_the_choices_do_not_offer_says_what_skald_keeps() {
        let seven = with_size(7, Language::Bokmal);
        assert!(chosen(&seven).is_empty());
        assert_eq!(
            seven.size_note.as_deref(),
            Some("Satt til 7 i filen, så Skald tar vare på 7.")
        );
        assert_eq!(
            seven.choose_size(2),
            Some(Change::HistorySize(5)),
            "any choice writes over it"
        );

        let twenty = with_size(20, Language::Nynorsk);
        assert_eq!(chosen(&twenty), ["10"], "it keeps ten");
        assert_eq!(
            twenty.size_note.as_deref(),
            Some("Sett til 20 i fila, så Skald tek vare på 10.")
        );
        assert_eq!(twenty.choose_size(3), Some(Change::HistorySize(10)));
    }

    #[test]
    fn clearing_asks_once_and_has_nothing_to_clear_in_an_empty_history() {
        assert!(tab(&["Vi mercha den."]).can_clear());
        assert!(!tab(&[]).can_clear());
        assert_eq!(clear_label(false, Language::Bokmal), "Tøm historikken");
        assert_eq!(clear_label(true, Language::Bokmal), "Tøm nå?");
        assert_eq!(clear_label(true, Language::Nynorsk), "Tøm no?");
    }

    #[test]
    fn with_none_kept_a_text_not_inserted_shows_until_the_next_take() {
        let mut model = SettingsModel::default();
        model.config.history_size = 0;
        model.state.history.keep(0);
        model.state.history.push(
            Entry {
                text: "Ikke satt inn.".to_owned(),
                unix_ms: NOW,
                microphone: String::new(),
            },
            false,
        );
        let tab = HistoryTab::of(&model, NOW);
        assert!(tab.keeps_none);
        assert_eq!(tab.entries.len(), 1);
        assert!(tab.can_clear());
        assert_eq!(
            empty_or_held(true, true, Language::Bokmal),
            "Teksten ble ikke satt inn, så den ligger her til neste opptak."
        );
        assert_eq!(
            empty_or_held(true, false, Language::Bokmal),
            "Skald tar ikke vare på tekstene."
        );
        assert_eq!(
            empty_or_held(false, false, Language::Bokmal),
            "Ingen tekster ennå."
        );
    }

    #[test]
    fn the_new_words_are_nynorsk_in_nynorsk() {
        let say = Language::Nynorsk;
        let twenty = with_size(20, say);
        for text in [
            size_title(say),
            size_help(say),
            clear_label(false, say),
            clear_label(true, say),
            empty_or_held(true, true, say),
            empty_or_held(true, false, say),
            empty_or_held(false, false, say),
            twenty.size_note.as_deref().unwrap(),
            &twenty.size.options[0].label,
        ] {
            skald_core::nynorsk_check::assert_nynorsk(text);
        }
    }

    #[test]
    fn cuts_a_text_into_words_with_æøå_and_what_stands_between() {
        let tab = tab(&["Bø i Telemark, pull-requesten."]);
        let pieces: Vec<(&str, bool)> = tab.entries[0]
            .pieces
            .iter()
            .map(|piece| (piece.text.as_str(), piece.is_word))
            .collect();
        assert_eq!(
            pieces,
            [
                ("Bø", true),
                (" ", false),
                ("i", true),
                (" ", false),
                ("Telemark", true),
                (", ", false),
                ("pull", true),
                ("-", false),
                ("requesten", true),
                (".", false)
            ]
        );
    }

    #[test]
    fn a_pick_is_one_word_and_grows_within_its_entry() {
        let tab = tab(&["Bruk Post gres SQL her.", "Annen tekst."]);
        assert_eq!(tab.pick(0, 1, None), None, "a space is not a word");
        let pick = tab.pick(0, 2, None).unwrap();
        assert_eq!(tab.picked(pick).as_deref(), Some("Post"));
        let pick = tab.pick(0, 6, Some(pick)).unwrap();
        assert_eq!(tab.picked(pick).as_deref(), Some("Post gres SQL"));
        let other = tab.pick(1, 0, Some(pick)).unwrap();
        assert_eq!(tab.picked(other).as_deref(), Some("Annen"), "a new pick");
    }

    #[test]
    fn bytt_corrects_the_entry_and_does_what_the_boxes_ask() {
        let tab = tab(&["Mercha du den?"]);
        let pick = tab.pick(0, 0, None).unwrap();
        assert_eq!(
            replace_label("Mercha", Language::Bokmal),
            "Bytt \"Mercha\" med"
        );
        assert_eq!(
            replace_label("Mercha", Language::Nynorsk),
            "Byt \"Mercha\" med"
        );
        assert_eq!(
            correct_next_time(Language::Nynorsk),
            "Rett dette automatisk neste gong"
        );
        assert_eq!(
            add_word_label(" merget "),
            "Legg til \"merget\" i Kenningar"
        );
        assert_eq!(
            tab.fix(pick, "merget", true, true),
            Ok(vec![
                Action::CorrectHistory {
                    unix_ms: NOW,
                    before: "Mercha du den?".into(),
                    after: "Merget du den?".into(),
                },
                Action::Change(Change::AddCorrection {
                    from: "Mercha".into(),
                    to: "merget".into()
                }),
                Action::Change(Change::AddWord("merget".into())),
            ])
        );
        assert_eq!(
            tab.fix(pick, "merget", false, false),
            Ok(vec![Action::CorrectHistory {
                unix_ms: NOW,
                before: "Mercha du den?".into(),
                after: "Merget du den?".into(),
            }])
        );
        assert_eq!(
            tab.fix(pick, " ", true, false),
            Err("Skriv hva det skal byttes med.".into())
        );
    }

    #[test]
    fn a_replacement_with_capitals_is_written_as_given() {
        let tab = tab(&["bruk post gres sql her"]);
        let pick = tab.pick(0, 2, None).unwrap();
        let pick = tab.pick(0, 6, Some(pick)).unwrap();
        let actions = tab.fix(pick, "PostgreSQL", true, false).unwrap();
        assert_eq!(
            actions,
            [
                Action::CorrectHistory {
                    unix_ms: NOW,
                    before: "bruk post gres sql her".into(),
                    after: "bruk PostgreSQL her".into(),
                },
                Action::Change(Change::AddCorrection {
                    from: "post gres sql".into(),
                    to: "PostgreSQL".into()
                }),
            ]
        );
    }

    #[test]
    fn the_same_word_again_only_adds_it_to_the_vocabulary() {
        let tab = tab(&["Vi bruker Skald."]);
        let pick = tab.pick(0, 4, None).unwrap();
        assert_eq!(tab.fix(pick, "Skald", true, false), Ok(Vec::new()));
        assert_eq!(
            tab.fix(pick, "Skald", true, true),
            Ok(vec![Action::Change(Change::AddWord("Skald".into()))])
        );
    }

    #[test]
    fn in_nynorsk_historikk_says_when_and_refuses_in_nynorsk() {
        let mut model = SettingsModel::default();
        model.config.language = Language::Nynorsk;
        model.state.history.push(
            Entry {
                text: "Vi mercha den.".to_owned(),
                unix_ms: NOW - 3 * 60_000,
                microphone: "Shure MV7".to_owned(),
            },
            true,
        );
        let tab = HistoryTab::of(&model, NOW);
        assert_eq!(tab.entries[0].details, "for 3 minutt sidan · Shure MV7");
        let pick = tab.pick(0, 2, None).unwrap();
        assert_eq!(
            tab.fix(pick, "  ", true, false),
            Err("Skriv kva det skal bytast med.".to_owned())
        );
        for text in [
            tab.entries[0].details.as_str(),
            &replace_label("mercha", Language::Nynorsk),
            correct_next_time(Language::Nynorsk),
        ] {
            skald_core::nynorsk_check::assert_nynorsk(text);
        }
    }
}
