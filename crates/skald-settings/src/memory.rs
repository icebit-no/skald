//! Talemodell's «Minnet på skjermkortet»: whether the model lies in memory, how much of it Skald takes beside
//! everything else, the button that frees it or loads the model again, and how long the model stays there unused
//! (docs/design.md, Settings; D-111).

use skald_core::config::{FREE_MEMORY_AFTER, Language};
use skald_core::memory::{Memory, ModelInMemory, Place, gigabytes};

use crate::action::{Action, Change};
use crate::general::{Choice, Choices};
use crate::model::SettingsModel;

#[derive(Debug, Clone, PartialEq)]
pub struct MemorySection {
    pub heading: &'static str,
    /// «3,2 av 16 GB · 20 %», at the heading's end.
    pub total: Option<String>,
    /// Whether the model lies in memory.
    pub status: &'static str,
    /// What that means for the next take.
    pub detail: String,
    pub button: MemoryButton,
    /// `None` until the memory has been asked for, or where the system does not say.
    pub shares: Option<Shares>,
    /// «15 min», «30 min», «1 time», «4 timer», «Aldri»; the one set is selected.
    pub after: Choices<u32>,
    /// What happens after the time chosen, or what a number the choices do not offer comes to.
    pub after_help: String,
}

/// «Frigjør minnet», greyed while the model loads, or «Last inn nå».
#[derive(Debug, Clone, PartialEq)]
pub struct MemoryButton {
    pub label: &'static str,
    pub enabled: bool,
    pub action: Action,
}

/// The memory as the bar shows it and the words under it name it: Skald's share, everyone else's, what is free.
#[derive(Debug, Clone, PartialEq)]
pub struct Shares {
    /// Of the whole, from 0 to 1.
    pub skald: f32,
    pub others: f32,
    /// Each part's name and size, in the bar's order.
    pub parts: [(&'static str, String); 3],
}

/// Beside the choices of how long.
pub fn after_title(say: Language) -> &'static str {
    say.pick(
        "Frigjør minnet når Skald ikke er brukt på",
        "Frigjer minnet når Skald ikkje er brukt på",
    )
}

impl MemorySection {
    pub fn of(model: &SettingsModel) -> Self {
        let say = model.config.language;
        let hold_key = &model.config.hold_key;
        let key = if hold_key.is_known() {
            hold_key.name_in(say)
        } else {
            say.pick("tasten", "tasten").to_owned()
        };
        let (status, detail) = match model.model_in_memory {
            ModelInMemory::Loaded => (
                say.pick("Talemodellen ligger i minnet", "Talemodellen ligg i minnet"),
                say.pick(
                    format!("Den er klar med en gang du holder {key}."),
                    format!("Han er klar med ein gong du held {key}."),
                ),
            ),
            ModelInMemory::Loading => (
                say.pick("Laster inn talemodellen …", "Lastar inn talemodellen …"),
                say.pick(
                    "Et opptak du gjør nå, venter til den er klar.",
                    "Eit opptak du gjer no, ventar til han er klar.",
                )
                .to_owned(),
            ),
            ModelInMemory::Freed => (
                say.pick(
                    "Talemodellen er ikke i minnet",
                    "Talemodellen er ikkje i minnet",
                ),
                say.pick(
                    format!("Hold {key} som vanlig. Modellen lastes inn igjen mens du snakker."),
                    format!("Hald {key} som vanleg. Modellen blir lasta inn att medan du snakkar."),
                ),
            ),
        };
        Self {
            heading: match model.memory.map(|memory| memory.place) {
                Some(Place::Card) => say.pick("Minnet på skjermkortet", "Minnet på skjermkortet"),
                Some(Place::Machine) => say.pick("Minnet i maskinen", "Minnet i maskina"),
                None => say.pick("Minnet", "Minnet"),
            },
            total: model
                .memory
                .map(|memory| format!("{} · {} %", memory.of_total(), memory.percent())),
            status,
            detail,
            button: MemoryButton::of(model.model_in_memory, say),
            shares: model.memory.map(|memory| Shares::of(&memory, say)),
            after: after(model.config.free_memory_after, say),
            after_help: after_help(model.config.free_memory_after, &key, say),
        }
    }

