//! Step three: the test dictation. The take is inserted into a text field in the window, so the whole way
//! from the key to the inserted text is tried; what Skald heard is shown beside it when the text did not
//! reach the field.

use skald_core::config::{HoldKey, Language};
use skald_core::hold_key::Keyboard;

use crate::action::Action;
use crate::button::ButtonSpec;
use crate::download::Download;
use crate::model::{
    FirstRunModel, MicrophoneProblem, Permissions, Platform, TestDictation, TestFailure,
};

/// What the empty field says.
pub fn field_placeholder(say: Language) -> &'static str {
    say.pick("Teksten settes inn her", "Teksten blir sett inn her")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestView {
    /// «Hold høyre ⌘ og si "Hei, dette er en prøve"».
    pub instruction: String,
    /// Why the test cannot start yet.
    pub waiting_for: Option<&'static str>,
    /// The field the take is inserted into shows once the test can run.
    pub field: bool,
    pub status: Option<String>,
    /// The take's text, shown when it did not reach the field.
    pub heard: Option<String>,
    /// Shown as a warning.
    pub problem: Option<String>,
    pub button: Option<ButtonSpec>,
    pub done: bool,
}

impl TestView {
    /// `field` is what the text field holds. The words are in the model's language.
    pub fn of(model: &FirstRunModel, permissions: &Permissions, field: &str) -> Self {
        let say = model.language;
        let key = hold_key_name(&model.hold_key, model.platform, say);
        let blank = TestView {
            instruction: say.pick(
                format!("Hold {key} og si \"Hei, dette er en prøve\""),
                format!("Hald {key} og sei \"Hei, dette er ei prøve\""),
            ),
            waiting_for: None,
            field: false,
            status: None,
            heard: None,
            problem: None,
            button: None,
            done: false,
        };
        let model_ready = model.download == Download::Ready;
        let permissions = permissions.granted(model.platform);
        if !model_ready || !permissions {
            return TestView {
                waiting_for: Some(match (model_ready, permissions) {
                    (false, false) => say.pick(
                        "Prøven kan starte når modellen er lastet ned og tilgangene er gitt.",
                        "Prøva kan starte når modellen er lasta ned og tilgangane er gitt.",
                    ),
                    (false, true) => say.pick(
                        "Prøven kan starte når modellen er lastet ned.",
                        "Prøva kan starte når modellen er lasta ned.",
                    ),
                    _ => say.pick(
                        "Prøven kan starte når tilgangene er gitt.",
                        "Prøva kan starte når tilgangane er gitt.",
                    ),
                }),
                ..blank
            };
        }
        let blank = TestView {
            field: true,
            ..blank
        };
        let again = say.pick(
            "Hold tasten igjen for å prøve en gang til.",
            "Hald tasten igjen for å prøve ein gong til.",
        );
        match &model.test {
            TestDictation::NotStarted => TestView {
                button: Some(ButtonSpec::primary(
                    say.pick("Start prøven", "Start prøva"),
                    Action::RunTest,
                )),
                ..blank
            },
            TestDictation::Loading => TestView {
                status: Some(
                    say.pick("Laster modellen …", "Lastar modellen …")
                        .to_owned(),
                ),
                ..blank
            },
            TestDictation::Listening => TestView {
                status: Some(say.pick(
                    format!("Klar. Hold {key} når du vil snakke."),
                    format!("Klar. Hald {key} når du vil snakke."),
                )),
                ..blank
            },
            TestDictation::Recording => TestView {
                status: Some(
                    say.pick(
                        "Tar opp. Slipp tasten når du er ferdig.",
                        "Tek opp. Slepp tasten når du er ferdig.",
                    )
                    .to_owned(),
                ),
                ..blank
            },
            TestDictation::Transcribing => TestView {
                status: Some(
                    say.pick("Gjenkjenner talen …", "Kjenner att talen …")
                        .to_owned(),
                ),
                ..blank
            },
            TestDictation::Heard { text } if reached(field, text) => TestView {
                status: Some(say.pick(format!("Satt inn. {again}"), format!("Sett inn. {again}"))),
                done: true,
                ..blank
            },
            TestDictation::Heard { text } => TestView {
                heard: Some(text.clone()),
                problem: Some(
                    say.pick(
                        "Teksten kom ikke inn i feltet. Klikk i feltet og prøv igjen.",
                        "Teksten kom ikkje inn i feltet. Klikk i feltet og prøv igjen.",
                    )
                    .to_owned(),
                ),
                done: true,
                ..blank
            },
            TestDictation::HeardNothing { microphone } => TestView {
                problem: Some(say.pick(
                    format!("Hørte ingenting · lyttet på {microphone}"),
                    format!("Høyrde ingenting · lytta på {microphone}"),
                )),
                status: Some(again.to_owned()),
                ..blank
            },
            TestDictation::Failed(failure) => TestView {
                problem: Some(failure_words(failure, say)),
                button: Some(ButtonSpec::primary(
                    say.pick("Start prøven igjen", "Start prøva igjen"),
                    Action::RunTest,
                )),
                ..blank
            },
        }
    }
}

