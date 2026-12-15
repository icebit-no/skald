//! The menu as data (docs/design.md, Menu): what it holds for a given [`TrayModel`], with its texts,
//! checks and shortcuts. Each platform draws these entries as they are; none of them decides what the
//! menu holds. Its texts are in the written standard the model names, bokmål or nynorsk (D-66), so the
//! menu changes language with the setting.

use skald_core::config::{HoldKey, Language};
use skald_core::memory::ModelInMemory;

use crate::model::{Action, Activity, TrayModel};

/// How many characters of a latest text its entry shows before it is cut with «…»; the whole text is
/// its tooltip and what it copies.
pub const TEXT_TITLE_CHARS: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// A line that does nothing when chosen: in the menu's text colour, or greyed.
    Label {
        title: String,
        greyed: bool,
    },
    Choice(Choice),
    /// Greyed when it holds nothing.
    Submenu {
        title: String,
        entries: Vec<Entry>,
    },
    Separator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub title: String,
    pub action: Action,
    pub enabled: bool,
    /// A tick before the title.
    pub checked: bool,
    /// The microphone held ahead of the order (D-20), marked with a pin: the word for the pin, which a
    /// screen reader says and Linux's menu writes, since it has no pin.
    pub pinned: Option<&'static str>,
    pub tooltip: Option<String>,
    /// The key that chooses it with ⌘ while the menu is open.
    pub shortcut: Option<char>,
}

impl Choice {
    fn new(title: impl Into<String>, action: Action) -> Self {
        Self {
            title: title.into(),
            action,
            enabled: true,
            checked: false,
            pinned: None,
            tooltip: None,
            shortcut: None,
        }
    }
}

impl TrayModel {
    /// The menu, top to bottom. It is the same whatever a take is doing; the icon shows that. What it says of
    /// the model's memory follows the model in and out of it.
    pub fn menu(&self) -> Vec<Entry> {
        let say = self.language;
        let heading = format!("Skald · {}", language_in_text(self.language));
        let mut menu = vec![Entry::Label {
            title: heading,
            greyed: false,
        }];
        if let Some(hint) = hint(&self.hold_key, say) {
            menu.push(Entry::Label {
                title: hint,
                greyed: true,
            });
        }
        menu.push(Entry::Label {
            title: self.memory_line(),
            greyed: true,
        });
        menu.extend([
            Entry::Separator,
            Entry::Choice(self.memory_choice()),
            Entry::Separator,
            Entry::Choice(self.newest_text_choice()),
            Entry::Submenu {
                title: say.pick("Mikrofon", "Mikrofon").to_owned(),
                entries: self.microphone_entries(),
            },
            Entry::Submenu {
                title: say.pick("Siste tekster", "Siste tekstar").to_owned(),
                entries: self.text_entries(),
            },
            Entry::Submenu {
                title: say.pick("Skriftspråk", "Skriftspråk").to_owned(),
                entries: self.language_entries(),
            },
            Entry::Separator,
        ]);
        if let Some(version) = &self.restart_version {
            menu.push(Entry::Choice(Choice::new(
                restart_version(version, say),
                Action::RestartToUpdate,
            )));
        } else if let Some(version) = &self.new_version {
            menu.push(Entry::Choice(Choice::new(
                new_version(version, say),
                Action::OpenAbout,
            )));
        }
        menu.extend([
            Entry::Choice(Choice {
                shortcut: Some(','),
                ..Choice::new(
                    say.pick("Innstillinger …", "Innstillingar …"),
                    Action::OpenSettings,
                )
            }),
            Entry::Separator,
            Entry::Choice(Choice {
                shortcut: Some('q'),
                ..Choice::new(say.pick("Avslutt Skald", "Avslutt Skald"), Action::Quit)
            }),
        ]);
        menu
    }

    /// The greyed line on the model's memory: how much of it Skald takes, or that the model is not there.
    fn memory_line(&self) -> String {
        let say = self.language;
        match (self.model, &self.memory) {
            (ModelInMemory::Loading, _) => say
                .pick("Laster inn talemodellen …", "Lastar inn talemodellen …")
                .to_owned(),
            (ModelInMemory::Loaded, Some(memory)) => {
                let (used, percent) = (memory.of_total(), memory.percent());
                say.pick(
                    format!("Skald bruker {used} minne ({percent} %)"),
                    format!("Skald brukar {used} minne ({percent} %)"),
                )
            }
            (ModelInMemory::Loaded, None) => say
                .pick("Talemodellen ligger i minnet", "Talemodellen ligg i minnet")
                .to_owned(),
            (ModelInMemory::Freed, _) => say
                .pick(
                    "Talemodellen er ikke i minnet",
                    "Talemodellen er ikkje i minnet",
                )
                .to_owned(),
        }
    }

