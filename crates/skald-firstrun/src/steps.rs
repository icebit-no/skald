//! The steps of docs/design.md, First run: which are shown, which is done, where the window opens, and how
//! the user moves between them.

use skald_core::config::Language;

use crate::download::Download;
use crate::format;
use crate::model::{FirstRunModel, Permissions, TestDictation};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Skriftspråk and start at login, only for a user who has never run Skald (D-104).
    Welcome,
    Model,
    Permissions,
    Test,
}

impl Step {
    /// The steps the window shows, in order: the welcome first where the model asks for it.
    pub fn shown(model: &FirstRunModel) -> Vec<Step> {
        let welcome = model.welcome.is_some().then_some(Step::Welcome);
        welcome
            .into_iter()
            .chain([Step::Model, Step::Permissions, Step::Test])
            .collect()
    }

    pub fn label(self, say: Language) -> &'static str {
        match self {
            Step::Welcome => say.pick("Velkommen", "Velkomen"),
            Step::Model => say.pick("Talemodell", "Talemodell"),
            Step::Permissions => say.pick("Tilganger", "Tilgangar"),
            Step::Test => say.pick("Prøv", "Prøv"),
        }
    }

    /// Its place among the steps shown, from 1.
    pub fn number(self, model: &FirstRunModel) -> usize {
        Step::shown(model)
            .iter()
            .position(|step| *step == self)
            .map_or(0, |index| index + 1)
    }

    pub fn is_done(self, model: &FirstRunModel, permissions: &Permissions) -> bool {
        match self {
            Step::Welcome => model.welcome.is_none_or(|welcome| welcome.done),
            Step::Model => model.download == Download::Ready,
            Step::Permissions => permissions.granted(model.platform),
            Step::Test => matches!(model.test, TestDictation::Heard { .. }),
        }
    }

    /// The first step shown that is not done yet; the test when the others are.
    pub fn first_open(model: &FirstRunModel, permissions: &Permissions) -> Step {
        Step::shown(model)
            .into_iter()
            .filter(|step| *step != Step::Test)
            .find(|step| !step.is_done(model, permissions))
            .unwrap_or(Step::Test)
    }

    pub fn next(self, model: &FirstRunModel) -> Option<Step> {
        let shown = Step::shown(model);
        let at = shown.iter().position(|step| *step == self)?;
        shown.get(at + 1).copied()
    }

    pub fn previous(self, model: &FirstRunModel) -> Option<Step> {
        let shown = Step::shown(model);
        let at = shown.iter().position(|step| *step == self)?;
        at.checked_sub(1)
            .and_then(|before| shown.get(before).copied())
    }
}

/// The line under the window's welcome, which counts the steps shown.
pub fn intro(model: &FirstRunModel) -> &'static str {
    let say = model.language;
    if model.welcome.is_some() {
        say.pick(
            "Fire steg, så er Skald klar: velg skriftspråk, last ned talemodellen, gi tilgang og prøv.",
            "Fire steg, så er Skald klar: vel skriftspråk, last ned talemodellen, gi tilgang og prøv.",
        )
    } else {
        say.pick(
            "Tre steg, så er Skald klar: last ned talemodellen, gi tilgang og prøv.",
            "Tre steg, så er Skald klar: last ned talemodellen, gi tilgang og prøv.",
        )
    }
}

/// How a screen reader names a step in the band: «Steg 2 av 4: Talemodell», the same in nynorsk.
pub fn spoken(step: Step, model: &FirstRunModel) -> String {
    format!(
        "Steg {} av {}: {}",
        step.number(model),
        Step::shown(model).len(),
        step.label(model.language)
    )
}

/// The buttons along the bottom of a step. The user may go on while the model downloads, so the
/// permissions can be granted meanwhile, and from the welcome step at any time. The last step ends with «Ferdig» once the test heard something
/// and «Hopp over» before; either waits until Skald can take dictation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Footer {
    pub back: bool,
    pub next: bool,
    /// On the last step only.
    pub finish: Option<Finish>,
    /// The download's progress while another step shows, so it is not forgotten.
    pub download_note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finish {
    pub label: &'static str,
    pub primary: bool,
    pub enabled: bool,
}

