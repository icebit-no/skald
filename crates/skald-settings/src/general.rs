//! Generelt: the hold key, bokmål or nynorsk, the microphones in order with the pin, the sounds with their
//! set, «Overleggets utseende», copying to the clipboard and starting at login (docs/design.md, Settings,
//! Microphones and Sounds). The talemodell is chosen in its own tab ([`crate::speech_model`], D-91).

use std::borrow::Cow;

use skald_core::Config;
use skald_core::config::{HoldKey, Language, OverlayTheme, SoundSet};

use crate::action::{Action, Change};
use crate::model::{HyprlandConfig, SettingsModel};

#[derive(Debug, Clone, PartialEq)]
pub struct General {
    pub hold_key: HoldKeyField,
    pub language: Choices<Language>,
    /// The order first, then connected microphones that are not in it, then a pinned one that is neither.
    pub microphones: Vec<MicrophoneRow>,
    /// A microphone is pinned, so «Bruk den første som er koblet til» has something to undo.
    pub pinned: bool,
    /// «Spill av lyd når opptaket starter og slutter» (D-77).
    pub sounds: bool,
    /// The sets to play, shown while the sounds are on. Off is the switch, not a set.
    pub sound_set: Choices<SoundSet>,
    /// One tile per theme, with the pill drawn small (D-69).
    pub overlay_theme: Choices<OverlayTheme>,
    pub copy_to_clipboard: bool,
    pub start_at_login: bool,
}

/// «Tasten du holder inne for å snakke»: the key set, and how another is chosen (D-61).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoldKeyField {
    /// The key set as the field shows it: «Høyre ⌘», «F13».
    pub label: String,
    /// The same as a sentence names it: «høyre ⌘», «F13».
    pub name: String,
    /// What to know before holding the key set: one Norwegian text needs, one shortcuts use.
    pub warning: Option<String>,
    /// A key a newer Skald wrote, kept as written; Skald listens for the system's own meanwhile.
    pub unknown: Option<String>,
    pub choosing: Choosing,
}

/// How a hold key is chosen on this system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choosing {
    /// The user presses the key in the field; `waiting` while the field waits for it.
    Pressed { waiting: bool },
    /// The desktop's key binding holds the key, as on Linux: the lines that bind the key set in the
    /// language the desktop's configuration is written in, or none for a key the desktop cannot bind that
    /// way.
    Bound {
        config: HyprlandConfig,
        lines: Option<Vec<String>>,
    },
}

/// What the field shows while it waits for the key.
pub fn press_a_key(say: Language) -> &'static str {
    say.pick(
        "Trykk tasten du vil holde inne …",
        "Trykk tasten du vil halde inne …",
    )
}

/// The keys the field takes, under it while it waits.
pub fn keys_taken(say: Language) -> &'static str {
    say.pick(
        "En modifikatortast alene, som høyre ⌘, ⇧, ⌥ eller fn, eller en funksjonstast fra F1 til F19. \
         Esc avbryter.",
        "Ein modifikatortast åleine, som høgre ⌘, ⇧, ⌥ eller fn, eller ein funksjonstast frå F1 til F19. \
         Esc avbryt.",
    )
}

impl HoldKeyField {
    fn of(key: &HoldKey, model: &SettingsModel, say: Language) -> Self {
        let hyprland = model.hyprland;
        Self {
            label: key.label_in(say),
            name: key.name_in(say),
            warning: key.warning_in(say),
            unknown: (!key.is_known()).then(|| String::from(key.clone())),
            choosing: if model.desktop_holds_key {
                Choosing::Bound {
                    config: hyprland,
                    lines: binding(key, hyprland),
                }
            } else {
                Choosing::Pressed {
                    waiting: model.capturing_hold_key,
                }
            },
        }
    }

    /// What the field's button asks: to wait for a key, or to stop waiting.
    pub fn button(&self) -> Option<Action> {
        match self.choosing {
            Choosing::Pressed { waiting } => Some(Action::CaptureHoldKey(!waiting)),
            Choosing::Bound { .. } => None,
        }
    }

    /// The lines that bind the key as «Kopier» puts them on the clipboard: one under the other, as they go
    /// into the configuration. `None` where the user presses the key, or the desktop cannot bind it.
    pub fn binding_text(&self) -> Option<String> {
        match &self.choosing {
            Choosing::Bound {
                lines: Some(lines), ..
            } => Some(lines.join("\n")),
            _ => None,
        }
    }
}

/// The button that unfolds the lines that bind the key under the field, and folds them again, so Generelt
/// fits the window with them folded (D-94).
pub fn show_lines(showing: bool, say: Language) -> &'static str {
    if showing {
        say.pick("Skjul linjene", "Gøym linjene")
    } else {
        say.pick("Vis linjene", "Vis linjene")
    }
}

/// The key as Hyprland names it, and the modifier it carries as it comes up. Alt Gr and fn are left out: a
/// Norwegian layout makes Alt Gr a level shift, and fn never reaches the desktop.
fn hyprland_key(key: &HoldKey) -> Option<(String, &'static str)> {
    Some(match key {
        HoldKey::RightControl => ("Control_R".to_owned(), "CTRL"),
        HoldKey::LeftControl => ("Control_L".to_owned(), "CTRL"),
        HoldKey::RightShift => ("Shift_R".to_owned(), "SHIFT"),
        HoldKey::LeftShift => ("Shift_L".to_owned(), "SHIFT"),
        HoldKey::LeftOption => ("Alt_L".to_owned(), "ALT"),
        HoldKey::RightCommand => ("Super_R".to_owned(), "SUPER"),
        HoldKey::LeftCommand => ("Super_L".to_owned(), "SUPER"),
        HoldKey::Function(number) => (format!("F{number}"), ""),
        HoldKey::RightOption | HoldKey::Fn | HoldKey::Unknown(_) => return None,
    })
}