    /// The entry that takes the model out of memory, greyed while it loads, or that loads it again (D-111).
    fn memory_choice(&self) -> Choice {
        let say = self.language;
        if self.model == ModelInMemory::Freed {
            return Choice::new(
                say.pick("Last inn talemodellen nå", "Last inn talemodellen no"),
                Action::LoadModel,
            );
        }
        Choice {
            enabled: self.model == ModelInMemory::Loaded,
            ..Choice::new(
                say.pick("Frigjør minnet", "Frigjer minnet"),
                Action::FreeMemory,
            )
        }
    }

    /// What the item tells a screen reader, and shows when the pointer rests on it: the app's name and,
    /// during a take, the state as the overlay names it, or that the model is out of memory (docs/design.md,
    /// Menu).
    pub fn spoken_name(&self) -> &'static str {
        let say = self.language;
        match self.activity {
            Activity::Idle if self.is_resting() => {
                say.pick("Skald · Minnet er frigjort", "Skald · Minnet er frigjort")
            }
            Activity::Idle => "Skald",
            Activity::Recording => say.pick("Skald · Opptak", "Skald · Opptak"),
            // «rister» is nynorsk as well as bokmål.
            Activity::Transcribing => say.pick("Skald · Rister", "Skald · Rister"),
        }
    }

    /// Each microphone, ticked where it is in use and pinned where it is pinned, then the line that
    /// removes the pin, ticked while there is none.
    fn microphone_entries(&self) -> Vec<Entry> {
        let say = self.language;
        let mut entries: Vec<Entry> = self
            .microphones
            .iter()
            .map(|microphone| {
                Entry::Choice(Choice {
                    enabled: microphone.connected,
                    checked: self.in_use.as_ref() == Some(&microphone.id),
                    pinned: (self.pinned.as_ref() == Some(&microphone.id))
                        .then(|| say.pick("Festet", "Festa")),
                    ..Choice::new(
                        &microphone.name,
                        Action::PinMicrophone(microphone.id.clone()),
                    )
                })
            })
            .collect();
        if !entries.is_empty() {
            entries.push(Entry::Separator);
        }
        entries.push(Entry::Choice(Choice {
            checked: self.pinned.is_none(),
            ..Choice::new(
                say.pick(
                    "Bruk den første som er koblet til",
                    "Bruk den første som er kopla til",
                ),
                Action::UnpinMicrophone,
            )
        }));
        entries
    }

    /// «Kopier siste tekst»: the newest of «Siste tekster» in one click from the top of the menu, shown whole as
    /// its tooltip, and greyed while there is none.
    fn newest_text_choice(&self) -> Choice {
        let newest = self.latest_texts.first();
        Choice {
            enabled: newest.is_some(),
            tooltip: newest.cloned(),
            shortcut: Some('c'),
            ..Choice::new(
                self.language
                    .pick("Kopier siste tekst", "Kopier siste tekst"),
                Action::CopyText(newest.cloned().unwrap_or_default()),
            )
        }
    }

    fn text_entries(&self) -> Vec<Entry> {
        self.latest_texts
            .iter()
            .map(|text| {
                let title = text_title(text);
                Entry::Choice(Choice {
                    tooltip: (title != *text).then(|| text.clone()),
                    ..Choice::new(title, Action::CopyText(text.clone()))
                })
            })
            .collect()
    }

    fn language_entries(&self) -> Vec<Entry> {
        [(Language::Bokmal, "Bokmål"), (Language::Nynorsk, "Nynorsk")]
            .into_iter()
            .map(|(language, title)| {
                Entry::Choice(Choice {
                    checked: self.language == language,
                    ..Choice::new(title, Action::SetLanguage(language))
                })
            })
            .collect()
    }
}