/// Why the test could not run, in `say`. The engine's words and the loop's line are set in as they came.
fn failure_words(failure: &TestFailure, say: Language) -> String {
    match failure {
        TestFailure::NoMicrophone => say
            .pick(
                "Ingen mikrofon er koblet til.",
                "Ingen mikrofon er kopla til.",
            )
            .to_owned(),
        TestFailure::MicrophoneNotOpened { microphone, why } => {
            let why = match why {
                MicrophoneProblem::NotConnected => say
                    .pick(
                        "mikrofonen er ikke koblet til",
                        "mikrofonen er ikkje kopla til",
                    )
                    .to_owned(),
                MicrophoneProblem::PermissionDenied => say
                    .pick(
                        "Skald har ikke tilgang til mikrofonen",
                        "Skald har ikkje tilgang til mikrofonen",
                    )
                    .to_owned(),
                MicrophoneProblem::Busy => say
                    .pick("et annet program bruker den", "eit anna program brukar han")
                    .to_owned(),
                MicrophoneProblem::UnsupportedFormat(detail) => say.pick(
                    format!("lydformatet støttes ikke ({detail})"),
                    format!("lydformatet blir ikkje støtta ({detail})"),
                ),
                MicrophoneProblem::System(detail) => say.pick(
                    format!("lydsystemet feilet ({detail})"),
                    format!("lydsystemet feila ({detail})"),
                ),
            };
            say.pick(
                format!("Kunne ikke åpne {microphone}: {why}."),
                format!("Kunne ikkje opne {microphone}: {why}."),
            )
        }
        TestFailure::TranscriptionFailed(reason) => say.pick(
            format!("Transkriberingen feilet: {reason}"),
            format!("Transkriberinga feila: {reason}"),
        ),
        TestFailure::Stopped(line) => line.clone(),
    }
}

/// Whether the field holds the take's text. Skald inserts it with a trailing space, and the user may
/// have typed around it.
fn reached(field: &str, text: &str) -> bool {
    let text = text.trim();
    !text.is_empty() && field.contains(text)
}

/// The key as the instruction names it in `say`, as the platform's keyboard labels it; a key a newer
/// Skald wrote is named as the platform's own, which Skald listens for in its place.
pub fn hold_key_name(key: &HoldKey, platform: Platform, say: Language) -> String {
    let keyboard = match platform {
        Platform::MacOs => Keyboard::Mac,
        Platform::Windows => Keyboard::Windows,
        Platform::Linux => Keyboard::Linux,
    };
    key.name_on(keyboard, say)
}

#[cfg(test)]
mod tests {
    use skald_models::Status;

    use super::*;
    use crate::model::{Access, ModelCard};

    const GRANTED: Permissions = Permissions {
        microphone: Access::Granted,
        accessibility: Access::Granted,
    };

    fn ready() -> FirstRunModel {
        let card = ModelCard::of(skald_models::find("nb-whisper-large").unwrap()).unwrap();
        let mut model = FirstRunModel::new(card, Status::Ready);
        model.platform = Platform::MacOs;
        model.hold_key = HoldKey::RightCommand;
        model
    }

    fn view(model: &FirstRunModel) -> TestView {
        TestView::of(model, &GRANTED, "")
    }

    #[test]
    fn the_instruction_is_design_mds_with_the_key_in_use() {
        let mut model = ready();
        assert_eq!(
            view(&model).instruction,
            "Hold høyre ⌘ og si \"Hei, dette er en prøve\""
        );
        model.platform = Platform::Windows;
        model.hold_key = HoldKey::RightControl;
        assert_eq!(
            view(&model).instruction,
            "Hold høyre Ctrl og si \"Hei, dette er en prøve\""
        );
        model.platform = Platform::MacOs;
        assert!(view(&model).instruction.contains("høyre Control"));
        model.hold_key = HoldKey::Function(13);
        assert_eq!(
            view(&model).instruction,
            "Hold F13 og si \"Hei, dette er en prøve\""
        );
        model.hold_key = HoldKey::LeftOption;
        assert!(view(&model).instruction.contains("venstre ⌥"));
        model.hold_key = HoldKey::Unknown("right-hyper".into());
        assert!(view(&model).instruction.contains("høyre ⌘"));
    }

