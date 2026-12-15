//! The model step's list: each model Skald offers with its size and a plain word for its speed and one for
//! how it hears, the chosen one marked (docs/design.md, First run; D-104).

use skald_core::config::Language;

use crate::download::Download;
use crate::format;
use crate::model::FirstRunModel;

/// One model as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRow {
    pub id: &'static str,
    pub name: &'static str,
    pub beta: bool,
    pub selected: bool,
    /// It can be chosen now: not while a download runs.
    pub enabled: bool,
    /// «3,1 GB · tar lengst tid · best på engelske lånord», with «lastet ned» after the size once it is here.
    pub line: String,
}

/// The models in the registry's order.
pub fn rows(model: &FirstRunModel) -> Vec<ModelRow> {
    let say = model.language;
    let chosen = model.model.id;
    let can_choose = model.can_choose_model();
    model
        .models
        .iter()
        .map(|option| {
            let selected = option.id == chosen;
            let here = if selected {
                model.download == Download::Ready
            } else {
                option.downloaded
            };
            let size = format::size(option.size);
            let downloaded = here.then(|| say.pick("lastet ned", "lasta ned"));
            let (speed, hearing) = traits(option.id, say);
            let line = [Some(size.as_str()), downloaded, speed, hearing]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");
            ModelRow {
                id: option.id,
                name: option.name,
                beta: option.beta,
                selected,
                enabled: can_choose,
                line,
            }
        })
        .collect()
}

/// Under the list while a download runs, since the other models cannot be chosen then.
pub fn locked_note(say: Language) -> &'static str {
    say.pick(
        "Avbryt nedlastingen for å velge en annen modell.",
        "Avbryt nedlastinga for å velje ein annan modell.",
    )
}

/// A plain word for how fast a model is and one for how well it hears, from Skald's own measurement of
/// all five on the same nynorsk set (docs/research/nordlyd.md, nb-whisper-quant.md, pianissimo.md). The
/// milliseconds per second of speech are an M4 Pro's graphics card's and hold for no other machine, so only
/// their order is said. No processor has been measured; the order is the one to expect there too, since
/// Pianissimo and Bokfink are the smallest models and NB-Whisper works through a whole 30-second window for
/// every take. The word for how
/// a model hears claims no more than Settings and the decisions do (D-95, D-97). Word errors depend on the
/// voice, not the machine, so they are said as words too: a number from one person's set would read as a
/// promise.
fn traits(id: &str, say: Language) -> (Option<&'static str>, Option<&'static str>) {
    match id {
        // 147 ms per second of speech; it writes English stems with Norwegian endings best (D-95).
        "nb-whisper-large" => (
            Some(say.pick("tar lengst tid", "tek lengst tid")),
            Some(say.pick("best på engelske lånord", "best på engelske lånord")),
        ),
        // 137 ms, and as many word errors as the file above, 12.8 % each (D-97).
        "nb-whisper-large-q5" => (
            Some(say.pick("tar lengst tid", "tek lengst tid")),
            Some(say.pick("hører like godt", "høyrer like godt")),
        ),
        // 29 ms, five times faster than NB-Whisper Large, with fewer word errors on the set (10.8 %).
        "nb-asr-bokfink" => (
            Some(say.pick("rask", "rask")),
            Some(say.pick("hører godt", "høyrer godt")),
        ),
        // 56 ms; 12.2 % word errors at about 1 m against 22.2 % for NB-Whisper Large (D-95).
        "nordlyd" => (
            Some(say.pick("rask", "rask")),
            Some(say.pick("best på avstand", "best på avstand")),
        ),
        // 18 ms, and 8.5 % word errors on the set (docs/research/pianissimo.md, D-115).
        "pianissimo" => (
            Some(say.pick("raskest", "raskast")),
            Some(say.pick("hører godt", "høyrer godt")),
        ),
        _ => (None, None),
    }
}

#[cfg(test)]
mod tests {
    use skald_models::Status;

    use super::*;
    use crate::model::ModelCard;

    fn model(id: &str, status: Status) -> FirstRunModel {
        FirstRunModel::new(
            ModelCard::of(skald_models::find(id).unwrap()).unwrap(),
            status,
        )
    }

    #[test]
    fn each_model_shows_its_size_its_speed_and_how_it_hears() {
        let rows = rows(&model("nb-whisper-large", Status::Missing));
        let lines: Vec<_> = rows
            .iter()
            .map(|row| (row.name, row.beta, row.selected, row.line.as_str()))
            .collect();
        assert_eq!(
            lines,
            [
                (
                    "NB-Whisper Large",
                    false,
                    true,
                    "3,1 GB · tar lengst tid · best på engelske lånord"
                ),
                (
                    "NB-Whisper Large Q5",
                    false,
                    false,
                    "1,1 GB · tar lengst tid · hører like godt"
                ),
                ("NB-ASR Bokfink", true, false, "0,85 GB · rask · hører godt"),
                (
                    "Nordlyd 1.7B",
                    true,
                    false,
                    "2,2 GB · rask · best på avstand"
                ),
                ("Pianissimo", true, false, "0,74 GB · raskest · hører godt"),
            ]
        );
        assert!(rows.iter().all(|row| row.enabled));
    }

    #[test]
    fn a_model_here_says_so_and_the_list_is_in_nynorsk_with_the_window() {
        let mut first = model("nb-asr-bokfink", Status::Ready);
        first.language = Language::Nynorsk;
        let rows = rows(&first);
        assert_eq!(rows[2].line, "0,85 GB · lasta ned · rask · høyrer godt");
        assert!(rows[2].selected);
        assert_eq!(
            rows[0].line,
            "3,1 GB · tek lengst tid · best på engelske lånord"
        );
        for row in &rows {
            skald_core::nynorsk_check::assert_nynorsk(&row.line);
        }
        skald_core::nynorsk_check::assert_nynorsk(locked_note(Language::Nynorsk));
    }

    #[test]
    fn no_row_can_be_chosen_while_the_chosen_model_downloads() {
        let mut first = model("nordlyd", Status::Missing);
        first.download.start(first.model.size);
        assert!(rows(&first).iter().all(|row| !row.enabled));
        first.download = Download::Ready;
        let rows = rows(&first);
        assert!(rows.iter().all(|row| row.enabled));
        assert_eq!(rows[3].line, "2,2 GB · lastet ned · rask · best på avstand");
    }
}