/// The written standard as it reads inside a line of text.
fn language_in_text(language: Language) -> &'static str {
    match language {
        Language::Bokmal => "bokmål",
        Language::Nynorsk => "nynorsk",
    }
}

/// The greyed line under the heading, naming the key held as this system's keyboard labels it; none for
/// a key this version cannot name.
fn hint(key: &HoldKey, say: Language) -> Option<String> {
    let key = key.is_known().then(|| key.name_in(say))?;
    Some(say.pick(
        format!("Hold {key} for å snakke"),
        format!("Hald {key} for å snakke"),
    ))
}

/// The entry that opens Om while a newer release is known, above «Innstillinger …» (D-98).
fn new_version(version: &str, say: Language) -> String {
    say.pick(
        format!("Versjon {version} er ute …"),
        format!("Versjon {version} er ute …"),
    )
}

/// The entry that restarts Skald into a release it has downloaded, in the new release's entry's place (D-99).
fn restart_version(version: &str, say: Language) -> String {
    say.pick(
        format!("Start på nytt med versjon {version}"),
        format!("Start på nytt med versjon {version}"),
    )
}

/// A latest text on one line, cut at [`TEXT_TITLE_CHARS`] with «…».
fn text_title(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= TEXT_TITLE_CHARS {
        return line;
    }
    let mut cut: String = line.chars().take(TEXT_TITLE_CHARS - 1).collect();
    cut.truncate(cut.trim_end().len());
    cut.push('…');
    cut
}

#[cfg(test)]
mod tests {
    use skald_core::memory::{Memory, Place};

    use super::*;
    use crate::model::{Activity, Microphone};

    fn label(title: &str, greyed: bool) -> Entry {
        Entry::Label {
            title: title.to_owned(),
            greyed,
        }
    }

    fn choice(title: &str, action: Action) -> Choice {
        Choice::new(title, action)
    }