impl Footer {
    /// In the model's language.
    pub fn of(step: Step, model: &FirstRunModel, permissions: &Permissions) -> Self {
        let say = model.language;
        let download_note = match (&model.download, step) {
            (_, Step::Model) => None,
            (Download::Starting { .. } | Download::Running { .. }, _) => {
                let percent = format::percent(model.download.received(), model.model.size);
                Some(say.pick(
                    format!("Laster ned modellen · {percent}"),
                    format!("Lastar ned modellen · {percent}"),
                ))
            }
            (Download::Failed { .. }, _) => Some(
                say.pick(
                    "Nedlastingen stoppet med en feil.",
                    "Nedlastinga stoppa med ein feil.",
                )
                .to_owned(),
            ),
            _ => None,
        };
        let tested = Step::Test.is_done(model, permissions);
        Footer {
            back: step.previous(model).is_some(),
            next: step.next(model).is_some(),
            finish: (step == Step::Test).then(|| Finish {
                label: if tested {
                    say.pick("Ferdig", "Ferdig")
                } else {
                    say.pick("Hopp over", "Hopp over")
                },
                primary: tested,
                enabled: model.ready(permissions),
            }),
            download_note,
        }
    }
}

#[cfg(test)]
mod tests {
    use skald_models::Status;

    use super::*;
    use crate::download::Throughput;
    use crate::model::{Access, ModelCard, Platform};
    use crate::welcome::Welcome;

    const GRANTED: Permissions = Permissions {
        microphone: Access::Granted,
        accessibility: Access::Granted,
    };
    const ACCESSIBILITY_MISSING: Permissions = Permissions {
        microphone: Access::Granted,
        accessibility: Access::NotAsked,
    };

    fn model(status: Status) -> FirstRunModel {
        let card = ModelCard::of(skald_models::find("nb-whisper-large").unwrap()).unwrap();
        let mut model = FirstRunModel::new(card, status);
        model.platform = Platform::MacOs;
        model
    }

    #[test]
    fn the_window_opens_on_the_first_step_not_done() {
        assert_eq!(
            Step::first_open(&model(Status::Missing), &GRANTED),
            Step::Model
        );
        assert_eq!(
            Step::first_open(&model(Status::Ready), &ACCESSIBILITY_MISSING),
            Step::Permissions
        );
        assert_eq!(
            Step::first_open(&model(Status::Ready), &GRANTED),
            Step::Test
        );
    }

    #[test]
    fn the_steps_are_numbered_and_named_in_order() {
        let model = model(Status::Missing);
        let labels: Vec<_> = Step::shown(&model)
            .iter()
            .map(|step| (step.number(&model), step.label(Language::Bokmal)))
            .collect();
        assert_eq!(labels, [(1, "Talemodell"), (2, "Tilganger"), (3, "Prøv")]);
        let nynorsk: Vec<_> = Step::shown(&model)
            .iter()
            .map(|step| step.label(Language::Nynorsk))
            .collect();
        assert_eq!(nynorsk, ["Talemodell", "Tilgangar", "Prøv"]);
        assert_eq!(Step::Model.next(&model), Some(Step::Permissions));
        assert_eq!(Step::Test.next(&model), None);
        assert_eq!(Step::Model.previous(&model), None);
        assert_eq!(spoken(Step::Permissions, &model), "Steg 2 av 3: Tilganger");
        assert!(intro(&model).starts_with("Tre steg"));
    }

