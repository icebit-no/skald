//! Step two: what each permission is for, its state, and the button that gets it granted. macOS's own
//! settings, «Systeminnstillinger», «Personvern og sikkerhet», «Tilgjengelighet» and «Mikrofon», are named
//! as macOS names them, which is bokmål, in nynorsk too (D-66).

use skald_core::config::Language;

use crate::action::{Action, Permission};
use crate::button::ButtonSpec;
use crate::model::{Access, ListedAs, Permissions, Platform};

/// macOS may ask about the clipboard the first time Skald puts the previous one back (docs/design.md,
/// Insertion); the step says so before it happens.
pub fn clipboard_note(say: Language) -> &'static str {
    say.pick(
        "macOS kan spørre én gang om Skald får lese utklippstavlen. Skald leser den bare for å legge \
         tilbake det som lå der, etter at teksten er satt inn. Svarer du nei, blir teksten liggende på \
         utklippstavlen.",
        "macOS kan spørje éin gong om Skald får lese utklippstavla. Skald les ho berre for å legge \
         tilbake det som låg der, etter at teksten er sett inn. Svarar du nei, blir teksten liggande på \
         utklippstavla.",
    )
}

/// What the step calls the program a program started from a terminal is listed as, when its name was not
/// found; the same in nynorsk.
const UNNAMED_PROGRAM: &str = "terminalprogrammet";

/// The name the system's settings list Skald's permissions under.
fn listed_name(listed: &ListedAs) -> &str {
    match listed {
        ListedAs::Skald => "Skald",
        ListedAs::StartedFrom(Some(name)) => name,
        ListedAs::StartedFrom(None) => UNNAMED_PROGRAM,
    }
}

/// The window comes back to the front by itself once a permission is granted.
pub fn come_back_note(listed: &ListedAs, say: Language) -> String {
    let name = listed_name(listed);
    say.pick(
        format!(
            "Når du har slått på {name} i Systeminnstillinger, kommer dette vinduet fram igjen av seg \
             selv."
        ),
        format!(
            "Når du har slått på {name} i Systeminnstillinger, kjem dette vindauget fram att av seg \
             sjølv."
        ),
    )
}