    fn submenu<'a>(menu: &'a [Entry], title: &str) -> &'a [Entry] {
        menu.iter()
            .find_map(|entry| match entry {
                Entry::Submenu { title: t, entries } if t == title => Some(entries.as_slice()),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no submenu {title:?}"))
    }

    fn choices(entries: &[Entry]) -> Vec<&Choice> {
        entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Choice(choice) => Some(choice),
                _ => None,
            })
            .collect()
    }

    fn microphone(id: &str, name: &str, connected: bool) -> Microphone {
        Microphone {
            id: id.to_owned(),
            name: name.to_owned(),
            connected,
        }
    }

    fn mac_model() -> TrayModel {
        TrayModel {
            hold_key: HoldKey::RightCommand,
            ..TrayModel::default()
        }
    }

    #[test]
    fn a_fresh_model_holds_the_menu_design_md_lists() {
        let menu = mac_model().menu();
        let hint = format!("Hold {} for å snakke", HoldKey::RightCommand.name());
        let expected = vec![
            label("Skald · bokmål", false),
            label(&hint, true),
            label("Laster inn talemodellen …", true),
            Entry::Separator,
            Entry::Choice(Choice {
                enabled: false,
                ..choice("Frigjør minnet", Action::FreeMemory)
            }),
            Entry::Separator,
            Entry::Choice(Choice {
                enabled: false,
                shortcut: Some('c'),
                ..choice("Kopier siste tekst", Action::CopyText(String::new()))
            }),
            Entry::Submenu {
                title: "Mikrofon".to_owned(),
                entries: vec![Entry::Choice(Choice {
                    checked: true,
                    ..choice("Bruk den første som er koblet til", Action::UnpinMicrophone)
                })],
            },
            Entry::Submenu {
                title: "Siste tekster".to_owned(),
                entries: vec![],
            },
            Entry::Submenu {
                title: "Skriftspråk".to_owned(),
                entries: vec![
                    Entry::Choice(Choice {
                        checked: true,
                        ..choice("Bokmål", Action::SetLanguage(Language::Bokmal))
                    }),
                    Entry::Choice(choice("Nynorsk", Action::SetLanguage(Language::Nynorsk))),
                ],
            },
            Entry::Separator,
            Entry::Choice(Choice {
                shortcut: Some(','),
                ..choice("Innstillinger …", Action::OpenSettings)
            }),
            Entry::Separator,
            Entry::Choice(Choice {
                shortcut: Some('q'),
                ..choice("Avslutt Skald", Action::Quit)
            }),
        ];
        assert_eq!(menu, expected);
    }

    #[test]
    fn in_nynorsk_the_whole_menu_is_nynorsk() {
        let model = TrayModel {
            language: Language::Nynorsk,
            microphones: vec![microphone("usb", "Shure MV7", true)],
            in_use: Some("usb".to_owned()),
            pinned: Some("usb".to_owned()),
            ..mac_model()
        };
        let hint = format!(
            "Hald {} for å snakke",
            HoldKey::RightCommand.name_in(Language::Nynorsk)
        );
        let expected = vec![
            label("Skald · nynorsk", false),
            label(&hint, true),
            label("Lastar inn talemodellen …", true),
            Entry::Separator,
            Entry::Choice(Choice {
                enabled: false,
                ..choice("Frigjer minnet", Action::FreeMemory)
            }),
            Entry::Separator,
            Entry::Choice(Choice {
                enabled: false,
                shortcut: Some('c'),
                ..choice("Kopier siste tekst", Action::CopyText(String::new()))
            }),
            Entry::Submenu {
                title: "Mikrofon".to_owned(),
                entries: vec![
                    Entry::Choice(Choice {
                        checked: true,
                        pinned: Some("Festa"),
                        ..choice("Shure MV7", Action::PinMicrophone("usb".to_owned()))
                    }),
                    Entry::Separator,
                    Entry::Choice(choice(
                        "Bruk den første som er kopla til",
                        Action::UnpinMicrophone,
                    )),
                ],
            },
            Entry::Submenu {
                title: "Siste tekstar".to_owned(),
                entries: vec![],
            },
            Entry::Submenu {
                title: "Skriftspråk".to_owned(),
                entries: vec![
                    Entry::Choice(choice("Bokmål", Action::SetLanguage(Language::Bokmal))),
                    Entry::Choice(Choice {
                        checked: true,
                        ..choice("Nynorsk", Action::SetLanguage(Language::Nynorsk))
                    }),
                ],
            },
            Entry::Separator,
            Entry::Choice(Choice {
                shortcut: Some(','),
                ..choice("Innstillingar …", Action::OpenSettings)
            }),
            Entry::Separator,
            Entry::Choice(Choice {
                shortcut: Some('q'),
                ..choice("Avslutt Skald", Action::Quit)
            }),
        ];
        assert_eq!(model.menu(), expected);
    }

    #[test]
    fn choosing_the_other_language_changes_every_text_but_nothing_else() {
        let bokmal = mac_model();
        let nynorsk = TrayModel {
            language: Language::Nynorsk,
            ..mac_model()
        };
        let (before, after) = (bokmal.menu(), nynorsk.menu());
        assert_eq!(before.len(), after.len());
        let changed: Vec<(String, String)> = before
            .iter()
            .zip(&after)
            .filter_map(|(b, n)| {
                let title = |entry: &Entry| match entry {
                    Entry::Label { title, .. } | Entry::Submenu { title, .. } => {
                        Some(title.clone())
                    }
                    Entry::Choice(choice) => Some(choice.title.clone()),
                    Entry::Separator => None,
                };
                Some((title(b)?, title(n)?)).filter(|(b, n)| b != n)
            })
            .collect();
        assert_eq!(
            changed,
            [
                ("Skald · bokmål".to_owned(), "Skald · nynorsk".to_owned()),
                (
                    format!("Hold {} for å snakke", HoldKey::RightCommand.name()),
                    format!(
                        "Hald {} for å snakke",
                        HoldKey::RightCommand.name_in(Language::Nynorsk)
                    )
                ),
                (
                    "Laster inn talemodellen …".to_owned(),
                    "Lastar inn talemodellen …".to_owned()
                ),
                ("Frigjør minnet".to_owned(), "Frigjer minnet".to_owned()),
                ("Siste tekster".to_owned(), "Siste tekstar".to_owned()),
                ("Innstillinger …".to_owned(), "Innstillingar …".to_owned()),
            ]
        );
    }

    #[test]
    fn the_hint_in_nynorsk_names_the_key_in_nynorsk() {
        let control = TrayModel {
            language: Language::Nynorsk,
            hold_key: HoldKey::RightControl,
            ..TrayModel::default()
        };
        let control_hint = if cfg!(target_os = "macos") {
            "Hald høgre Control for å snakke"
        } else {
            "Hald høgre Ctrl for å snakke"
        };
        assert_eq!(control.menu()[1], label(control_hint, true));
        let f13 = TrayModel {
            hold_key: HoldKey::Function(13),
            ..control
        };
        assert_eq!(f13.menu()[1], label("Hald F13 for å snakke", true));
    }

    #[test]
    fn the_spoken_name_tells_the_take() {
        let mut model = mac_model();
        assert_eq!(model.spoken_name(), "Skald");
        model.activity = Activity::Recording;
        assert_eq!(model.spoken_name(), "Skald · Opptak");
        model.activity = Activity::Transcribing;
        model.language = Language::Nynorsk;
        assert_eq!(model.spoken_name(), "Skald · Rister");
    }

    #[test]
    fn nynorsk_shows_in_the_heading_and_is_ticked() {
        let model = TrayModel {
            language: Language::Nynorsk,
            ..mac_model()
        };
        let menu = model.menu();
        assert_eq!(menu[0], label("Skald · nynorsk", false));
        let ticked: Vec<&str> = choices(submenu(&menu, "Skriftspråk"))
            .into_iter()
            .filter(|c| c.checked)
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(ticked, ["Nynorsk"]);
    }

    #[test]
    fn the_hint_names_the_key_held() {
        let control = TrayModel {
            hold_key: HoldKey::RightControl,
            ..TrayModel::default()
        };
        let control_hint = if cfg!(target_os = "macos") {
            "Hold høyre Control for å snakke"
        } else {
            "Hold høyre Ctrl for å snakke"
        };
        assert_eq!(control.menu()[1], label(control_hint, true));

        let f13 = TrayModel {
            hold_key: HoldKey::Function(13),
            ..TrayModel::default()
        };
        assert_eq!(f13.menu()[1], label("Hold F13 for å snakke", true));

        let unknown = TrayModel {
            hold_key: HoldKey::Unknown("f20".to_owned()),
            ..TrayModel::default()
        };
        let menu = unknown.menu();
        assert_eq!(menu[0], label("Skald · bokmål", false));
        assert_eq!(
            menu[1],
            label("Laster inn talemodellen …", true),
            "no hint for a key this version cannot name"
        );
    }

    #[test]
    fn the_microphone_in_use_is_ticked_and_the_pinned_one_marked() {
        let model = TrayModel {
            microphones: vec![
                microphone("usb", "Shure MV7", true),
                microphone("built-in", "MacBook Pro-mikrofon", true),
            ],
            in_use: Some("usb".to_owned()),
            pinned: Some("usb".to_owned()),
            ..mac_model()
        };
        let menu = model.menu();
        let entries = submenu(&menu, "Mikrofon");
        assert_eq!(
            entries,
            [
                Entry::Choice(Choice {
                    checked: true,
                    pinned: Some("Festet"),
                    ..choice("Shure MV7", Action::PinMicrophone("usb".to_owned()))
                }),
                Entry::Choice(choice(
                    "MacBook Pro-mikrofon",
                    Action::PinMicrophone("built-in".to_owned()),
                )),
                Entry::Separator,
                Entry::Choice(choice(
                    "Bruk den første som er koblet til",
                    Action::UnpinMicrophone,
                )),
            ]
        );
    }

    #[test]
    fn a_pinned_microphone_that_is_unplugged_stays_listed_greyed_with_its_pin() {
        let model = TrayModel {
            microphones: vec![
                microphone("usb", "Shure MV7", false),
                microphone("built-in", "MacBook Pro-mikrofon", true),
            ],
            in_use: Some("built-in".to_owned()),
            pinned: Some("usb".to_owned()),
            ..mac_model()
        };
        let menu = model.menu();
        let listed = choices(submenu(&menu, "Mikrofon"));
        let shure = listed[0];
        assert!(!shure.enabled && shure.pinned.is_some() && !shure.checked);
        let built_in = listed[1];
        assert!(built_in.enabled && built_in.pinned.is_none() && built_in.checked);
        let first_connected = listed[2];
        assert_eq!(first_connected.action, Action::UnpinMicrophone);
        assert!(!first_connected.checked);
    }

    #[test]
    fn without_a_pin_the_order_applies_and_says_so() {
        let model = TrayModel {
            microphones: vec![microphone("built-in", "MacBook Pro-mikrofon", true)],
            in_use: Some("built-in".to_owned()),
            ..mac_model()
        };
        let menu = model.menu();
        let listed = choices(submenu(&menu, "Mikrofon"));
        assert!(listed[0].checked && listed[0].pinned.is_none());
        assert!(listed[1].checked);
    }

    #[test]
    fn latest_texts_keep_their_order_and_copy_the_whole_text() {
        let long = "Dette er en lang tekst som går langt forbi det menyen viser på én linje, \
                    og resten står i verktøytipset.";
        let model = TrayModel {
            latest_texts: vec![
                "Nyeste tekst.".to_owned(),
                "To linjer\nblir én.".to_owned(),
                long.to_owned(),
            ],
            ..mac_model()
        };
        let menu = model.menu();
        let texts = choices(submenu(&menu, "Siste tekster"));
        assert_eq!(texts.len(), 3);

        assert_eq!(texts[0].title, "Nyeste tekst.");
        assert_eq!(texts[0].tooltip, None);
        assert_eq!(
            texts[0].action,
            Action::CopyText("Nyeste tekst.".to_owned())
        );

        assert_eq!(texts[1].title, "To linjer blir én.");
        assert_eq!(texts[1].tooltip.as_deref(), Some("To linjer\nblir én."));
        assert_eq!(
            texts[1].action,
            Action::CopyText("To linjer\nblir én.".to_owned())
        );

        assert_eq!(texts[2].title.chars().count(), TEXT_TITLE_CHARS);
        assert!(texts[2].title.starts_with("Dette er en lang tekst"));
        assert!(texts[2].title.ends_with('…'));
        assert_eq!(texts[2].tooltip.as_deref(), Some(long));
        assert_eq!(texts[2].action, Action::CopyText(long.to_owned()));
    }

    #[test]
    fn the_newest_text_is_copied_whole_from_the_top_of_the_menu() {
        let long = "Dette er en lang tekst som går langt forbi det menyen viser på én linje, \
                    og resten står i verktøytipset.";
        for language in [Language::Bokmal, Language::Nynorsk] {
            let model = TrayModel {
                language,
                latest_texts: vec![long.to_owned(), "Eldre tekst.".to_owned()],
                ..mac_model()
            };
            let menu = model.menu();
            let microphones = menu
                .iter()
                .position(
                    |entry| matches!(entry, Entry::Submenu { title, .. } if title == "Mikrofon"),
                )
                .unwrap();
            assert_eq!(menu[microphones - 2], Entry::Separator);
            assert_eq!(
                menu[microphones - 1],
                Entry::Choice(Choice {
                    tooltip: Some(long.to_owned()),
                    shortcut: Some('c'),
                    ..choice("Kopier siste tekst", Action::CopyText(long.to_owned()))
                })
            );
        }
    }

    #[test]
    fn a_text_is_cut_without_a_space_before_the_ellipsis() {
        let text = format!("{} {}", "a".repeat(TEXT_TITLE_CHARS - 2), "bcdef");
        let title = text_title(&text);
        assert_eq!(title, format!("{}…", "a".repeat(TEXT_TITLE_CHARS - 2)));
    }

    #[test]
    fn a_text_of_exactly_the_width_is_not_cut() {
        let text = "æ".repeat(TEXT_TITLE_CHARS);
        assert_eq!(text_title(&text), text);
    }

    /// The memory line and the entry under it.
    fn on_memory(model: &TrayModel) -> (Entry, Choice) {
        let menu = model.menu();
        let Entry::Choice(choice) = menu[4].clone() else {
            panic!("the entry on memory: {menu:?}");
        };
        (menu[2].clone(), choice)
    }

    #[test]
    fn the_menu_says_how_much_memory_skald_takes_and_frees_it() {
        const MB: u64 = 1 << 20;
        let loaded = TrayModel {
            model: ModelInMemory::Loaded,
            memory: Memory::new(Place::Card, 16_303 * MB, 3_271 * MB, 1_494 * MB),
            ..mac_model()
        };
        assert_eq!(
            on_memory(&loaded),
            (
                label("Skald bruker 3,2 av 16 GB minne (20 %)", true),
                choice("Frigjør minnet", Action::FreeMemory)
            )
        );
        let unknown = TrayModel {
            memory: None,
            ..loaded.clone()
        };
        assert_eq!(
            on_memory(&unknown).0,
            label("Talemodellen ligger i minnet", true)
        );
        let freed = TrayModel {
            model: ModelInMemory::Freed,
            ..loaded.clone()
        };
        assert_eq!(
            on_memory(&freed),
            (
                label("Talemodellen er ikke i minnet", true),
                choice("Last inn talemodellen nå", Action::LoadModel)
            )
        );
        let loading = on_memory(&TrayModel {
            model: ModelInMemory::Loading,
            ..loaded.clone()
        });
        assert_eq!(loading.0, label("Laster inn talemodellen …", true));
        assert!(!loading.1.enabled, "nothing to free yet");

        let nynorsk = |model| {
            let (line, choice) = on_memory(&TrayModel {
                model,
                language: Language::Nynorsk,
                ..loaded.clone()
            });
            (line, choice.title)
        };
        assert_eq!(
            nynorsk(ModelInMemory::Loaded),
            (
                label("Skald brukar 3,2 av 16 GB minne (20 %)", true),
                "Frigjer minnet".to_owned()
            )
        );
        assert_eq!(
            nynorsk(ModelInMemory::Freed),
            (
                label("Talemodellen er ikkje i minnet", true),
                "Last inn talemodellen no".to_owned()
            )
        );
    }

    #[test]
    fn the_rune_rests_only_while_the_model_is_out_of_memory_and_no_take_runs() {
        let mut model = TrayModel {
            model: ModelInMemory::Freed,
            ..mac_model()
        };
        assert!(model.is_resting());
        assert_eq!(model.spoken_name(), "Skald · Minnet er frigjort");
        model.activity = Activity::Recording;
        assert!(!model.is_resting());
        assert_eq!(model.spoken_name(), "Skald · Opptak");
        model.activity = Activity::Idle;
        model.model = ModelInMemory::Loading;
        assert!(!model.is_resting(), "on its way in");
        assert_eq!(model.spoken_name(), "Skald");
    }

    #[test]
    fn what_a_take_is_doing_does_not_change_the_menu() {
        let idle = mac_model().menu();
        for activity in [Activity::Recording, Activity::Transcribing] {
            let model = TrayModel {
                activity,
                ..mac_model()
            };
            assert_eq!(model.menu(), idle);
        }
    }

    #[test]
    fn a_newer_release_adds_an_entry_that_opens_om_above_the_settings() {
        let without = mac_model().menu();
        assert!(
            choices(&without)
                .iter()
                .all(|choice| choice.action != Action::OpenAbout)
        );
        for (language, title) in [
            (Language::Bokmal, "Versjon 0.1.1 er ute …"),
            (Language::Nynorsk, "Versjon 0.1.1 er ute …"),
        ] {
            let model = TrayModel {
                language,
                new_version: Some("0.1.1".to_owned()),
                ..mac_model()
            };
            let menu = model.menu();
            assert_eq!(menu.len(), without.len() + 1);
            let settings = menu
                .iter()
                .position(
                    |entry| matches!(entry, Entry::Choice(c) if c.action == Action::OpenSettings),
                )
                .unwrap();
            assert_eq!(
                menu[settings - 1],
                Entry::Choice(choice(title, Action::OpenAbout))
            );
            assert_eq!(menu[settings - 2], Entry::Separator);
        }
    }

    #[test]
    fn a_downloaded_release_puts_the_restart_in_the_new_releases_place() {
        for language in [Language::Bokmal, Language::Nynorsk] {
            let model = TrayModel {
                language,
                new_version: Some("0.1.1".to_owned()),
                restart_version: Some("0.1.1".to_owned()),
                ..mac_model()
            };
            let menu = model.menu();
            assert_eq!(menu.len(), mac_model().menu().len() + 1);
            assert!(
                choices(&menu)
                    .iter()
                    .all(|choice| choice.action != Action::OpenAbout)
            );
            let settings = menu
                .iter()
                .position(
                    |entry| matches!(entry, Entry::Choice(c) if c.action == Action::OpenSettings),
                )
                .unwrap();
            assert_eq!(
                menu[settings - 1],
                Entry::Choice(choice(
                    "Start på nytt med versjon 0.1.1",
                    Action::RestartToUpdate
                ))
            );
        }
    }
}