/// The Hyprland lines that hold `key` for Skald: `skald start` as it goes down, `skald stop` as it comes up.
/// A modifier coming up still carries its own kind, so the release line names it.
pub fn hyprland_binding(key: &HoldKey) -> Option<[String; 2]> {
    let (name, kind) = hyprland_key(key)?;
    Some([
        format!("bindn = , {name}, exec, skald start"),
        format!("bindrn = {kind}, {name}, exec, skald stop"),
    ])
}

/// The same in Omarchy's Lua configuration (D-84): one call of Omarchy's `o.bind_hold`, which runs
/// `skald start` as the key goes down and `skald stop` as it comes up, broken after the key and after each
/// half so it reads in the field. The helper's release half ignores the modifiers, so it names no kind, and
/// `non_consuming` lets the key through to the app in front, as the n in `bindn` does. Trimmed and joined
/// with spaces, the lines are the one line packaging/linux gives.
pub fn omarchy_binding(key: &HoldKey) -> Option<[String; 4]> {
    let (name, _) = hyprland_key(key)?;
    Some([
        format!("o.bind_hold(\"{name}\","),
        "  \"Start Skald (push-to-talk)\", \"skald start\",".to_owned(),
        "  \"Stop Skald (push-to-talk)\", \"skald stop\",".to_owned(),
        "  { non_consuming = true })".to_owned(),
    ])
}

/// The lines that hold `key` in the language the desktop's Hyprland configuration is written in.
pub fn binding(key: &HoldKey, config: HyprlandConfig) -> Option<Vec<String>> {
    match config {
        HyprlandConfig::Hyprlang => hyprland_binding(key).map(Vec::from),
        HyprlandConfig::OmarchyLua => omarchy_binding(key).map(Vec::from),
    }
}

/// What the field says over the lines that bind the key: that the desktop holds it, where the lines go, and
/// the key they hold, «høyre Ctrl».
pub fn binding_intro(config: HyprlandConfig, name: &str, say: Language) -> String {
    match config {
        HyprlandConfig::Hyprlang => say.pick(
            format!(
                "Skrivebordet holder tasten. Med disse linjene i Hyprland-oppsettet holder du {name}:"
            ),
            format!(
                "Skrivebordet held tasten. Med desse linjene i Hyprland-oppsettet held du {name}:"
            ),
        ),
        HyprlandConfig::OmarchyLua => say.pick(
            format!("Skrivebordet holder tasten. Med dette i {OMARCHY_BINDINGS} holder du {name}:"),
            format!("Skrivebordet held tasten. Med dette i {OMARCHY_BINDINGS} held du {name}:"),
        ),
    }
}

/// What the field says in place of the lines for a key Hyprland cannot bind, as Alt Gr.
pub fn not_bindable(name: &str, say: Language) -> String {
    say.pick(
        format!("Hyprland kan ikke binde {name} slik. Velg en annen tast."),
        format!("Hyprland kan ikkje binde {name} slik. Vel ein annan tast."),
    )
}

/// Under the lines: the key Skald names is set apart from the desktop's binding.
pub fn binding_note(config: HyprlandConfig, say: Language) -> &'static str {
    match config {
        HyprlandConfig::Hyprlang => say.pick(
            "Tasten Skald viser, velger du med «skald config set hold_key», med samme tast som i \
             linjene.",
            "Tasten Skald viser, vel du med «skald config set hold_key», med same tast som i \
             linjene.",
        ),
        HyprlandConfig::OmarchyLua => say.pick(
            "Tasten Skald viser, velger du med «skald config set hold_key», med samme tast som i \
             bindings.lua.",
            "Tasten Skald viser, vel du med «skald config set hold_key», med same tast som i \
             bindings.lua.",
        ),
    }
}

/// The file Omarchy keeps the user's own key bindings in.
const OMARCHY_BINDINGS: &str = "~/.config/hypr/bindings.lua";

