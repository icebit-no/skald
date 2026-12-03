//! The welcome step, before the model, for a user who has never run Skald: Skriftspråk and start at login
//! (docs/design.md, First run; D-104). Its choices are the window's until the user goes on from the step,
//! and are written to the configuration then, as the settings window would write them.

use skald_core::config::Language;

/// What the welcome step holds besides the language, which is the window's own
/// ([`crate::FirstRunModel::language`]), so its words switch the moment it is picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Welcome {
    /// «Start Skald ved innlogging», ticked until the user unticks it. The configuration's default stays
    /// off, for a user who never sees this window.
    pub start_at_login: bool,
    /// The user went on from the step, and its choices were written.
    pub done: bool,
}

impl Default for Welcome {
    fn default() -> Self {
        Self {
            start_at_login: true,
            done: false,
        }
    }
}

/// The written standard to propose, from the system's preferred languages as BCP 47 tags (`nn-NO`) or
/// POSIX locales (`nn_NO.UTF-8`), most preferred first: nynorsk where Norwegian Nynorsk comes before any
/// other Norwegian, bokmål otherwise. A system set to English with nynorsk further down the list writes
/// nynorsk, since Norwegian is all Skald writes.
pub fn proposed_language<S: AsRef<str>>(locales: impl IntoIterator<Item = S>) -> Language {
    for locale in locales {
        let primary = locale
            .as_ref()
            .split(['-', '_', '.', '@'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        match primary.as_str() {
            "nn" => return Language::Nynorsk,
            "nb" | "no" => return Language::Bokmal,
            _ => {}
        }
    }
    Language::Bokmal
}

/// The step's heading for the written standard.
pub fn language_heading(say: Language) -> &'static str {
    say.pick("Skriftspråk", "Skriftspråk")
}

/// What the written standard decides.
pub fn language_help(say: Language) -> &'static str {
    say.pick(
        "Det du dikterer, blir skrevet på bokmål eller nynorsk, og Skald bruker det samme i menyen og \
         vinduene.",
        "Det du dikterer, blir skrive på bokmål eller nynorsk, og Skald brukar det same i menyen og \
         vindauga.",
    )
}

/// The two segments, in the order Settings shows them; each reads the same in both standards.
pub const LANGUAGES: [(Language, &str); 2] =
    [(Language::Bokmal, "Bokmål"), (Language::Nynorsk, "Nynorsk")];

/// The step's heading for start at login.
pub fn login_heading(say: Language) -> &'static str {
    say.pick("Oppstart", "Oppstart")
}

/// The checkbox, named as the setting in Generelt is.
pub fn login_label(say: Language) -> &'static str {
    say.pick("Start Skald ved innlogging", "Start Skald ved innlogging")
}

pub fn login_help(say: Language) -> &'static str {
    say.pick(
        "Da er Skald klar når du har logget inn.",
        "Då er Skald klar når du har logga inn.",
    )
}

/// Where both choices are changed later.
pub fn later(say: Language) -> &'static str {
    say.pick(
        "Begge kan endres senere under Innstillinger › Generelt.",
        "Begge kan endrast seinare under Innstillingar › Generelt.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nynorsk_is_proposed_where_the_system_puts_it_first_among_norwegian() {
        let proposed = |locales: &[&str]| proposed_language(locales.iter().copied());
        assert_eq!(proposed(&["nn-NO"]), Language::Nynorsk);
        assert_eq!(proposed(&["nn_NO.UTF-8"]), Language::Nynorsk, "Linux");
        assert_eq!(proposed(&["NN"]), Language::Nynorsk);
        assert_eq!(proposed(&["en-GB", "nn-NO", "nb-NO"]), Language::Nynorsk);
        assert_eq!(proposed(&["nb-NO", "nn-NO"]), Language::Bokmal);
        assert_eq!(
            proposed(&["no-NO"]),
            Language::Bokmal,
            "Norwegian, unspecified"
        );
        assert_eq!(proposed(&["nb_NO.UTF-8@euro"]), Language::Bokmal);
        assert_eq!(proposed(&["en-US", "sv-SE"]), Language::Bokmal);
        assert_eq!(proposed(&[]), Language::Bokmal);
        assert_eq!(
            proposed_language(vec!["nn-NO".to_owned()]),
            Language::Nynorsk,
            "as sys-locale gives them"
        );
        assert_eq!(
            proposed(&["nno"]),
            Language::Bokmal,
            "not a tag Skald knows"
        );
    }

    #[test]
    fn the_step_starts_ticked_and_not_done() {
        assert_eq!(
            Welcome::default(),
            Welcome {
                start_at_login: true,
                done: false
            }
        );
    }

    #[test]
    fn every_text_has_its_nynorsk_form() {
        for text in [
            language_help(Language::Nynorsk),
            login_help(Language::Nynorsk),
            later(Language::Nynorsk),
            login_label(Language::Nynorsk),
            login_heading(Language::Nynorsk),
            language_heading(Language::Nynorsk),
        ] {
            skald_core::nynorsk_check::assert_nynorsk(text);
        }
        assert_ne!(
            language_help(Language::Bokmal),
            language_help(Language::Nynorsk)
        );
        assert_ne!(later(Language::Bokmal), later(Language::Nynorsk));
        assert_eq!(
            login_label(Language::Bokmal),
            "Start Skald ved innlogging",
            "as Generelt names it"
        );
    }
}