/// What to turn on, when Skald was started from another program, as from a terminal: macOS lists that
/// program, not Skald.
pub fn started_from_note(listed: &ListedAs, say: Language) -> Option<String> {
    match listed {
        ListedAs::Skald => None,
        ListedAs::StartedFrom(Some(name)) => Some(say.pick(
            format!(
                "Skald er startet fra {name}, så macOS viser {name}, ikke Skald, under \
                 Tilgjengelighet og Mikrofon. Slå på {name} der."
            ),
            format!(
                "Skald er starta frå {name}, så macOS viser {name}, ikkje Skald, under \
                 Tilgjengelighet og Mikrofon. Slå på {name} der."
            ),
        )),
        ListedAs::StartedFrom(None) => Some(
            say.pick(
                "Skald er startet fra et terminalprogram, så macOS viser terminalprogrammet, ikke \
                 Skald, under Tilgjengelighet og Mikrofon. Slå på terminalprogrammet der.",
                "Skald er starta frå eit terminalprogram, så macOS viser terminalprogrammet, ikkje \
                 Skald, under Tilgjengelighet og Mikrofon. Slå på terminalprogrammet der.",
            )
            .to_owned(),
        ),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionRow {
    pub permission: Permission,
    pub name: &'static str,
    pub purpose: &'static str,
    pub granted: bool,
    pub state: &'static str,
    /// Refused or forbidden: shown as a warning.
    pub refused: bool,
    /// Where the system keeps the setting, for a permission only the user can turn on there.
    pub hint: Option<String>,
    pub button: Option<ButtonSpec>,
}

/// The permissions this platform asks for, in the order the step lists them, in `say`.
pub fn rows(
    platform: Platform,
    permissions: &Permissions,
    listed: &ListedAs,
    say: Language,
) -> Vec<PermissionRow> {
    let mut rows = vec![row(
        Permission::Microphone,
        permissions.microphone,
        (platform, listed),
        say,
    )];
    if platform.asks_for_accessibility() {
        rows.push(row(
            Permission::Accessibility,
            permissions.accessibility,
            (platform, listed),
            say,
        ));
    }
    rows
}

fn row(
    permission: Permission,
    access: Access,
    (platform, listed): (Platform, &ListedAs),
    say: Language,
) -> PermissionRow {
    // The names are the system's own.
    let (name, purpose) = match permission {
        Permission::Microphone => (
            "Mikrofon",
            say.pick("for å høre det du sier", "for å høyre det du seier"),
        ),
        Permission::Accessibility => (
            "Tilgjengelighet",
            say.pick("for tasten og innsettingen", "for tasten og innsettinga"),
        ),
    };
    let settings = if platform == Platform::MacOs {
        say.pick("Åpne Systeminnstillinger", "Opne Systeminnstillinger")
    } else {
        say.pick("Åpne innstillingene", "Opne innstillingane")
    };
    let (state, button) = match access {
        Access::Granted => (say.pick("Gitt", "Gitt"), None),
        Access::NotAsked => (
            say.pick("Ikke gitt ennå", "Ikkje gitt enno"),
            Some(ButtonSpec::primary(
                say.pick("Gi tilgang", "Gi tilgang"),
                Action::RequestAccess(permission),
            )),
        ),
        Access::Denied => (
            say.pick("Avslått", "Avslått"),
            Some(ButtonSpec::primary(
                settings,
                Action::OpenSettings(permission),
            )),
        ),
        Access::Restricted => (
            say.pick(
                "Sperret av en regel på denne maskinen",
                "Sperra av ein regel på denne maskina",
            ),
            None,
        ),
    };
    let hint = (access == Access::Denied && platform == Platform::MacOs).then(|| {
        // The same in nynorsk: «Slå på» and macOS's own names.
        format!(
            "Slå på {} under Personvern og sikkerhet › {name}.",
            listed_name(listed)
        )
    });
    PermissionRow {
        permission,
        name,
        purpose,
        granted: access == Access::Granted,
        state,
        refused: matches!(access, Access::Denied | Access::Restricted),
        hint,
        button,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(platform: Platform, microphone: Access, accessibility: Access) -> Vec<PermissionRow> {
        super::rows(
            platform,
            &Permissions {
                microphone,
                accessibility,
            },
            &ListedAs::Skald,
            Language::Bokmal,
        )
    }

    #[test]
    fn macos_asks_for_the_microphone_and_accessibility() {
        let rows = rows(Platform::MacOs, Access::Granted, Access::NotAsked);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].name, "Mikrofon");
        assert!(rows[0].granted);
        assert_eq!(rows[0].state, "Gitt");
        assert_eq!(rows[0].button, None);

        assert_eq!(rows[1].name, "Tilgjengelighet");
        assert_eq!(rows[1].purpose, "for tasten og innsettingen");
        assert_eq!(
            rows[1].button,
            Some(ButtonSpec::primary(
                "Gi tilgang",
                Action::RequestAccess(Permission::Accessibility)
            ))
        );
    }

    #[test]
    fn a_refusal_opens_the_pane_where_it_is_undone() {
        let rows = rows(Platform::MacOs, Access::Denied, Access::Granted);
        assert_eq!(rows[0].state, "Avslått");
        assert!(rows[0].refused);
        assert_eq!(
            rows[0].button,
            Some(ButtonSpec::primary(
                "Åpne Systeminnstillinger",
                Action::OpenSettings(Permission::Microphone)
            ))
        );
        assert_eq!(
            rows[0].hint.as_deref(),
            Some("Slå på Skald under Personvern og sikkerhet › Mikrofon.")
        );
    }

    #[test]
    fn a_policy_leaves_nothing_to_press() {
        let rows = rows(Platform::MacOs, Access::Restricted, Access::Granted);
        assert_eq!(rows[0].state, "Sperret av en regel på denne maskinen");
        assert_eq!(rows[0].button, None);
        assert!(!rows[0].granted);
    }

    #[test]
    fn windows_and_linux_ask_for_the_microphone_only() {
        for platform in [Platform::Windows, Platform::Linux] {
            let rows = rows(platform, Access::Denied, Access::NotAsked);
            assert_eq!(rows.len(), 1);
            assert_eq!(
                rows[0].button.as_ref().unwrap().label,
                "Åpne innstillingene"
            );
            assert_eq!(rows[0].hint, None);
        }
    }

    #[test]
    fn a_skald_started_from_a_terminal_names_the_terminal_to_turn_on() {
        let herdr = ListedAs::StartedFrom(Some("Herdr Core".into()));
        let note = started_from_note(&herdr, Language::Bokmal).unwrap();
        assert!(
            note.contains("viser Herdr Core, ikke Skald, under Tilgjengelighet og Mikrofon"),
            "{note}"
        );
        assert!(note.ends_with("Slå på Herdr Core der."), "{note}");
        assert!(
            come_back_note(&herdr, Language::Bokmal)
                .starts_with("Når du har slått på Herdr Core i")
        );
        let denied = super::rows(
            Platform::MacOs,
            &Permissions {
                microphone: Access::Denied,
                accessibility: Access::Denied,
            },
            &herdr,
            Language::Bokmal,
        );
        assert_eq!(
            denied[1].hint.as_deref(),
            Some("Slå på Herdr Core under Personvern og sikkerhet › Tilgjengelighet.")
        );

        let unnamed = ListedAs::StartedFrom(None);
        let note = started_from_note(&unnamed, Language::Bokmal).unwrap();
        assert!(note.contains("ikke Skald"), "{note}");
        assert!(note.ends_with("Slå på terminalprogrammet der."), "{note}");

        assert_eq!(started_from_note(&ListedAs::Skald, Language::Bokmal), None);
        assert!(
            come_back_note(&ListedAs::Skald, Language::Bokmal)
                .starts_with("Når du har slått på Skald i")
        );
    }

    #[test]
    fn the_clipboard_note_uses_the_apps_own_words() {
        assert!(clipboard_note(Language::Bokmal).contains("satt inn"));
        assert!(clipboard_note(Language::Nynorsk).contains("sett inn"));
        for say in [Language::Bokmal, Language::Nynorsk] {
            assert!(!clipboard_note(say).contains("innliming"));
        }
    }

    #[test]
    fn in_nynorsk_every_row_and_note_is_nynorsk_and_names_what_macos_lists() {
        let accesses = [
            Access::Granted,
            Access::NotAsked,
            Access::Denied,
            Access::Restricted,
        ];
        let listings = [
            ListedAs::Skald,
            ListedAs::StartedFrom(Some("Herdr Core".into())),
            ListedAs::StartedFrom(None),
        ];
        for platform in [Platform::MacOs, Platform::Windows, Platform::Linux] {
            for access in accesses {
                for listed in &listings {
                    let permissions = Permissions {
                        microphone: access,
                        accessibility: access,
                    };
                    for row in super::rows(platform, &permissions, listed, Language::Nynorsk) {
                        let words = [
                            Some(row.purpose),
                            Some(row.state),
                            row.button.as_ref().map(|button| button.label),
                            row.hint.as_deref(),
                        ];
                        for text in words.into_iter().flatten() {
                            skald_core::nynorsk_check::assert_nynorsk(text);
                        }
                    }
                }
            }
        }
        for listed in &listings {
            skald_core::nynorsk_check::assert_nynorsk(&come_back_note(listed, Language::Nynorsk));
            if let Some(note) = started_from_note(listed, Language::Nynorsk) {
                skald_core::nynorsk_check::assert_nynorsk(&note);
            }
        }
        skald_core::nynorsk_check::assert_nynorsk(clipboard_note(Language::Nynorsk));

        let herdr = ListedAs::StartedFrom(Some("Herdr Core".into()));
        assert_eq!(
            started_from_note(&herdr, Language::Nynorsk).as_deref(),
            Some(
                "Skald er starta frå Herdr Core, så macOS viser Herdr Core, ikkje Skald, under \
                 Tilgjengelighet og Mikrofon. Slå på Herdr Core der."
            )
        );
        let denied = super::rows(
            Platform::MacOs,
            &Permissions {
                microphone: Access::Denied,
                accessibility: Access::Granted,
            },
            &herdr,
            Language::Nynorsk,
        );
        assert_eq!(
            denied[0].hint.as_deref(),
            Some("Slå på Herdr Core under Personvern og sikkerhet › Mikrofon.")
        );
        assert_eq!(
            denied[0].button.as_ref().unwrap().label,
            "Opne Systeminnstillinger"
        );
    }
}
