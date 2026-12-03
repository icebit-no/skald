//! What the window says while the configuration file cannot be read: Skald keeps the settings from before
//! and takes nothing from the file until it reads again (docs/design.md, Settings).

use std::path::PathBuf;

use skald_core::config::Language;

/// The configuration file as Skald last found it, when it could not read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrokenConfig {
    pub path: PathBuf,
    /// The line, counted from 1, where the text stopped making sense; `None` when the file could not be
    /// opened.
    pub line: Option<usize>,
}

impl BrokenConfig {
    pub fn notice(&self, say: Language) -> String {
        let path = self.path.display();
        let at = self
            .line
            .map(|line| format!(", linje {line}"))
            .unwrap_or_default();
        match say {
            Language::Bokmal => format!(
                "Skald kan ikke lese {path}{at}, så det som står der nå, er ikke tatt i bruk. \
                 Innstillingene fra før gjelder til filen er rettet."
            ),
            Language::Nynorsk => format!(
                "Skald kan ikkje lese {path}{at}, så det som står der no, er ikkje teke i bruk. \
                 Innstillingane frå før gjeld til fila er retta."
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notice_names_the_file_and_the_line_in_both_written_forms() {
        let broken = BrokenConfig {
            path: "/Users/kari/Library/Application Support/Skald/config.toml".into(),
            line: Some(4),
        };
        assert_eq!(
            broken.notice(Language::Bokmal),
            "Skald kan ikke lese /Users/kari/Library/Application Support/Skald/config.toml, linje 4, \
             så det som står der nå, er ikke tatt i bruk. Innstillingene fra før gjelder til filen er \
             rettet."
        );
        let nynorsk = broken.notice(Language::Nynorsk);
        skald_core::nynorsk_check::assert_nynorsk(&nynorsk);
        assert!(nynorsk.contains("config.toml, linje 4, så"), "{nynorsk}");

        let unopened = BrokenConfig {
            line: None,
            ..broken
        };
        assert!(unopened.notice(Language::Bokmal).starts_with(
            "Skald kan ikke lese /Users/kari/Library/Application Support/Skald/config.toml, så"
        ),);
    }
}