/// One setting's options, of which one is chosen.
#[derive(Debug, Clone, PartialEq)]
pub struct Choices<T> {
    pub options: Vec<Choice<T>>,
    /// A value set that none of the options is, as one a newer Skald wrote, kept as written. Where Skald
    /// acts on an option in its place, that option is selected.
    pub unknown: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Choice<T> {
    pub value: T,
    pub label: Cow<'static, str>,
    pub selected: bool,
}

impl<T: Clone> Choices<T> {
    /// The change choosing an option makes; `None` when it is the value already set.
    pub fn choose(&self, index: usize, change: impl Fn(T) -> Change) -> Option<Change> {
        let choice = self.options.get(index)?;
        if choice.selected && self.unknown.is_none() {
            return None;
        }
        Some(change(choice.value.clone()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MicrophoneRow {
    pub name: String,
    pub connected: bool,
    pub in_use: bool,
    pub pinned: bool,
    /// In the saved order; a connected microphone that is not joins it the first time the order is moved.
    pub in_order: bool,
    pub can_move_up: bool,
    pub can_move_down: bool,
    /// An unplugged microphone can be taken out of the order.
    pub can_remove: bool,
}

impl MicrophoneRow {
    /// What the row says after the name, as `skald mic list` says it, in `say`.
    pub fn details(&self, say: Language) -> String {
        let mut parts = vec![if self.connected {
            say.pick("koblet til", "kopla til")
        } else {
            say.pick("ikke koblet til", "ikkje kopla til")
        }];
        if self.in_use {
            parts.push(say.pick("brukes nå", "blir brukt no"));
        }
        if !self.in_order && self.connected {
            parts.push(say.pick("ikke i rekkefølgen", "ikkje i rekkjefølgja"));
        }
        parts.join(" · ")
    }
}

impl General {
    pub fn of(model: &SettingsModel) -> Self {
        let config = &model.config;
        let say = config.language;
        Self {
            hold_key: HoldKeyField::of(&config.hold_key, model, say),
            language: Choices {
                options: [(Language::Bokmal, "Bokmål"), (Language::Nynorsk, "Nynorsk")]
                    .into_iter()
                    .map(|(value, label)| Choice {
                        selected: value == config.language,
                        value,
                        label: label.into(),
                    })
                    .collect(),
                unknown: None,
            },
            microphones: microphones(model),
            pinned: config.pinned_microphone.is_some(),
            sounds: config.sounds_on(),
            sound_set: sound_sets(config, say),
            overlay_theme: overlay_themes(&config.overlay_theme, config.language),
            copy_to_clipboard: config.copy_to_clipboard,
            start_at_login: config.start_at_login,
        }
    }

    /// Choosing a sound set by its radio button, with the mouse or the keyboard: the change, and then the
    /// set's start and end played, so the user hears what was chosen (D-69). The set already chosen changes
    /// and plays nothing.
    pub fn choose_sound_set(&self, index: usize) -> Vec<Action> {
        let Some(choice) = self.sound_set.options.get(index) else {
            return Vec::new();
        };
        match self.sound_set.choose(index, Change::SoundSet) {
            Some(change) => vec![
                Action::Change(change),
                Action::PlaySounds(choice.value.clone()),
            ],
            None => Vec::new(),
        }
    }

    /// Turning the sounds off or on, as `skald config set sound_set` does: off writes `off`; on brings back
    /// the set chosen before they were turned off and plays it, as choosing it would (D-77). Off plays
    /// nothing, which stops the end of a set chosen a moment before.
    pub fn toggle_sounds(&self, config: &Config) -> Vec<Action> {
        let set = if self.sounds {
            SoundSet::Off
        } else {
            config.sound_set_to_bring_back()
        };
        let mut turned = config.clone();
        turned.set_sound_set(set.clone());
        vec![
            Action::Change(Change::SoundSet(set)),
            Action::PlaySounds(turned.played_sound_set()),
        ]
    }

    /// Moves the microphone one place up or down. A connected microphone that was not in the order joins
    /// it where it stands in the list.
    pub fn move_microphone(&self, index: usize, up: bool) -> Option<Change> {
        let row = self.microphones.get(index)?;
        if !(if up {
            row.can_move_up
        } else {
            row.can_move_down
        }) {
            return None;
        }
        let mut order: Vec<&str> = self
            .microphones
            .iter()
            .filter(|row| row.in_order || row.connected)
            .map(|row| row.name.as_str())
            .collect();
        let at = order.iter().position(|name| *name == row.name)?;
        let to = if up { at.checked_sub(1)? } else { at + 1 };
        if to >= order.len() {
            return None;
        }
        order.swap(at, to);
        Some(Change::MicrophoneOrder(
            order.into_iter().map(str::to_owned).collect(),
        ))
    }

    pub fn remove_microphone(&self, index: usize) -> Option<Change> {
        let row = self.microphones.get(index)?;
        if !row.can_remove {
            return None;
        }
        Some(Change::MicrophoneOrder(
            self.microphones
                .iter()
                .filter(|other| other.in_order && other.name != row.name)
                .map(|other| other.name.clone())
                .collect(),
        ))
    }

    /// «Bruk denne»: puts the microphone ahead of the order, as choosing it in the menu does.
    pub fn pin_microphone(&self, index: usize) -> Option<Change> {
        let row = self.microphones.get(index)?;
        (!row.pinned).then(|| Change::PinMicrophone(Some(row.name.clone())))
    }

    /// «Bruk den første som er koblet til».
    pub fn unpin_microphone(&self) -> Option<Change> {
        self.pinned.then_some(Change::PinMicrophone(None))
    }
}

/// The themes by their names in the interface's language (D-66), the default marked as such.
fn overlay_themes(current: &OverlayTheme, language: Language) -> Choices<OverlayTheme> {
    // A theme from a newer Skald is drawn as the default, so the default shows as chosen.
    let drawn = match current {
        OverlayTheme::Unknown(_) => &OverlayTheme::Runepinne,
        known => known,
    };
    Choices {
        // Usynlig first, as nothing drawn at all; then the default and the rest (D-69), Rund before
        // System, the look it was (D-87).
        options: [
            OverlayTheme::Usynlig,
            OverlayTheme::Runepinne,
            OverlayTheme::SmiddJern,
            OverlayTheme::Rund,
            OverlayTheme::System,
        ]
        .into_iter()
        .map(|value| Choice {
            selected: &value == drawn,
            label: match value {
                OverlayTheme::Runepinne => {
                    format!("{} (standard)", value.label_in(language)).into()
                }
                _ => value.label_in(language).into(),
            },
            value,
        })
        .collect(),
        unknown: match current {
            OverlayTheme::Unknown(name) => Some(name.clone()),
            _ => None,
        },
    }
}

/// The sets the sounds can play. While they are off, the set turning them on brings back shows as chosen.
fn sound_sets(config: &Config, say: Language) -> Choices<SoundSet> {
    let set = config.sound_set_to_bring_back();
    // A set from a newer Skald plays as the system's, so that one shows as chosen.
    let shown = match &set {
        SoundSet::Unknown(_) => SoundSet::System,
        known => known.clone(),
    };
    Choices {
        options: SoundSet::ALL
            .into_iter()
            .filter(|value| *value != SoundSet::Off)
            .map(|value| Choice {
                selected: value == shown,
                label: match value {
                    SoundSet::System => say.pick("Systemets (standard)", "Frå systemet (standard)"),
                    SoundSet::Runepinne => say.pick("Runepinne", "Runepinne"),
                    SoundSet::SmiddJern => say.pick("Smidd jern", "Smidd jern"),
                    SoundSet::Tromme => say.pick("Tromme", "Tromme"),
                    SoundSet::Off | SoundSet::Unknown(_) => {
                        unreachable!("the sets this version knows, off left out")
                    }
                }
                .into(),
                value,
            })
            .collect(),
        unknown: match set {
            SoundSet::Unknown(name) => Some(name),
            _ => None,
        },
    }
}

fn microphones(model: &SettingsModel) -> Vec<MicrophoneRow> {
    let config = &model.config;
    let connected = &model.microphones.connected;
    let pinned = config.pinned_microphone.as_deref();
    let mut names: Vec<(&str, bool)> = Vec::new();
    for name in &config.microphones {
        if names.iter().all(|(known, _)| known != name) {
            names.push((name, true));
        }
    }
    for name in connected {
        if names.iter().all(|(known, _)| known != name) {
            names.push((name, false));
        }
    }
    if let Some(name) = pinned
        && names.iter().all(|(known, _)| *known != name)
    {
        names.push((name, false));
    }

    let movable: Vec<usize> = names
        .iter()
        .enumerate()
        .filter(|(_, (name, in_order))| *in_order || connected.iter().any(|c| c == name))
        .map(|(index, _)| index)
        .collect();
    names
        .iter()
        .enumerate()
        .map(|(index, (name, in_order))| {
            let is_connected = connected.iter().any(|c| c == name);
            let place = movable.iter().position(|&m| m == index);
            MicrophoneRow {
                name: (*name).to_owned(),
                connected: is_connected,
                in_use: model.microphones.in_use.as_deref() == Some(*name),
                pinned: pinned == Some(*name),
                in_order: *in_order,
                can_move_up: place.is_some_and(|place| place > 0),
                can_move_down: place.is_some_and(|place| place + 1 < movable.len()),
                can_remove: *in_order && !is_connected,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use skald_core::Config;

    use super::*;
    use crate::model::Microphones;

    fn model(edit: impl FnOnce(&mut Config)) -> SettingsModel {
        let mut config = Config::default();
        edit(&mut config);
        SettingsModel {
            config,
            ..SettingsModel::default()
        }
    }

    fn with_microphones(order: &[&str], connected: &[&str], pinned: Option<&str>) -> SettingsModel {
        let mut settings = model(|config| {
            config.microphones = order.iter().map(|name| name.to_string()).collect();
            config.pinned_microphone = pinned.map(str::to_owned);
        });
        SettingsModel {
            config: std::mem::take(&mut settings.config),
            microphones: Microphones {
                connected: connected.iter().map(|name| name.to_string()).collect(),
                in_use: connected.first().map(|name| name.to_string()),
            },
            ..SettingsModel::default()
        }
    }

    #[test]
    fn shows_the_settings_as_they_are() {
        let general = General::of(&model(|config| {
            config.language = Language::Nynorsk;
            config.copy_to_clipboard = true;
            config.set_sound_set(SoundSet::Off);
            config.overlay_theme = OverlayTheme::System;
        }));
        let selected: Vec<&str> = general
            .language
            .options
            .iter()
            .filter(|choice| choice.selected)
            .map(|choice| choice.label.as_ref())
            .collect();
        assert_eq!(selected, ["Nynorsk"]);
        assert!(general.copy_to_clipboard);
        assert!(!general.start_at_login);
        assert!(!general.sounds);
        assert!(
            general.sound_set.options[0].selected,
            "Frå systemet comes back when the sounds are turned on"
        );
        let themes: Vec<(&str, bool)> = general
            .overlay_theme
            .options
            .iter()
            .map(|choice| (choice.label.as_ref(), choice.selected))
            .collect();
        assert_eq!(
            themes,
            [
                ("Usynleg", false),
                ("Runepinne (standard)", false),
                ("Smidd jern", false),
                ("Rund", false),
                ("System", true),
            ],
            "Usynlig first, then the default (D-69), named in nynorsk as the text is (D-66)"
        );
    }

    #[test]
    fn the_themes_are_named_in_the_interfaces_language() {
        let general = General::of(&model(|config| config.language = Language::Nynorsk));
        let names: Vec<&str> = general
            .overlay_theme
            .options
            .iter()
            .map(|choice| choice.label.as_ref())
            .collect();
        assert_eq!(
            names,
            [
                "Usynleg",
                "Runepinne (standard)",
                "Smidd jern",
                "Rund",
                "System"
            ],
            "D-66"
        );
    }

    #[test]
    fn choosing_the_value_already_set_changes_nothing() {
        let general = General::of(&model(|_| {}));
        assert_eq!(general.language.choose(0, Change::Language), None);
        assert_eq!(
            general.language.choose(1, Change::Language),
            Some(Change::Language(Language::Nynorsk))
        );
        assert_eq!(
            general.overlay_theme.choose(1, Change::OverlayTheme),
            None,
            "Runepinne is the default"
        );
        assert_eq!(
            general.overlay_theme.choose(2, Change::OverlayTheme),
            Some(Change::OverlayTheme(OverlayTheme::SmiddJern))
        );
        assert_eq!(
            general.overlay_theme.choose(0, Change::OverlayTheme),
            Some(Change::OverlayTheme(OverlayTheme::Usynlig))
        );
    }

    #[test]
    fn a_theme_from_a_newer_skald_shows_the_default_and_can_be_chosen_away() {
        let general = General::of(&model(|config| {
            config.overlay_theme = OverlayTheme::Unknown("nordlys".into());
        }));
        assert_eq!(general.overlay_theme.unknown.as_deref(), Some("nordlys"));
        assert!(general.overlay_theme.options[1].selected, "Runepinne");
        assert_eq!(
            general.overlay_theme.choose(1, Change::OverlayTheme),
            Some(Change::OverlayTheme(OverlayTheme::Runepinne)),
            "choosing the default writes it in place of the unknown theme"
        );
    }

    #[test]
    fn the_sound_sets_are_listed_and_choosing_one_plays_it() {
        let general = General::of(&model(|_| {}));
        assert!(general.sounds);
        let sets: Vec<(&str, bool)> = general
            .sound_set
            .options
            .iter()
            .map(|choice| (choice.label.as_ref(), choice.selected))
            .collect();
        assert_eq!(
            sets,
            [
                ("Systemets (standard)", true),
                ("Runepinne", false),
                ("Smidd jern", false),
                ("Tromme", false)
            ],
            "off is the switch, not a set (D-77)"
        );
        assert_eq!(
            general.choose_sound_set(3),
            [
                Action::Change(Change::SoundSet(SoundSet::Tromme)),
                Action::PlaySounds(SoundSet::Tromme)
            ]
        );
        assert_eq!(
            general.choose_sound_set(0),
            [],
            "the set already chosen neither changes nor plays"
        );
        assert_eq!(general.choose_sound_set(4), [], "no such set");
    }

    #[test]
    fn turning_the_sounds_off_and_on_brings_back_the_set_chosen_last() {
        let mut settings = model(|config| config.set_sound_set(SoundSet::Tromme));
        let general = General::of(&settings);
        assert_eq!(
            general.toggle_sounds(&settings.config),
            [
                Action::Change(Change::SoundSet(SoundSet::Off)),
                Action::PlaySounds(SoundSet::Off)
            ],
            "off plays nothing, and so stops a set chosen a moment before"
        );
        for action in general.toggle_sounds(&settings.config) {
            if let Action::Change(change) = action {
                change.apply(&mut settings.config);
            }
        }
        let off = General::of(&settings);
        assert!(!off.sounds);
        assert!(off.sound_set.options[3].selected, "Tromme, hidden");
        assert_eq!(
            off.toggle_sounds(&settings.config),
            [
                Action::Change(Change::SoundSet(SoundSet::Tromme)),
                Action::PlaySounds(SoundSet::Tromme)
            ],
            "on again plays the set it brings back"
        );

        let never_chosen = model(|config| config.set_sound_set(SoundSet::Off));
        let general = General::of(&never_chosen);
        assert!(!general.sounds);
        assert_eq!(
            general.toggle_sounds(&never_chosen.config),
            [
                Action::Change(Change::SoundSet(SoundSet::System)),
                Action::PlaySounds(SoundSet::System)
            ]
        );
    }

    #[test]
    fn a_sound_set_from_a_newer_skald_shows_what_plays_and_can_be_chosen_away() {
        let general = General::of(&model(|config| {
            config.set_sound_set(SoundSet::Unknown("bukkehorn".into()));
        }));
        assert_eq!(general.sound_set.unknown.as_deref(), Some("bukkehorn"));
        assert!(general.sounds);
        assert!(
            general.sound_set.options[0].selected,
            "it plays as Systemets"
        );
        assert_eq!(
            general.choose_sound_set(0),
            [
                Action::Change(Change::SoundSet(SoundSet::System)),
                Action::PlaySounds(SoundSet::System)
            ],
            "choosing what plays writes it in place of the unknown set"
        );
    }

    #[test]
    fn lur_from_before_d69_shows_systemets_and_says_so() {
        let general = General::of(&model(|config| {
            config.set_sound_set(SoundSet::Unknown("lur".into()));
        }));
        assert_eq!(general.sound_set.unknown.as_deref(), Some("lur"));
        assert!(
            general.sound_set.options[0].selected,
            "it plays as Systemets"
        );
        assert!(
            general
                .sound_set
                .options
                .iter()
                .all(|set| set.label != "Lur")
        );
    }

    #[test]
    fn the_field_names_the_key_set_and_warns_of_one_text_or_shortcuts_need() {
        let general = General::of(&model(|_| {}));
        assert_eq!(general.hold_key.label, HoldKey::default().label());
        assert_eq!(general.hold_key.warning, None);
        assert_eq!(general.hold_key.unknown, None);

        let f13 = General::of(&model(|config| config.hold_key = HoldKey::Function(13)));
        assert_eq!(f13.hold_key.label, "F13");
        assert_eq!(f13.hold_key.name, "F13");

        let right_option = General::of(&model(|config| config.hold_key = HoldKey::RightOption));
        assert!(
            right_option
                .hold_key
                .warning
                .unwrap()
                .contains("@, [ ], { } og |")
        );
        let left_shift = General::of(&model(|config| config.hold_key = HoldKey::LeftShift));
        assert!(left_shift.hold_key.warning.unwrap().contains("snarveier"));

        let unknown = General::of(&model(|config| {
            config.hold_key = HoldKey::Unknown("right-hyper".into());
        }));
        assert_eq!(unknown.hold_key.unknown.as_deref(), Some("right-hyper"));
        assert_eq!(unknown.hold_key.label, HoldKey::default().label());
    }

    #[test]
    fn the_key_is_pressed_in_the_field_except_where_the_desktop_holds_it() {
        let general = General::of(&model(|_| {}));
        assert_eq!(
            general.hold_key.choosing,
            Choosing::Pressed { waiting: false }
        );
        assert_eq!(
            general.hold_key.button(),
            Some(Action::CaptureHoldKey(true))
        );
        assert_eq!(general.hold_key.binding_text(), None);
        let mut waiting = model(|_| {});
        waiting.capturing_hold_key = true;
        let general = General::of(&waiting);
        assert_eq!(
            general.hold_key.choosing,
            Choosing::Pressed { waiting: true }
        );
        assert_eq!(
            general.hold_key.button(),
            Some(Action::CaptureHoldKey(false)),
            "the button gives up waiting"
        );

        // As on Linux, on every system, so the tests see the field Linux shows.
        let mut linux = model(|_| {});
        linux.desktop_holds_key = true;
        let general = General::of(&linux);
        assert!(matches!(
            general.hold_key.choosing,
            Choosing::Bound {
                config: HyprlandConfig::Hyprlang,
                lines: Some(_),
            }
        ));
        assert_eq!(general.hold_key.button(), None);
        let mut omarchy = model(|config| config.hold_key = HoldKey::RightCommand);
        omarchy.desktop_holds_key = true;
        omarchy.hyprland = HyprlandConfig::OmarchyLua;
        assert_eq!(
            General::of(&omarchy).hold_key.choosing,
            Choosing::Bound {
                config: HyprlandConfig::OmarchyLua,
                lines: binding(&HoldKey::RightCommand, HyprlandConfig::OmarchyLua),
            },
            "on Omarchy the field shows o.bind_hold for the key set"
        );
    }

    #[test]
    fn kopier_copies_the_lines_as_they_go_into_the_configuration() {
        let mut settings = model(|config| config.hold_key = HoldKey::RightControl);
        settings.desktop_holds_key = true;
        assert_eq!(
            General::of(&settings).hold_key.binding_text().as_deref(),
            Some(
                "bindn = , Control_R, exec, skald start\n\
                 bindrn = CTRL, Control_R, exec, skald stop"
            )
        );
        settings.hyprland = HyprlandConfig::OmarchyLua;
        let copied = General::of(&settings).hold_key.binding_text().unwrap();
        assert_eq!(
            copied.lines().collect::<Vec<_>>(),
            omarchy_binding(&HoldKey::RightControl).unwrap(),
            "the four lines of o.bind_hold, which Lua reads as the one line packaging/linux gives"
        );
        settings.config.hold_key = HoldKey::RightOption;
        assert_eq!(
            General::of(&settings).hold_key.binding_text(),
            None,
            "nothing to copy for a key Hyprland cannot bind"
        );
    }

    #[test]
    fn the_lines_fold_behind_a_plain_button() {
        assert_eq!(show_lines(false, Language::Bokmal), "Vis linjene");
        assert_eq!(show_lines(true, Language::Bokmal), "Skjul linjene");
        assert_eq!(show_lines(false, Language::Nynorsk), "Vis linjene");
        assert_eq!(show_lines(true, Language::Nynorsk), "Gøym linjene");
    }

    #[test]
    fn hyprland_binds_the_key_with_its_release_carrying_its_kind() {
        assert_eq!(
            hyprland_binding(&HoldKey::RightControl),
            Some([
                "bindn = , Control_R, exec, skald start".to_owned(),
                "bindrn = CTRL, Control_R, exec, skald stop".to_owned(),
            ]),
            "the lines in packaging/linux"
        );
        assert_eq!(
            hyprland_binding(&HoldKey::Function(13)),
            Some([
                "bindn = , F13, exec, skald start".to_owned(),
                "bindrn = , F13, exec, skald stop".to_owned(),
            ])
        );
        assert_eq!(
            hyprland_binding(&HoldKey::LeftCommand).unwrap()[1],
            "bindrn = SUPER, Super_L, exec, skald stop"
        );
        assert_eq!(hyprland_binding(&HoldKey::RightOption), None);
        assert_eq!(hyprland_binding(&HoldKey::Fn), None);
    }

    /// The `o.bind_hold` for `key` as one line, the way packaging/linux gives it.
    fn omarchy_line(key: &HoldKey) -> Option<String> {
        let lines = omarchy_binding(key)?;
        Some(
            lines
                .iter()
                .map(|line| line.trim())
                .collect::<Vec<_>>()
                .join(" "),
        )
    }

    #[test]
    fn omarchy_binds_every_key_hyprland_can_with_one_bind_hold() {
        // The line Thomas holds right ⌘ with on Omarchy (#40), Super_R on Linux.
        assert_eq!(
            omarchy_line(&HoldKey::RightCommand).as_deref(),
            Some(
                "o.bind_hold(\"Super_R\", \"Start Skald (push-to-talk)\", \"skald start\", \
                 \"Stop Skald (push-to-talk)\", \"skald stop\", { non_consuming = true })"
            )
        );
        let keys = [
            (HoldKey::RightControl, "Control_R"),
            (HoldKey::LeftControl, "Control_L"),
            (HoldKey::RightShift, "Shift_R"),
            (HoldKey::LeftShift, "Shift_L"),
            (HoldKey::LeftOption, "Alt_L"),
            (HoldKey::RightCommand, "Super_R"),
            (HoldKey::LeftCommand, "Super_L"),
            (HoldKey::Function(1), "F1"),
            (HoldKey::Function(13), "F13"),
            (HoldKey::Function(19), "F19"),
        ];
        for (key, name) in keys {
            let lines = omarchy_binding(&key).unwrap();
            assert_eq!(lines[0], format!("o.bind_hold(\"{name}\","), "{key:?}");
            assert_eq!(
                lines[1..],
                [
                    "  \"Start Skald (push-to-talk)\", \"skald start\",",
                    "  \"Stop Skald (push-to-talk)\", \"skald stop\",",
                    "  { non_consuming = true })",
                ],
                "{key:?}"
            );
            assert_eq!(
                binding(&key, HyprlandConfig::OmarchyLua),
                Some(Vec::from(lines)),
                "{key:?}"
            );
            assert_eq!(
                binding(&key, HyprlandConfig::Hyprlang),
                hyprland_binding(&key).map(Vec::from),
                "{key:?}"
            );
            // Lua's own long-line form: four lines short enough for the field.
            assert!(
                omarchy_binding(&key)
                    .unwrap()
                    .iter()
                    .all(|line| line.chars().count() <= 48),
                "{key:?}"
            );
        }
        for key in [
            HoldKey::RightOption,
            HoldKey::Fn,
            HoldKey::Unknown("right-hyper".into()),
        ] {
            assert_eq!(omarchy_binding(&key), None, "{key:?}");
            assert_eq!(binding(&key, HyprlandConfig::OmarchyLua), None, "{key:?}");
        }
    }

    #[test]
    fn the_shipped_files_hold_the_lines_the_field_shows_for_right_ctrl() {
        let conf = include_str!("../../../packaging/linux/hyprland.conf");
        let lua = include_str!("../../../packaging/linux/hyprland.lua");
        let readmes = [
            include_str!("../../../packaging/linux/README.md"),
            include_str!("../../../README.md"),
        ];
        let holds = |text: &str, line: &str| text.lines().any(|shipped| shipped == line);
        for line in hyprland_binding(&HoldKey::RightControl).unwrap() {
            assert!(holds(conf, &line), "{line}");
            assert!(readmes.iter().all(|readme| holds(readme, &line)), "{line}");
        }
        let line = omarchy_line(&HoldKey::RightControl).unwrap();
        assert!(holds(lua, &line), "{line}");
        assert!(readmes.iter().all(|readme| holds(readme, &line)), "{line}");
    }

    #[test]
    fn the_field_says_where_the_lines_go() {
        let say = |config, language| binding_intro(config, "høyre Super", language);
        assert_eq!(
            say(HyprlandConfig::Hyprlang, Language::Bokmal),
            "Skrivebordet holder tasten. Med disse linjene i Hyprland-oppsettet holder du høyre Super:"
        );
        assert_eq!(
            say(HyprlandConfig::OmarchyLua, Language::Bokmal),
            "Skrivebordet holder tasten. Med dette i ~/.config/hypr/bindings.lua holder du høyre Super:"
        );
        assert_eq!(
            binding_intro(HyprlandConfig::OmarchyLua, "høgre Super", Language::Nynorsk),
            "Skrivebordet held tasten. Med dette i ~/.config/hypr/bindings.lua held du høgre Super:"
        );
        assert!(
            binding_note(HyprlandConfig::OmarchyLua, Language::Bokmal).ends_with("bindings.lua.")
        );
        assert!(binding_note(HyprlandConfig::Hyprlang, Language::Bokmal).ends_with("linjene."));
    }

    #[test]
    fn lists_the_order_then_the_connected_then_an_unplugged_pin() {
        let general = General::of(&with_microphones(
            &["Shure MV7", "AirPods"],
            &["MacBook Pro-mikrofon", "Shure MV7"],
            Some("Yeti"),
        ));
        let rows: Vec<(&str, bool, bool, bool)> = general
            .microphones
            .iter()
            .map(|row| (row.name.as_str(), row.connected, row.in_order, row.pinned))
            .collect();
        assert_eq!(
            rows,
            [
                ("Shure MV7", true, true, false),
                ("AirPods", false, true, false),
                ("MacBook Pro-mikrofon", true, false, false),
                ("Yeti", false, false, true),
            ]
        );
        assert_eq!(
            general.microphones[0].details(Language::Bokmal),
            "koblet til"
        );
        assert_eq!(
            general.microphones[1].details(Language::Bokmal),
            "ikke koblet til"
        );
        assert_eq!(
            general.microphones[2].details(Language::Bokmal),
            "koblet til · brukes nå · ikke i rekkefølgen"
        );
        assert!(general.pinned);
        assert!(
            !general.microphones[3].can_move_up,
            "the pin alone has no place"
        );
        assert!(general.microphones[1].can_remove);
        assert!(!general.microphones[0].can_remove, "a connected one stays");
    }

    #[test]
    fn moving_a_microphone_writes_the_whole_order() {
        let general = General::of(&with_microphones(
            &["Shure MV7", "AirPods"],
            &["MacBook Pro-mikrofon", "Shure MV7"],
            None,
        ));
        assert_eq!(general.move_microphone(0, true), None);
        assert_eq!(
            general.move_microphone(0, false),
            Some(Change::MicrophoneOrder(vec![
                "AirPods".into(),
                "Shure MV7".into(),
                "MacBook Pro-mikrofon".into()
            ]))
        );
        assert_eq!(
            general.move_microphone(2, true),
            Some(Change::MicrophoneOrder(vec![
                "Shure MV7".into(),
                "MacBook Pro-mikrofon".into(),
                "AirPods".into()
            ])),
            "a connected microphone joins the order where it is moved to"
        );
        assert_eq!(general.move_microphone(2, false), None);
        assert_eq!(
            general.remove_microphone(1),
            Some(Change::MicrophoneOrder(vec!["Shure MV7".into()]))
        );
        assert_eq!(general.remove_microphone(0), None);
    }

    #[test]
    fn the_pin_is_set_from_a_row_and_removed_with_the_first_connected() {
        let general = General::of(&with_microphones(
            &["Shure MV7"],
            &["Shure MV7"],
            Some("Shure MV7"),
        ));
        assert_eq!(general.pin_microphone(0), None, "pinned already");
        assert_eq!(
            general.unpin_microphone(),
            Some(Change::PinMicrophone(None))
        );
        let general = General::of(&with_microphones(&["Shure MV7"], &["Shure MV7"], None));
        assert_eq!(
            general.pin_microphone(0),
            Some(Change::PinMicrophone(Some("Shure MV7".into())))
        );
        assert_eq!(general.unpin_microphone(), None);
    }

    /// Every text of Generelt in `say`, for the given settings.
    fn texts(model: &SettingsModel, say: Language) -> Vec<String> {
        let general = General::of(model);
        let mut texts = vec![
            general.hold_key.label.clone(),
            general.hold_key.name.clone(),
            press_a_key(say).to_owned(),
            keys_taken(say).to_owned(),
        ];
        texts.extend(general.hold_key.warning.clone());
        let name = &general.hold_key.name;
        for config in [HyprlandConfig::Hyprlang, HyprlandConfig::OmarchyLua] {
            texts.push(binding_intro(config, name, say));
            texts.push(binding_note(config, say).to_owned());
        }
        texts.push(not_bindable(name, say));
        texts.extend([false, true].map(|showing| show_lines(showing, say).to_owned()));
        texts.extend(general.language.options.iter().map(|c| c.label.to_string()));
        texts.extend(
            general
                .sound_set
                .options
                .iter()
                .map(|c| c.label.to_string()),
        );
        texts.extend(
            general
                .overlay_theme
                .options
                .iter()
                .map(|c| c.label.to_string()),
        );
        texts.extend(general.microphones.iter().map(|row| row.details(say)));
        texts
    }

    #[test]
    fn in_nynorsk_every_text_of_generelt_is_nynorsk() {
        for key in [
            HoldKey::RightCommand,
            HoldKey::LeftShift,
            HoldKey::RightOption,
            HoldKey::Fn,
            HoldKey::Unknown("right-hyper".into()),
        ] {
            let mut settings =
                with_microphones(&["AirPods", "Shure MV7"], &["Shure MV7", "Yeti"], None);
            settings.config.language = Language::Nynorsk;
            settings.config.hold_key = key;
            for text in texts(&settings, Language::Nynorsk) {
                skald_core::nynorsk_check::assert_nynorsk(&text);
            }
        }
    }

    #[test]
    fn in_nynorsk_the_parts_are_set_into_nynorsk_sentences() {
        let mut settings =
            with_microphones(&["AirPods", "Shure MV7"], &["Shure MV7", "Yeti"], None);
        settings.config.language = Language::Nynorsk;
        settings.config.hold_key = HoldKey::RightControl;
        let general = General::of(&settings);
        let details: Vec<String> = general
            .microphones
            .iter()
            .map(|row| row.details(Language::Nynorsk))
            .collect();
        assert_eq!(
            details,
            [
                "ikkje kopla til",
                "kopla til · blir brukt no",
                "kopla til · ikkje i rekkjefølgja"
            ]
        );
        assert_eq!(
            general.hold_key.label,
            HoldKey::RightControl.label_in(Language::Nynorsk)
        );
        assert!(general.hold_key.label.starts_with("Høgre "));
        let system: Vec<&str> = general
            .sound_set
            .options
            .iter()
            .filter(|choice| choice.value == SoundSet::System)
            .map(|choice| choice.label.as_ref())
            .collect();
        assert_eq!(system, ["Frå systemet (standard)"]);
    }

    #[test]
    fn choosing_nynorsk_turns_every_text_of_generelt_that_differs() {
        let bokmal = with_microphones(&["AirPods"], &["Shure MV7"], None);
        let mut nynorsk = bokmal.clone();
        nynorsk.config.language = Language::Nynorsk;
        let (before, after) = (
            texts(&bokmal, Language::Bokmal),
            texts(&nynorsk, Language::Nynorsk),
        );
        assert_eq!(before.len(), after.len());
        assert!(before.contains(&"Systemets (standard)".to_owned()));
        assert!(after.contains(&"Frå systemet (standard)".to_owned()));
        assert!(before.contains(&"Usynlig".to_owned()) && after.contains(&"Usynleg".to_owned()));
        // Applying the change the Skriftspråk control sends turns the tab at once.
        let mut config = bokmal.config.clone();
        Change::Language(Language::Nynorsk).apply(&mut config);
        let applied = SettingsModel {
            config,
            ..bokmal.clone()
        };
        assert_eq!(texts(&applied, Language::Nynorsk), after);
    }
}