    /// Choosing how long, by the choice's place; `None` when it is the time already set.
    pub fn choose_after(&self, index: usize) -> Option<Change> {
        self.after.choose(index, Change::FreeMemoryAfter)
    }
}

impl MemoryButton {
    fn of(model: ModelInMemory, say: Language) -> Self {
        if model == ModelInMemory::Freed {
            return Self {
                label: say.pick("Last inn nå", "Last inn no"),
                enabled: true,
                action: Action::LoadModel,
            };
        }
        Self {
            label: say.pick("Frigjør minnet", "Frigjer minnet"),
            enabled: model == ModelInMemory::Loaded,
            action: Action::FreeMemory,
        }
    }
}

impl Shares {
    fn of(memory: &Memory, say: Language) -> Self {
        let of_total = |bytes: u64| bytes as f32 / memory.total as f32;
        Self {
            skald: of_total(memory.skald),
            others: of_total(memory.others),
            parts: [
                ("Skald", gigabytes(memory.skald)),
                (
                    say.pick("Andre programmer", "Andre program"),
                    gigabytes(memory.others),
                ),
                (say.pick("Ledig", "Ledig"), gigabytes(memory.free())),
            ],
        }
    }
}

fn after(minutes: u32, say: Language) -> Choices<u32> {
    Choices {
        options: FREE_MEMORY_AFTER
            .into_iter()
            .map(|value| Choice {
                selected: value == minutes,
                label: match value {
                    0 => say.pick("Aldri", "Aldri").into(),
                    60 => say.pick("1 time", "1 time").into(),
                    n if n % 60 == 0 => {
                        let hours = n / 60;
                        say.pick(format!("{hours} timer"), format!("{hours} timar"))
                            .into()
                    }
                    n => format!("{n} min").into(),
                },
                value,
            })
            .collect(),
        unknown: (!FREE_MEMORY_AFTER.contains(&minutes)).then(|| minutes.to_string()),
    }
}

fn after_help(minutes: u32, key: &str, say: Language) -> String {
    if minutes == 0 {
        return say
            .pick(
                "Modellen blir i minnet til du frigjør det selv eller avslutter Skald.",
                "Modellen blir i minnet til du frigjer det sjølv eller avsluttar Skald.",
            )
            .to_owned();
    }
    if !FREE_MEMORY_AFTER.contains(&minutes) {
        return say.pick(
            format!("Satt til {minutes} minutter i filen."),
            format!("Sett til {minutes} minutt i fila."),
        );
    }
    say.pick(
        format!("Modellen lastes inn igjen neste gang du holder {key}."),
        format!("Modellen blir lasta inn att neste gong du held {key}."),
    )
}

#[cfg(test)]
mod tests {
    use skald_core::config::HoldKey;
    use skald_core::nynorsk_check::assert_nynorsk;

    use super::*;

    const MB: u64 = 1 << 20;

    fn model(in_memory: ModelInMemory) -> SettingsModel {
        let mut model = SettingsModel {
            model_in_memory: in_memory,
            memory: Memory::new(Place::Card, 16_303 * MB, 3_271 * MB, 1_494 * MB),
            ..SettingsModel::default()
        };
        model.config.hold_key = HoldKey::Function(13);
        model
    }

    #[test]
    fn a_model_in_memory_shows_what_it_takes_beside_the_rest_and_can_be_freed() {
        let section = MemorySection::of(&model(ModelInMemory::Loaded));
        assert_eq!(section.heading, "Minnet på skjermkortet");
        assert_eq!(section.total.as_deref(), Some("3,2 av 16 GB · 20 %"));
        assert_eq!(section.status, "Talemodellen ligger i minnet");
        assert_eq!(section.detail, "Den er klar med en gang du holder F13.");
        assert_eq!(
            section.button,
            MemoryButton {
                label: "Frigjør minnet",
                enabled: true,
                action: Action::FreeMemory,
            }
        );
        let shares = section.shares.unwrap();
        assert!((shares.skald - 0.2).abs() < 0.005, "{}", shares.skald);
        assert!((shares.others - 0.092).abs() < 0.005, "{}", shares.others);
        assert_eq!(
            shares.parts,
            [
                ("Skald", "3,2 GB".to_owned()),
                ("Andre programmer", "1,5 GB".to_owned()),
                ("Ledig", "11,3 GB".to_owned()),
            ]
        );
    }