    #[test]
    fn a_user_who_never_ran_skald_is_welcomed_first() {
        let mut model = model(Status::Missing);
        model.welcome = Some(Welcome::default());
        assert_eq!(
            Step::shown(&model),
            [Step::Welcome, Step::Model, Step::Permissions, Step::Test]
        );
        assert_eq!(Step::first_open(&model, &GRANTED), Step::Welcome);
        assert_eq!(Step::Welcome.next(&model), Some(Step::Model));
        assert_eq!(Step::Model.previous(&model), Some(Step::Welcome));
        assert_eq!(Step::Welcome.previous(&model), None);
        assert_eq!(spoken(Step::Model, &model), "Steg 2 av 4: Talemodell");
        assert_eq!(Step::Welcome.label(Language::Nynorsk), "Velkomen");
        assert!(intro(&model).starts_with("Fire steg"));
        model.language = Language::Nynorsk;
        skald_core::nynorsk_check::assert_nynorsk(intro(&model));
        let footer = Footer::of(Step::Welcome, &model, &GRANTED);
        assert!(!footer.back && footer.next);

        model.welcome = Some(Welcome {
            done: true,
            ..Welcome::default()
        });
        assert!(Step::Welcome.is_done(&model, &GRANTED));
        assert_eq!(Step::first_open(&model, &GRANTED), Step::Model);
        model.download = Download::Ready;
        assert_eq!(Step::first_open(&model, &GRANTED), Step::Test);
    }

    #[test]
    fn without_the_welcome_its_step_counts_as_done() {
        let model = model(Status::Missing);
        assert!(Step::Welcome.is_done(&model, &GRANTED));
        assert_eq!(Step::Welcome.number(&model), 0, "not shown");
    }

    #[test]
    fn the_test_step_is_done_once_skald_heard_something() {
        let mut model = model(Status::Ready);
        assert!(!Step::Test.is_done(&model, &GRANTED));
        model.test = TestDictation::HeardNothing {
            microphone: "Shure MV7".into(),
        };
        assert!(!Step::Test.is_done(&model, &GRANTED));
        model.test = TestDictation::Heard {
            text: "Hei.".into(),
        };
        assert!(Step::Test.is_done(&model, &GRANTED));
    }

    #[test]
    fn the_test_can_be_skipped_once_skald_can_take_dictation() {
        let mut model = model(Status::Partial { received: 5 });
        let finish = |model: &FirstRunModel, permissions| {
            Footer::of(Step::Test, model, permissions).finish.unwrap()
        };
        assert_eq!(
            finish(&model, &GRANTED),
            Finish {
                label: "Hopp over",
                primary: false,
                enabled: false
            }
        );
        model.download = Download::Ready;
        assert!(finish(&model, &GRANTED).enabled);
        assert!(!finish(&model, &ACCESSIBILITY_MISSING).enabled);

        model.test = TestDictation::Heard {
            text: "Hei.".into(),
        };
        assert_eq!(
            finish(&model, &GRANTED),
            Finish {
                label: "Ferdig",
                primary: true,
                enabled: true
            }
        );
        assert_eq!(Footer::of(Step::Permissions, &model, &GRANTED).finish, None);
    }

    #[test]
    fn a_running_download_is_named_on_the_other_steps() {
        let mut model = model(Status::Missing);
        model.download = Download::Running {
            received: model.model.size / 4,
            throughput: Throughput::default(),
            retry: None,
            stopping: false,
        };
        let footer = Footer::of(Step::Permissions, &model, &ACCESSIBILITY_MISSING);
        assert_eq!(
            footer.download_note.as_deref(),
            Some("Laster ned modellen · 25 %")
        );
        assert!(footer.back && footer.next);
        assert_eq!(
            Footer::of(Step::Model, &model, &ACCESSIBILITY_MISSING).download_note,
            None
        );

        model.language = Language::Nynorsk;
        let footer = Footer::of(Step::Permissions, &model, &ACCESSIBILITY_MISSING);
        assert_eq!(
            footer.download_note.as_deref(),
            Some("Lastar ned modellen · 25 %")
        );
        model.download = Download::Failed {
            received: 0,
            error: crate::download::DownloadError::NoConnection,
        };
        let footer = Footer::of(Step::Test, &model, &ACCESSIBILITY_MISSING);
        assert_eq!(
            footer.download_note.as_deref(),
            Some("Nedlastinga stoppa med ein feil.")
        );
    }
}