    #[test]
    fn the_test_waits_for_the_model_and_the_permissions() {
        let mut model = ready();
        model.download = Download::Stopped { received: 1 };
        let mut permissions = GRANTED;
        permissions.microphone = Access::Denied;
        let waiting = TestView::of(&model, &permissions, "");
        assert_eq!(
            waiting.waiting_for,
            Some("Prøven kan starte når modellen er lastet ned og tilgangene er gitt.")
        );
        assert_eq!(waiting.button, None);
        assert!(!waiting.field, "nothing can be inserted yet");

        assert_eq!(
            TestView::of(&model, &GRANTED, "").waiting_for,
            Some("Prøven kan starte når modellen er lastet ned.")
        );
        model.download = Download::Ready;
        permissions.microphone = Access::Granted;
        permissions.accessibility = Access::NotAsked;
        assert_eq!(
            TestView::of(&model, &permissions, "").waiting_for,
            Some("Prøven kan starte når tilgangene er gitt.")
        );
    }

    #[test]
    fn a_ready_test_shows_the_field_and_starts_on_the_users_word() {
        let ready = view(&ready());
        assert_eq!(ready.waiting_for, None);
        assert!(ready.field);
        assert_eq!(
            ready.button,
            Some(ButtonSpec::primary("Start prøven", Action::RunTest))
        );
    }

    #[test]
    fn each_stage_of_a_take_is_shown() {
        let mut model = ready();
        let status = |model: &FirstRunModel| view(model).status;
        model.test = TestDictation::Loading;
        assert_eq!(status(&model).as_deref(), Some("Laster modellen …"));
        model.test = TestDictation::Listening;
        assert_eq!(
            status(&model).as_deref(),
            Some("Klar. Hold høyre ⌘ når du vil snakke.")
        );
        model.test = TestDictation::Recording;
        assert_eq!(
            status(&model).as_deref(),
            Some("Tar opp. Slipp tasten når du er ferdig.")
        );
        model.test = TestDictation::Transcribing;
        assert_eq!(status(&model).as_deref(), Some("Gjenkjenner talen …"));
    }

    #[test]
    fn a_take_that_reached_the_field_completes_the_step() {
        let mut model = ready();
        model.test = TestDictation::Heard {
            text: "Hei, dette er en prøve.".into(),
        };
        let inserted = TestView::of(&model, &GRANTED, "Hei, dette er en prøve. ");
        assert!(inserted.done);
        assert_eq!(inserted.heard, None);
        assert_eq!(inserted.problem, None);
        assert_eq!(
            inserted.status.as_deref(),
            Some("Satt inn. Hold tasten igjen for å prøve en gang til.")
        );
        assert!(
            TestView::of(&model, &GRANTED, "Først: Hei, dette er en prøve. ").done,
            "the user may have typed around it"
        );
    }

    #[test]
    fn a_take_that_missed_the_field_shows_what_skald_heard() {
        let mut model = ready();
        model.test = TestDictation::Heard {
            text: "Hei, dette er en prøve.".into(),
        };
        let missed = TestView::of(&model, &GRANTED, "");
        assert_eq!(missed.heard.as_deref(), Some("Hei, dette er en prøve."));
        assert_eq!(
            missed.problem.as_deref(),
            Some("Teksten kom ikke inn i feltet. Klikk i feltet og prøv igjen.")
        );
        assert!(missed.done, "Skald heard it; only the insertion missed");
    }

    #[test]
    fn nothing_heard_and_a_failure_are_shown() {
        let mut model = ready();
        model.test = TestDictation::HeardNothing {
            microphone: "MacBook Pro-mikrofon".into(),
        };
        let nothing = view(&model);
        assert_eq!(
            nothing.problem.as_deref(),
            Some("Hørte ingenting · lyttet på MacBook Pro-mikrofon")
        );
        assert!(!nothing.done);

        model.test = TestDictation::Failed(TestFailure::Stopped(
            "Kunne ikke lese talemodellen: avbrutt".into(),
        ));
        let failed = view(&model);
        assert_eq!(
            failed.problem.as_deref(),
            Some("Kunne ikke lese talemodellen: avbrutt"),
            "the loop's line as the terminal printed it"
        );
        assert_eq!(failed.button.unwrap().action, Action::RunTest);

        model.test = TestDictation::Failed(TestFailure::MicrophoneNotOpened {
            microphone: "Shure MV7".into(),
            why: MicrophoneProblem::Busy,
        });
        assert_eq!(
            view(&model).problem.as_deref(),
            Some("Kunne ikke åpne Shure MV7: et annet program bruker den.")
        );
    }