    #[test]
    fn a_model_out_of_memory_can_be_loaded_again_and_one_loading_cannot_be_freed() {
        let freed = MemorySection::of(&model(ModelInMemory::Freed));
        assert_eq!(freed.status, "Talemodellen er ikke i minnet");
        assert_eq!(
            freed.detail,
            "Hold F13 som vanlig. Modellen lastes inn igjen mens du snakker."
        );
        assert_eq!(freed.button.label, "Last inn nå");
        assert_eq!(freed.button.action, Action::LoadModel);
        assert!(freed.button.enabled);

        let loading = MemorySection::of(&model(ModelInMemory::Loading));
        assert_eq!(loading.status, "Laster inn talemodellen …");
        assert_eq!(loading.button.label, "Frigjør minnet");
        assert!(!loading.button.enabled);
    }

    #[test]
    fn the_heading_says_whose_memory_it_is_and_nothing_is_shown_that_is_not_known() {
        let mut mac = model(ModelInMemory::Loaded);
        mac.memory = Memory::new(Place::Machine, 48 << 30, 2 << 30, 20 << 30);
        assert_eq!(MemorySection::of(&mac).heading, "Minnet i maskinen");
        mac.memory = None;
        let unknown = MemorySection::of(&mac);
        assert_eq!(unknown.heading, "Minnet");
        assert_eq!((unknown.total, unknown.shares), (None, None));
    }

    #[test]
    fn how_long_is_one_of_five_and_a_number_from_the_file_is_told() {
        let labels = |section: &MemorySection| -> Vec<(String, bool)> {
            section
                .after
                .options
                .iter()
                .map(|choice| (choice.label.to_string(), choice.selected))
                .collect()
        };
        let mut model = model(ModelInMemory::Loaded);
        let hour = MemorySection::of(&model);
        assert_eq!(
            labels(&hour),
            [
                ("15 min".to_owned(), false),
                ("30 min".to_owned(), false),
                ("1 time".to_owned(), true),
                ("4 timer".to_owned(), false),
                ("Aldri".to_owned(), false),
            ]
        );
        assert_eq!(
            hour.after_help,
            "Modellen lastes inn igjen neste gang du holder F13."
        );
        assert_eq!(hour.choose_after(2), None, "already set");
        assert_eq!(hour.choose_after(4), Some(Change::FreeMemoryAfter(0)));

        model.config.free_memory_after = 0;
        assert_eq!(
            MemorySection::of(&model).after_help,
            "Modellen blir i minnet til du frigjør det selv eller avslutter Skald."
        );
        model.config.free_memory_after = 90;
        let by_hand = MemorySection::of(&model);
        assert!(labels(&by_hand).iter().all(|(_, selected)| !selected));
        assert_eq!(by_hand.after_help, "Satt til 90 minutter i filen.");
        assert_eq!(by_hand.choose_after(2), Some(Change::FreeMemoryAfter(60)));
    }

    #[test]
    fn in_nynorsk_every_word_is_nynorsk() {
        assert_nynorsk(after_title(Language::Nynorsk));
        for in_memory in [
            ModelInMemory::Loaded,
            ModelInMemory::Loading,
            ModelInMemory::Freed,
        ] {
            for (place, minutes) in [(Place::Card, 240), (Place::Machine, 0), (Place::Card, 90)] {
                let mut model = model(in_memory);
                model.config.language = Language::Nynorsk;
                model.config.free_memory_after = minutes;
                model.memory = Memory::new(place, 16 << 30, 3 << 30, 1 << 30);
                let section = MemorySection::of(&model);
                for text in [
                    section.heading,
                    section.status,
                    &section.detail,
                    section.button.label,
                    &section.after_help,
                ] {
                    assert_nynorsk(text);
                }
                for choice in &section.after.options {
                    assert_nynorsk(&choice.label);
                }
                for (name, _) in section.shares.unwrap().parts {
                    assert_nynorsk(name);
                }
            }
        }
        let mut model = model(ModelInMemory::Freed);
        model.config.language = Language::Nynorsk;
        assert_eq!(
            MemorySection::of(&model).detail,
            "Hald F13 som vanleg. Modellen blir lasta inn att medan du snakkar."
        );
    }
}
