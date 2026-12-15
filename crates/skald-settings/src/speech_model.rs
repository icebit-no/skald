//! Talemodell's «Modell»: NB-Whisper Large in two files, NB-ASR Bokfink, Nordlyd 1.7B and Pianissimo, each with its size
//! and what of it is downloaded, and the badge that says whether the graphics card or the processor does the work
//! (docs/design.md, Settings; D-83, D-91).

use skald_core::config::Language;
use skald_models::{Availability, MODELS, Status};

use crate::action::{Action, Change};
use crate::model::{Compute, ModelState, SettingsModel};
use crate::words;

/// «Modell» in Talemodell: the models to choose between, and what the loaded one computes on.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeechModels {
    pub rows: Vec<ModelRow>,
    pub compute: ComputeBadge,
}

impl SpeechModels {
    pub fn of(model: &SettingsModel) -> Self {
        Self {
            rows: rows(model),
            compute: ComputeBadge::of(model),
        }
    }

    /// Choosing a model by its row: a model downloaded and checked becomes the one in use, and one that
    /// is not is wanted, so its row offers the download that switches to it.
    pub fn choose(&self, index: usize) -> Option<Action> {
        let row = self.rows.get(index)?;
        if !row.selectable || row.selected {
            return None;
        }
        Some(if row.ready {
            Action::Change(Change::Model(row.id.clone()))
        } else {
            Action::WantModel(row.id.clone())
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelRow {
    pub id: String,
    pub name: String,
    pub beta: bool,
    pub selected: bool,
    /// It can be chosen: a model downloaded and checked switches at once, as `skald model use` does, and
    /// one that is not offers its download.
    pub selectable: bool,
    /// Downloaded and checked, so choosing it switches to it at once.
    pub ready: bool,
    /// Listed greyed, until its maker opens it to everyone.
    pub greyed: bool,
    pub status: String,
    /// From 0 to 1 while a download runs.
    pub progress: Option<f32>,
    pub button: Option<ModelButton>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelButton {
    Download,
    /// The download of a model chosen while it was missing, which Skald switches to once it is checked.
    DownloadAndUse,
    Resume,
    /// A file of the right size is there but was never checked.
    Check,
    Stop,
}

impl ModelButton {
    pub fn label(self, say: Language) -> &'static str {
        match self {
            Self::Download => say.pick("Last ned", "Last ned"),
            Self::DownloadAndUse => say.pick("Last ned og bruk", "Last ned og bruk"),
            Self::Resume => say.pick("Fortsett", "Hald fram"),
            Self::Check => say.pick("Sjekk filen", "Sjekk fila"),
            Self::Stop => say.pick("Stopp", "Stopp"),
        }
    }

    pub fn action(self, model_id: &str) -> Action {
        match self {
            Self::Download | Self::DownloadAndUse | Self::Resume | Self::Check => {
                Action::DownloadModel(model_id.to_owned())
            }
            Self::Stop => Action::StopDownload(model_id.to_owned()),
        }
    }
}

/// The badge at the end of «Modell»'s heading that says what the loaded model computes on, as information
/// the user never sets (D-83). The graphics card is good news, so it reads as such: «Akselerert av
/// skjermkortet» with a tick (D-91). The processor and a model not loaded yet are said quietly. Which
/// interface drives the card, Metal or Vulkan, is in Om ([`engine_line`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComputeBadge {
    pub text: String,
    /// The graphics card does the work, so the badge carries a tick in the colour of what is done.
    pub on_gpu: bool,
    /// Under the list, on Windows and Linux when the processor does the work: a driver for the card makes
    /// it faster.
    pub hint: Option<String>,
}

impl ComputeBadge {
    pub fn of(model: &SettingsModel) -> Self {
        Self::on(model, cfg!(target_os = "macos"))
    }

    /// The badge on a Mac, where the card is always there through Metal, or on a PC.
    fn on(model: &SettingsModel, mac: bool) -> Self {
        let say = model.config.language;
        let (text, on_gpu) = match model.compute {
            Some(Compute::Metal | Compute::Vulkan) => (
                say.pick("Akselerert av skjermkortet", "Akselerert av skjermkortet"),
                true,
            ),
            Some(Compute::Cpu) => (say.pick("Bruker prosessoren", "Brukar prosessoren"), false),
            None => (say.pick("Ikke lastet ennå", "Ikkje lasta enno"), false),
        };
        let hint = (model.compute == Some(Compute::Cpu) && !mac).then(|| {
            say.pick(
                "Med en Vulkan-driver for skjermkortet går det raskere.",
                "Med ein Vulkan-drivar for skjermkortet går det raskare.",
            )
            .to_owned()
        });
        Self {
            text: text.to_owned(),
            on_gpu,
            hint,
        }
    }
}

/// What the loaded model computes on, named for Om under «Motoren», where the engine is: the interface that
/// drives the card, or the processor; `None` before a model has loaded (D-91).
pub fn engine_line(model: &SettingsModel) -> Option<String> {
    let say = model.config.language;
    Some(match model.compute? {
        Compute::Metal => "Akselerert av skjermkortet gjennom Metal.".to_owned(),
        Compute::Vulkan => "Akselerert av skjermkortet gjennom Vulkan.".to_owned(),
        Compute::Cpu => say
            .pick("Bruker prosessoren.", "Brukar prosessoren.")
            .to_owned(),
    })
}

fn rows(model: &SettingsModel) -> Vec<ModelRow> {
    let chosen = model.config.model.as_str();
    let say = model.config.language;
    let wanted = model
        .wanted_model
        .as_deref()
        .filter(|wanted| *wanted != chosen);
    let loading = model.loading_model.as_deref();
    let mut rows: Vec<ModelRow> = MODELS
        .iter()
        .map(|entry| {
            let selected = entry.id == chosen;
            let base = ModelRow {
                id: entry.id.to_owned(),
                name: entry.name.to_owned(),
                beta: entry.beta,
                selected,
                selectable: false,
                ready: false,
                greyed: false,
                status: String::new(),
                progress: None,
                button: None,
            };
            match &entry.availability {
                Availability::NotOpen => ModelRow {
                    status: say
                        .pick("Ikke åpnet for alle ennå", "Ikkje opna for alle enno")
                        .to_owned(),
                    greyed: true,
                    ..base
                },
                Availability::Download(file) => {
                    let state = model
                        .models
                        .get(entry.id)
                        .copied()
                        .unwrap_or(ModelState::OnDisk(Status::Missing));
                    let row = downloadable(
                        base,
                        state,
                        file.size,
                        Some(entry.id) == wanted,
                        fact(entry.id, say),
                        say,
                    );
                    if selected && Some(entry.id) == loading && row.ready {
                        ModelRow {
                            status: say.pick("Lastes inn …", "Blir lasta inn …").to_owned(),
                            ..row
                        }
                    } else {
                        row
                    }
                }
            }
        })
        .collect();
    if MODELS.iter().all(|entry| entry.id != chosen) {
        rows.push(ModelRow {
            id: chosen.to_owned(),
            name: chosen.to_owned(),
            beta: false,
            selected: true,
            selectable: false,
            ready: false,
            greyed: false,
            status: say
                .pick(
                    "Ukjent modell, fra en nyere Skald",
                    "Ukjend modell, frå ein nyare Skald",
                )
                .to_owned(),
            progress: None,
            button: None,
        });
    }
    rows
}

/// What sets a model apart from the others in the list, after its size and whether it is here.
fn fact(id: &str, say: Language) -> Option<&'static str> {
    match id {
        // The same word errors as the default's file on the nynorsk set, with a peak footprint of 1.72 GB
        // against 3.84 GB (docs/research/nb-whisper-quant.md, D-97); its size says the rest.
        "nb-whisper-large-q5" => Some(say.pick("under halve minnet", "under halve minnet")),
        // Four to five times faster than NB-Whisper Large in M3's measurements (D-73).
        "nb-asr-bokfink" => Some(say.pick("rask", "rask")),
        // 12.2 % word errors at about 1 m, against 22.2 % for NB-Whisper Large and 19.0 % for Bokfink
        // (docs/research/nordlyd.md, D-95).
        "nordlyd" => Some(say.pick("best på avstand", "best på avstand")),
        // The smallest file and the fewest milliseconds per second of speech of the five
        // (docs/research/pianissimo.md, D-115).
        "pianissimo" => Some(say.pick("raskest og minst", "raskast og minst")),
        _ => None,
    }
}

/// A model Skald can download, by what of it is here: one quiet line that starts with its size and ends with
/// its `fact`, as «0,85 GB · lastet ned · rask», or what is under way. «Last ned» beside a missing model
/// says it is not here. A `wanted` model was chosen while it was missing, so its row offers the download that
/// switches to it, and says so while it runs.
fn downloadable(
    row: ModelRow,
    state: ModelState,
    size: u64,
    wanted: bool,
    fact: Option<&str>,
    say: Language,
) -> ModelRow {
    let total = words::size(size);
    let line = |here: Option<&str>| {
        [Some(total.as_str()), here, fact]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let (status, button, progress) = match state {
        ModelState::OnDisk(Status::Ready) => {
            (line(Some(say.pick("lastet ned", "lasta ned"))), None, None)
        }
        ModelState::OnDisk(Status::Missing | Status::Other { .. }) if wanted => (
            say.pick(
                format!("Må lastes ned først · {total}"),
                format!("Må lastast ned først · {total}"),
            ),
            Some(ModelButton::DownloadAndUse),
            None,
        ),
        ModelState::OnDisk(Status::Missing) => (line(None), Some(ModelButton::Download), None),
        ModelState::OnDisk(Status::Partial { received }) => {
            let part = words::part_of(received, size);
            (
                say.pick(format!("Stoppet ved {part}"), format!("Stoppa ved {part}")),
                Some(ModelButton::Resume),
                None,
            )
        }
        ModelState::OnDisk(Status::Unchecked) => (
            say.pick(
                "Filen er her, men ikke sjekket",
                "Fila er her, men ikkje sjekka",
            )
            .to_owned(),
            Some(ModelButton::Check),
            None,
        ),
        ModelState::OnDisk(Status::Other { .. }) => (
            say.pick(
                format!("En annen fil ligger her · {total}"),
                format!("Ei anna fil ligg her · {total}"),
            ),
            Some(ModelButton::Download),
            None,
        ),
        ModelState::Downloading { received } if received >= size => (
            say.pick("Sjekker filen …", "Sjekkar fila …").to_owned(),
            Some(ModelButton::Stop),
            Some(1.0),
        ),
        ModelState::Downloading { received } => {
            let part = words::part_of(received, size);
            let status = if wanted {
                say.pick(
                    format!("Laster ned {part} · brukes når den er klar"),
                    format!("Lastar ned {part} · blir brukt når han er klar"),
                )
            } else {
                say.pick(format!("Laster ned {part}"), format!("Lastar ned {part}"))
            };
            (
                status,
                Some(ModelButton::Stop),
                Some(received as f32 / size.max(1) as f32),
            )
        }
    };
    let ready = state == ModelState::OnDisk(Status::Ready);
    ModelRow {
        selectable: true,
        ready,
        status,
        button,
        progress,
        ..row
    }
}

#[cfg(test)]
mod tests {
    use skald_core::Config;

    use super::*;

    fn model(edit: impl FnOnce(&mut Config)) -> SettingsModel {
        let mut config = Config::default();
        edit(&mut config);
        SettingsModel {
            config,
            ..SettingsModel::default()
        }
    }

    #[test]
    fn the_badge_says_the_card_does_the_work_and_names_no_interface() {
        let badge = |compute, mac| {
            ComputeBadge::on(
                &SettingsModel {
                    compute,
                    ..SettingsModel::default()
                },
                mac,
            )
        };
        for (compute, mac) in [(Compute::Metal, true), (Compute::Vulkan, false)] {
            assert_eq!(
                badge(Some(compute), mac),
                ComputeBadge {
                    text: "Akselerert av skjermkortet".to_owned(),
                    on_gpu: true,
                    hint: None,
                }
            );
        }
        assert_eq!(
            badge(Some(Compute::Cpu), false),
            ComputeBadge {
                text: "Bruker prosessoren".to_owned(),
                on_gpu: false,
                hint: Some("Med en Vulkan-driver for skjermkortet går det raskere.".to_owned()),
            }
        );
        assert_eq!(
            badge(Some(Compute::Cpu), true).hint,
            None,
            "a Mac has no Vulkan driver to install"
        );
        let none = badge(None, false);
        assert!(!none.on_gpu && none.hint.is_none(), "{none:?}");
        assert_eq!(none.text, "Ikke lastet ennå");
    }

    #[test]
    fn om_names_the_interface_that_drives_the_card() {
        let line = |compute| {
            engine_line(&SettingsModel {
                compute,
                ..SettingsModel::default()
            })
        };
        assert_eq!(
            line(Some(Compute::Metal)).as_deref(),
            Some("Akselerert av skjermkortet gjennom Metal.")
        );
        assert_eq!(
            line(Some(Compute::Vulkan)).as_deref(),
            Some("Akselerert av skjermkortet gjennom Vulkan.")
        );
        assert_eq!(
            line(Some(Compute::Cpu)).as_deref(),
            Some("Bruker prosessoren.")
        );
        assert_eq!(line(None), None);
    }

    #[test]
    fn the_badge_follows_the_skriftsprak() {
        let nynorsk = |compute| {
            let settings = SettingsModel {
                compute,
                ..model(|config| config.language = Language::Nynorsk)
            };
            (ComputeBadge::on(&settings, false), engine_line(&settings))
        };
        let (badge, _) = nynorsk(None);
        assert_eq!(badge.text, "Ikkje lasta enno");
        let (badge, line) = nynorsk(Some(Compute::Cpu));
        assert_eq!(badge.text, "Brukar prosessoren");
        assert_eq!(
            badge.hint.as_deref(),
            Some("Med ein Vulkan-drivar for skjermkortet går det raskare.")
        );
        assert_eq!(line.as_deref(), Some("Brukar prosessoren."));
        for compute in [
            None,
            Some(Compute::Metal),
            Some(Compute::Vulkan),
            Some(Compute::Cpu),
        ] {
            let (badge, line) = nynorsk(compute);
            for text in [Some(badge.text), badge.hint, line].into_iter().flatten() {
                skald_core::nynorsk_check::assert_nynorsk(&text);
            }
        }
    }

    #[test]
    fn each_model_shows_what_is_downloaded() {
        let mut settings = model(|_| {});
        let status = |settings: &SettingsModel| SpeechModels::of(settings).rows;

        let rows = status(&settings);
        let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "NB-Whisper Large",
                "NB-Whisper Large Q5",
                "NB-ASR Bokfink",
                "Nordlyd 1.7B",
                "Pianissimo"
            ]
        );
        assert_eq!(rows[0].status, "3,1 GB");
        assert_eq!(rows[0].button, Some(ModelButton::Download));
        assert!(rows[0].selected && !rows[0].ready);
        assert!(!rows[1].beta && rows[1].selectable && !rows[1].greyed);
        assert_eq!(rows[1].status, "1,1 GB · under halve minnet");
        assert_eq!(rows[1].button, Some(ModelButton::Download));
        assert!(rows[2].beta && rows[2].selectable && !rows[2].greyed);
        assert_eq!(rows[2].status, "0,85 GB · rask");
        assert_eq!(rows[2].button, Some(ModelButton::Download));
        assert!(rows[3].beta && rows[3].selectable && !rows[3].greyed);
        assert_eq!(rows[3].status, "2,2 GB · best på avstand");
        assert_eq!(rows[3].button, Some(ModelButton::Download));
        assert!(rows[4].beta && rows[4].selectable && !rows[4].greyed);
        assert_eq!(rows[4].status, "0,74 GB · raskest og minst");
        assert_eq!(rows[4].button, Some(ModelButton::Download));

        settings.models.insert(
            "nb-whisper-large".into(),
            ModelState::Downloading {
                received: 1_200_000_000,
            },
        );
        let row = &status(&settings)[0];
        assert_eq!(row.status, "Laster ned 1,2 av 3,1 GB");
        assert_eq!(row.button, Some(ModelButton::Stop));
        assert!(row.progress.unwrap() > 0.38 && row.progress.unwrap() < 0.39);
        assert_eq!(
            row.button.unwrap().action(&row.id),
            Action::StopDownload("nb-whisper-large".into())
        );

        settings.models.insert(
            "nb-whisper-large".into(),
            ModelState::Downloading {
                received: 3_095_033_483,
            },
        );
        assert_eq!(status(&settings)[0].status, "Sjekker filen …");

        settings.models.insert(
            "nb-whisper-large".into(),
            ModelState::OnDisk(Status::Partial {
                received: 1_200_000_000,
            }),
        );
        let row = &status(&settings)[0];
        assert_eq!(row.status, "Stoppet ved 1,2 av 3,1 GB");
        assert_eq!(
            row.button.unwrap().action(&row.id),
            Action::DownloadModel("nb-whisper-large".into())
        );

        settings
            .models
            .insert("nb-whisper-large".into(), ModelState::OnDisk(Status::Ready));
        let row = &status(&settings)[0];
        assert_eq!(row.status, "3,1 GB · lastet ned");
        assert!(row.ready && row.button.is_none());
        settings.models.insert(
            "nb-whisper-large-q5".into(),
            ModelState::OnDisk(Status::Ready),
        );
        assert_eq!(
            status(&settings)[1].status,
            "1,1 GB · lastet ned · under halve minnet"
        );
        settings
            .models
            .insert("nb-asr-bokfink".into(), ModelState::OnDisk(Status::Ready));
        assert_eq!(status(&settings)[2].status, "0,85 GB · lastet ned · rask");
        settings
            .models
            .insert("nordlyd".into(), ModelState::OnDisk(Status::Ready));
        assert_eq!(
            status(&settings)[3].status,
            "2,2 GB · lastet ned · best på avstand"
        );
        settings
            .models
            .insert("pianissimo".into(), ModelState::OnDisk(Status::Ready));
        assert_eq!(
            status(&settings)[4].status,
            "0,74 GB · lastet ned · raskest og minst"
        );
    }

    #[test]
    fn a_downloaded_model_is_chosen_at_once_and_a_missing_one_is_wanted() {
        let mut settings = model(|config| config.model = "nb-asr-bokfink".into());
        assert_eq!(
            SpeechModels::of(&settings).choose(0),
            Some(Action::WantModel("nb-whisper-large".into()))
        );
        settings
            .models
            .insert("nb-whisper-large".into(), ModelState::OnDisk(Status::Ready));
        let models = SpeechModels::of(&settings);
        assert_eq!(
            models.choose(0),
            Some(Action::Change(Change::Model("nb-whisper-large".into())))
        );
        assert_eq!(
            models.choose(1),
            Some(Action::WantModel("nb-whisper-large-q5".into()))
        );
        assert_eq!(models.choose(2), None, "chosen already");
        assert_eq!(models.choose(3), Some(Action::WantModel("nordlyd".into())));
        settings
            .models
            .insert("nordlyd".into(), ModelState::OnDisk(Status::Ready));
        settings.models.insert(
            "nb-whisper-large-q5".into(),
            ModelState::OnDisk(Status::Ready),
        );
        let models = SpeechModels::of(&settings);
        assert_eq!(
            models.choose(3),
            Some(Action::Change(Change::Model("nordlyd".into())))
        );
        assert_eq!(
            models.choose(1),
            Some(Action::Change(Change::Model("nb-whisper-large-q5".into())))
        );

        settings.config.model = "nb-whisper-large".into();
        assert_eq!(
            SpeechModels::of(&settings).choose(0),
            None,
            "chosen already"
        );
    }

    #[test]
    fn a_wanted_model_offers_the_download_that_switches_to_it() {
        let mut settings = model(|_| {});
        settings
            .models
            .insert("nb-whisper-large".into(), ModelState::OnDisk(Status::Ready));
        settings.wanted_model = Some("nb-asr-bokfink".into());
        let bokfink = |settings: &SettingsModel| SpeechModels::of(settings).rows[2].clone();

        let row = bokfink(&settings);
        assert_eq!(row.status, "Må lastes ned først · 0,85 GB");
        assert_eq!(row.button, Some(ModelButton::DownloadAndUse));
        assert_eq!(
            row.button.unwrap().label(Language::Bokmal),
            "Last ned og bruk"
        );
        assert_eq!(
            row.button.unwrap().action(&row.id),
            Action::DownloadModel("nb-asr-bokfink".into())
        );
        assert!(
            !row.selected,
            "the model in use stays chosen until the switch"
        );

        settings.models.insert(
            "nb-asr-bokfink".into(),
            ModelState::Downloading {
                received: 430_000_000,
            },
        );
        let row = bokfink(&settings);
        assert_eq!(
            row.status,
            "Laster ned 0,43 av 0,85 GB · brukes når den er klar"
        );
        assert_eq!(row.button, Some(ModelButton::Stop));

        settings.models.insert(
            "nb-asr-bokfink".into(),
            ModelState::OnDisk(Status::Partial {
                received: 430_000_000,
            }),
        );
        assert_eq!(bokfink(&settings).button, Some(ModelButton::Resume));

        settings.wanted_model = None;
        settings.models.insert(
            "nb-asr-bokfink".into(),
            ModelState::Downloading {
                received: 430_000_000,
            },
        );
        assert_eq!(bokfink(&settings).status, "Laster ned 0,43 av 0,85 GB");
    }

    #[test]
    fn the_chosen_model_says_it_loads_until_it_is_ready() {
        let mut settings = model(|config| config.model = "nb-asr-bokfink".into());
        settings
            .models
            .insert("nb-asr-bokfink".into(), ModelState::OnDisk(Status::Ready));
        settings.loading_model = Some("nb-asr-bokfink".into());
        let rows = SpeechModels::of(&settings).rows;
        assert!(rows[2].selected);
        assert_eq!(rows[2].status, "Lastes inn …");
        settings.loading_model = None;
        assert_eq!(
            SpeechModels::of(&settings).rows[2].status,
            "0,85 GB · lastet ned · rask"
        );
    }

    #[test]
    fn a_model_from_a_newer_skald_is_listed_as_chosen() {
        let rows = SpeechModels::of(&model(|config| config.model = "nordlyd-large".into())).rows;
        let last = rows.last().unwrap();
        assert_eq!(last.id, "nordlyd-large");
        assert!(last.selected && !last.selectable);
    }

    /// Every text of the model list in `say`, for the given settings.
    fn texts(model: &SettingsModel, say: Language) -> Vec<String> {
        let mut texts = Vec::new();
        for row in SpeechModels::of(model).rows {
            texts.push(row.status.clone());
            texts.extend(row.button.map(|button| button.label(say).to_owned()));
        }
        texts
    }

    #[test]
    fn in_nynorsk_every_text_of_the_model_list_is_nynorsk() {
        let size = skald_models::find("nb-whisper-large")
            .and_then(|model| model.file())
            .map(|file| file.size)
            .unwrap();
        for state in [
            ModelState::OnDisk(Status::Missing),
            ModelState::OnDisk(Status::Partial { received: size / 3 }),
            ModelState::OnDisk(Status::Unchecked),
            ModelState::OnDisk(Status::Other { size: 1 }),
            ModelState::OnDisk(Status::Ready),
            ModelState::Downloading { received: size / 2 },
            ModelState::Downloading { received: size },
        ] {
            let mut settings = model(|config| config.language = Language::Nynorsk);
            settings.models.insert("nb-whisper-large".to_owned(), state);
            for text in texts(&settings, Language::Nynorsk) {
                skald_core::nynorsk_check::assert_nynorsk(&text);
            }
        }
        let mut bokfink = model(|config| {
            config.language = Language::Nynorsk;
            config.model = "nb-asr-bokfink".into();
        });
        bokfink
            .models
            .insert("nb-asr-bokfink".into(), ModelState::OnDisk(Status::Ready));
        bokfink.loading_model = Some("nb-asr-bokfink".into());
        bokfink.wanted_model = Some("nb-whisper-large".into());
        for state in [
            ModelState::OnDisk(Status::Missing),
            ModelState::Downloading { received: 10 },
        ] {
            bokfink.models.insert("nb-whisper-large".into(), state);
            for text in texts(&bokfink, Language::Nynorsk) {
                skald_core::nynorsk_check::assert_nynorsk(&text);
            }
        }
        let unknown_model = model(|config| {
            config.language = Language::Nynorsk;
            config.model = "nordlys-large".into();
        });
        for text in texts(&unknown_model, Language::Nynorsk) {
            skald_core::nynorsk_check::assert_nynorsk(&text);
        }
    }

    #[test]
    fn in_nynorsk_the_parts_are_set_into_nynorsk_sentences() {
        let mut settings = model(|config| config.language = Language::Nynorsk);
        settings.models.insert(
            "nb-whisper-large".to_owned(),
            ModelState::OnDisk(Status::Partial {
                received: 1_200_000_000,
            }),
        );
        let whisper = &SpeechModels::of(&settings).rows[0];
        assert_eq!(whisper.status, "Stoppa ved 1,2 av 3,1 GB");
        assert_eq!(
            whisper.button.map(|button| button.label(Language::Nynorsk)),
            Some("Hald fram")
        );
    }
}