    fn nynorsk(mut model: FirstRunModel) -> FirstRunModel {
        model.language = Language::Nynorsk;
        model
    }

    #[test]
    fn in_nynorsk_the_instruction_names_the_key_in_nynorsk() {
        let mut model = nynorsk(ready());
        assert_eq!(
            view(&model).instruction,
            "Hald høgre ⌘ og sei \"Hei, dette er ei prøve\""
        );
        model.platform = Platform::Linux;
        model.hold_key = HoldKey::RightControl;
        assert_eq!(
            view(&model).instruction,
            "Hald høgre Ctrl og sei \"Hei, dette er ei prøve\""
        );
        model.test = TestDictation::Listening;
        assert_eq!(
            view(&model).status.as_deref(),
            Some("Klar. Hald høgre Ctrl når du vil snakke.")
        );
    }

    #[test]
    fn in_nynorsk_a_take_inserted_is_sett_inn() {
        let mut model = nynorsk(ready());
        model.test = TestDictation::Heard {
            text: "Hei, dette er ei prøve.".into(),
        };
        let inserted = TestView::of(&model, &GRANTED, "Hei, dette er ei prøve. ");
        assert_eq!(
            inserted.status.as_deref(),
            Some("Sett inn. Hald tasten igjen for å prøve ein gong til.")
        );
    }

    #[test]
    fn in_nynorsk_every_stage_and_failure_is_worded_in_nynorsk() {
        let mut tests = vec![
            TestDictation::NotStarted,
            TestDictation::Loading,
            TestDictation::Listening,
            TestDictation::Recording,
            TestDictation::Transcribing,
            TestDictation::Heard {
                text: "Hei.".into(),
            },
            TestDictation::HeardNothing {
                microphone: "Shure MV7".into(),
            },
            TestDictation::Failed(TestFailure::NoMicrophone),
            TestDictation::Failed(TestFailure::TranscriptionFailed("whisper: -3".into())),
        ];
        for why in [
            MicrophoneProblem::NotConnected,
            MicrophoneProblem::PermissionDenied,
            MicrophoneProblem::Busy,
            MicrophoneProblem::UnsupportedFormat("24-bit".into()),
            MicrophoneProblem::System("-10851".into()),
        ] {
            tests.push(TestDictation::Failed(TestFailure::MicrophoneNotOpened {
                microphone: "Shure MV7".into(),
                why,
            }));
        }
        let mut waiting = nynorsk(ready());
        waiting.download = Download::NotStarted;
        let mut views = vec![
            TestView::of(&waiting, &GRANTED, ""),
            TestView::of(
                &waiting,
                &Permissions {
                    microphone: crate::model::Access::Denied,
                    ..GRANTED
                },
                "",
            ),
            TestView::of(
                &nynorsk(ready()),
                &Permissions {
                    microphone: crate::model::Access::Denied,
                    ..GRANTED
                },
                "",
            ),
        ];
        for (test, field) in tests
            .into_iter()
            .flat_map(|test| [(test.clone(), ""), (test, "Hei. ")])
        {
            let mut model = nynorsk(ready());
            model.test = test;
            views.push(TestView::of(&model, &GRANTED, field));
        }
        for view in views {
            let words = [
                Some(view.instruction.as_str()),
                view.waiting_for,
                view.status.as_deref(),
                view.problem.as_deref(),
                view.button.as_ref().map(|button| button.label),
            ];
            for text in words.into_iter().flatten() {
                skald_core::nynorsk_check::assert_nynorsk(text);
            }
        }
        skald_core::nynorsk_check::assert_nynorsk(field_placeholder(Language::Nynorsk));
    }

    #[test]
    fn in_nynorsk_a_microphone_that_would_not_open_is_named_in_the_sentence() {
        let mut model = nynorsk(ready());
        model.test = TestDictation::Failed(TestFailure::MicrophoneNotOpened {
            microphone: "Shure MV7".into(),
            why: MicrophoneProblem::UnsupportedFormat("24-bit".into()),
        });
        assert_eq!(
            view(&model).problem.as_deref(),
            Some("Kunne ikkje opne Shure MV7: lydformatet blir ikkje støtta (24-bit).")
        );
        model.test = TestDictation::Failed(TestFailure::TranscriptionFailed("whisper: -3".into()));
        assert_eq!(
            view(&model).problem.as_deref(),
            Some("Transkriberinga feila: whisper: -3")
        );
    }
}
