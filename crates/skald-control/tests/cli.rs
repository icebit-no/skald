//! Every command as a person or an agent runs it: the JSON each prints, the same whether Skald runs or
//! not, the text a person reads, and the configuration file written directly while Skald is not running.

mod common;

use std::fs;

#[cfg(any(unix, windows))]
use common::running;
use common::{BUILT_IN, CONFIG, Folder, USB, commands_and_json, folder, skald, wav};
use serde_json::json;
use skald_core::Config;
use skald_core::paths::Paths;

fn args(words: &[String]) -> Vec<&str> {
    words.iter().map(String::as_str).collect()
}

#[test]
fn every_command_prints_its_json_while_skald_is_not_running() {
    let (folder, paths) = folder();
    for (words, expected) in commands_and_json(&folder) {
        let ran = skald(&paths, &args(&words));
        assert_eq!(ran.code, 0, "{words:?}: {ran:?}");
        assert_eq!(ran.json(), expected, "{words:?}");
        assert_eq!(ran.err, "", "{words:?}");
    }
}

#[cfg(any(unix, windows))]
#[test]
fn every_command_prints_the_same_json_through_the_running_skald() {
    let (folder, paths) = folder();
    let file_before = fs::read_to_string(paths.config_file()).unwrap();
    let (app, serving) = running(&paths);
    for (words, mut expected) in commands_and_json(&folder) {
        let ran = skald(&paths, &args(&words));
        assert_eq!(ran.code, 0, "{words:?}: {ran:?}");
        let mut printed = ran.json();
        assert_eq!(printed["running"], true, "{words:?}");
        printed["running"] = json!(false);
        // Only a running Skald has the model to count tokens with.
        if let Some(tokens) = printed.get_mut("tokens") {
            assert_eq!(tokens["limit"], 223, "{words:?}");
            *tokens = serde_json::Value::Null;
        }
        expected["running"] = json!(false);
        assert_eq!(printed, expected, "{words:?}");
    }
    assert_eq!(
        fs::read_to_string(paths.config_file()).unwrap(),
        file_before,
        "while Skald runs, the command line leaves the file to it"
    );
    assert_eq!(
        app.config.lock().unwrap().language,
        skald_core::config::Language::Nynorsk
    );
    serving.stop();
}

#[cfg(any(unix, windows))]
#[test]
fn the_running_skald_counts_the_tokens() {
    let (_folder, paths) = folder();
    let (_app, serving) = running(&paths);
    let printed = skald(&paths, &["vocab", "list", "--json"]).json();
    let prompt = "Vi merget pull-requesten i går. Skald, PostgreSQL.";
    assert_eq!(
        printed["tokens"],
        json!({"used": prompt.chars().count(), "limit": 223})
    );
    let ran = skald(&paths, &["vocab", "list"]);
    assert!(ran.out.ends_with("Tokens: 50 av 223\n"), "{}", ran.out);
    serving.stop();
}

#[test]
fn direct_writes_keep_the_keys_this_version_does_not_know() {
    let (folder, paths) = folder();
    for (words, _) in commands_and_json(&folder) {
        assert_eq!(skald(&paths, &args(&words)).code, 0, "{words:?}");
    }
    let written = fs::read_to_string(paths.config_file()).unwrap();
    let table: toml::Table = toml::from_str(&written).unwrap();
    assert_eq!(table["future_flag"].as_bool(), Some(true), "{written}");
    assert_eq!(
        table["vocabulary"]["weights"].as_array().unwrap().len(),
        2,
        "{written}"
    );
    assert_eq!(
        table["corrections"][0]["enabled"].as_bool(),
        Some(true),
        "{written}"
    );
    assert_eq!(
        table["overlay"]["position"].as_str(),
        Some("top"),
        "{written}"
    );
    // And what the commands changed is there.
    let config = Config::from_toml(&written).unwrap();
    assert_eq!(config.language, skald_core::config::Language::Nynorsk);
    assert_eq!(config.sound_set(), skald_core::config::SoundSet::Off);
    assert_eq!(config.microphones, [BUILT_IN, "Yeti", USB]);
    assert_eq!(config.pinned_microphone, None);
    assert_eq!(config.vocabulary.words, ["PostgreSQL", "merget"]);
    assert_eq!(config.corrections.rules[0].to, "merge");
}

#[test]
fn the_version_check_prints_oms_line_and_where_to_get_the_release() {
    let folder = Folder::new();
    let ran = skald(&folder.paths(), &["version", "check"]);
    assert_eq!(ran.code, 0, "{ran:?}");
    assert_eq!(
        ran.out,
        "Versjon 0.2.0 er ute. Last ned fra GitHub:\n\
         https://github.com/icebit-no/skald/releases/tag/v0.2.0\n"
    );
}

#[test]
fn a_change_without_a_file_writes_one() {
    let folder = Folder::new();
    let paths = Paths::in_one_folder(&folder.path.join("Skald"));
    let ran = skald(&paths, &["vocab", "add", "PostgreSQL"]);
    assert_eq!(ran.code, 0, "{ran:?}");
    assert_eq!(
        ran.out,
        "La til «PostgreSQL» sist i Kenningar.\nSkald kjører ikke. Endringen gjelder når Skald \
         starter.\n"
    );
    let config = Config::from_toml(&fs::read_to_string(paths.config_file()).unwrap()).unwrap();
    assert_eq!(config.vocabulary.words, ["PostgreSQL"]);
    assert_eq!(config.model, skald_core::config::DEFAULT_MODEL);
}

#[test]
fn reading_without_files_shows_the_defaults() {
    let folder = Folder::new();
    let paths = folder.paths();
    assert_eq!(skald(&paths, &["last"]).out, "Ingen tekster ennå.\n");
    assert_eq!(
        skald(&paths, &["fix", "list"]).out,
        "Ingen rettinger ennå.\n"
    );
    assert_eq!(
        skald(&paths, &["config", "get", "language"]).out,
        "bokmal\n"
    );
    assert!(!paths.config_file().exists(), "reading writes nothing");
}

#[test]
fn a_change_that_changes_nothing_leaves_the_file_as_it_is() {
    let (_folder, paths) = folder();
    let with_comment = format!("# Mine ord\n{CONFIG}");
    fs::write(paths.config_file(), &with_comment).unwrap();
    for words in [
        &["vocab", "add", "Skald"][..],
        &["fix", "add", "mercha", "merget"],
        &["config", "set", "language", "bokmål"],
        &["mic", "use", "--first"],
    ] {
        let ran = skald(&paths, words);
        assert_eq!(ran.code, 0, "{words:?}: {ran:?}");
    }
    assert_eq!(
        skald(&paths, &["vocab", "add", "Skald"]).out,
        "«Skald» står allerede i Kenningar.\n"
    );
    assert_eq!(
        skald(&paths, &["fix", "add", "mercha", "merget"]).out,
        "Rettingen «mercha» → «merget» finnes allerede.\n"
    );
    assert_eq!(
        fs::read_to_string(paths.config_file()).unwrap(),
        with_comment
    );
}

#[test]
fn a_theme_set_by_its_old_name_is_written_by_its_new_one() {
    let (_folder, paths) = folder();
    for (old, new) in [("kjedelig", "rund"), ("gjennomsiktig", "usynlig")] {
        let ran = skald(&paths, &["config", "set", "overlay_theme", old]);
        assert_eq!(ran.code, 0, "{old}: {ran:?}");
        let written = fs::read_to_string(paths.config_file()).unwrap();
        assert!(
            written.contains(&format!("overlay_theme = \"{new}\"")),
            "{written}"
        );
    }
}

#[test]
fn a_broken_file_is_reported_and_left_alone() {
    let (_folder, paths) = folder();
    let broken = "language = \"bokmal\"\nsounds = \"ja\"\n";
    fs::write(paths.config_file(), broken).unwrap();
    let ran = skald(&paths, &["vocab", "add", "merget", "--json"]);
    assert_eq!(ran.code, 1);
    let printed = ran.json();
    assert_eq!(printed["error"]["code"], "unreadable");
    let message = printed["error"]["message"].as_str().unwrap();
    assert!(message.starts_with("Kan ikke lese "), "{message}");
    assert!(message.contains("config.toml"), "{message}");
    assert!(message.contains("sounds"), "{message}");
    assert_eq!(fs::read_to_string(paths.config_file()).unwrap(), broken);
}

#[test]
fn commands_run_at_once_lose_no_change() {
    let (_folder, paths) = folder();
    let words: Vec<String> = (0..8).map(|n| format!("ord{n}")).collect();
    std::thread::scope(|scope| {
        for word in &words {
            let paths = &paths;
            scope.spawn(move || {
                let ran = skald(paths, &["vocab", "add", word]);
                assert_eq!(ran.code, 0, "{ran:?}");
            });
        }
    });
    let config = Config::from_toml(&fs::read_to_string(paths.config_file()).unwrap()).unwrap();
    for word in &words {
        assert!(config.vocabulary.words.contains(word), "{word}");
    }
}

#[test]
fn errors_say_what_is_wrong_in_bokmål() {
    let (_folder, paths) = folder();
    let cases: [(&[&str], u8, &str, &str); 13] = [
        (
            &["fix", "remove", "finnes ikke"],
            1,
            "not_found",
            "Fant ingen retting for «finnes ikke».",
        ),
        (
            &["vocab", "remove", "finnes"],
            1,
            "not_found",
            "«finnes» står ikke i Kenningar.",
        ),
        (
            &["config", "set", "language", "svensk"],
            1,
            "invalid",
            "«svensk» er ikke en verdi for language. Velg bokmal eller nynorsk.",
        ),
        (
            &["config", "set", "model", "x"],
            1,
            "not_found",
            "«model» endres ikke med «skald config». Talemodellen byttes med «skald model use».",
        ),
        (
            &["config", "get", "farge"],
            1,
            "not_found",
            "Kjenner ingen innstilling som heter «farge». Innstillingene er: hold_key, language, \
             overlay_theme, copy_to_clipboard, start_at_login, sound_set, history_size, \
             free_memory_after, check_for_new_versions, update_automatically.",
        ),
        (
            &["config", "set", "free_memory_after", "45"],
            1,
            "invalid",
            "«45» er ikke en verdi for free_memory_after. Velg 0, 15, 30, 60 eller 240.",
        ),
        (
            &["model", "free"],
            1,
            "not_running",
            "Skald kjører ikke, så ingen talemodell ligger i minnet.",
        ),
        (
            &["model", "load"],
            1,
            "not_running",
            "Skald kjører ikke, så ingen talemodell ligger i minnet.",
        ),
        (
            &["config", "set", "history_size", "7"],
            1,
            "invalid",
            "«7» er ikke en verdi for history_size. Velg 0, 3, 5 eller 10.",
        ),
        (
            &["mic", "use", "AirPods"],
            1,
            "not_found",
            "Kjenner ingen mikrofon som heter «AirPods». Koblet til nå: MacBook Pro-mikrofon, \
             Shure MV7.",
        ),
        (
            &["model", "use", "nb-asr-bokfink"],
            1,
            "invalid",
            "NB-ASR Bokfink er ikke lastet ned ennå.",
        ),
        (
            &["model", "use", "whisper-tiny"],
            1,
            "not_found",
            "Kjenner ingen talemodell som heter «whisper-tiny». Velg en av: nb-whisper-large, \
             nb-asr-bokfink.",
        ),
        (
            &["fix", "add", "mercha", " "],
            1,
            "invalid",
            "En retting trenger teksten ordene skal byttes med.",
        ),
    ];
    for (words, code, kind, message) in cases {
        let ran = skald(&paths, words);
        assert_eq!(ran.code, code, "{words:?}: {ran:?}");
        assert_eq!(ran.out, "", "{words:?}");
        assert_eq!(ran.err, format!("{message}\n"), "{words:?}");

        let mut with_json = words.to_vec();
        with_json.push("--json");
        let ran = skald(&paths, &with_json);
        assert_eq!(ran.code, code, "{words:?}");
        assert_eq!(
            ran.json(),
            json!({"error": {"code": kind, "message": message}}),
            "{words:?}"
        );
    }
}

#[test]
fn wrong_arguments_exit_with_two() {
    let (_folder, paths) = folder();
    let ran = skald(&paths, &["fix", "add", "mercha"]);
    assert_eq!(ran.code, 2);
    assert_eq!(
        ran.err,
        "Bruk: skald fix add <fra> <til>\nSe «skald help».\n"
    );
    let ran = skald(&paths, &["fix", "add", "mercha", "--json"]);
    assert_eq!(ran.code, 2);
    assert_eq!(ran.json()["error"]["code"], "usage");
}

#[test]
fn help_lists_every_command_and_setting() {
    let (_folder, paths) = folder();
    let ran = skald(&paths, &["help"]);
    assert_eq!(ran.code, 0);
    for line in [
        "Bruk: skald <kommando> [--json]",
        "  fix add <fra> <til>              Skriv <til> der modellen skriver <fra>",
        "  transcribe <fil.wav>             Skriv ut teksten i en lydfil, med rettingene brukt",
        "  bench <mappe> [valg]             Kjør et testsett gjennom konfigurasjonene og tell feilene",
        "  overlay_theme           runepinne, smidd-jern, rund, system eller usynlig",
        "  sound_set               off, system, runepinne, smidd-jern eller tromme",
        "  history_size            0, 3, 5 eller 10",
        "  free_memory_after       0, 15, 30, 60 eller 240",
        "  model free                       Frigjør minnet talemodellen bruker, til neste opptak",
        "  check_for_new_versions  true eller false",
        "  update_automatically    true eller false",
        "  history clear                    Tøm historikken",
    ] {
        assert!(
            ran.out.lines().any(|l| l == line),
            "{line:?} in:\n{}",
            ran.out
        );
    }
}

#[test]
fn a_file_to_transcribe_is_found_from_here() {
    let (folder, paths) = folder();
    let ran = skald(&paths, &["transcribe", "finnes-ikke.wav"]);
    assert_eq!(ran.code, 1);
    assert_eq!(ran.err, "Finner ikke lydfilen finnes-ikke.wav.\n");

    let ran = skald(&paths, &["transcribe", &wav(&folder, "opptak.wav")]);
    assert_eq!(ran.code, 0, "{ran:?}");
    assert_eq!(
        ran.out,
        "Vi merget pull-requesten.\nFør rettinger: Vi mercha pull-requesten.\n"
    );
    assert_eq!(
        ran.err,
        "Skald kjører ikke, så talemodellen lastes her. Det tar noen sekunder.\n"
    );
    let ran = skald(&paths, &["transcribe", &wav(&folder, "stille.wav")]);
    assert_eq!(ran.out, "Hørte ingenting: fant for lite tale.\n");
}

#[test]
fn a_person_reads_plain_bokmål() {
    let (_folder, paths) = folder();
    let ran = skald(&paths, &["fix", "list"]);
    assert_eq!(
        ran.out,
        "mercha → merget · brukt 2 ganger\nPost gres SQL → PostgreSQL · ikke brukt ennå\n"
    );
    let ran = skald(&paths, &["vocab"]);
    assert_eq!(
        ran.out,
        "Setning: Vi merget pull-requesten i går.\nOrd, det viktigste sist:\n  Skald\n  \
         PostgreSQL\nTokens: telles når Skald kjører, med talemodellen.\n"
    );
    let ran = skald(&paths, &["mic"]);
    assert_eq!(
        ran.out,
        "1. Shure MV7 · koblet til · brukes nå\n2. Yeti · ikke koblet til\n   MacBook \
         Pro-mikrofon · koblet til · ikke i rekkefølgen\n"
    );
    let ran = skald(&paths, &["model"]);
    assert_eq!(
        ran.out,
        "NB-Whisper Large (nb-whisper-large) · lastet ned · i bruk\nNB-ASR Bokfink \
         (nb-asr-bokfink) · beta · ikke lastet ned\n"
    );
    let ran = skald(&paths, &["config"]);
    assert_eq!(
        ran.out,
        "hold_key = right-command\nlanguage = bokmal\noverlay_theme = runepinne\n\
         copy_to_clipboard = false\nstart_at_login = false\nsound_set = system\nhistory_size = 5\n\
         free_memory_after = 60\n\
         check_for_new_versions = true\nupdate_automatically = true\n"
    );
    let ran = skald(&paths, &["last"]);
    assert_eq!(ran.out, "Vi merget pull-requesten.\n");
    let ran = skald(&paths, &["fix", "add", "mercha", "merge"]);
    assert_eq!(
        ran.out,
        "Skriver nå «merge» der modellen skriver «mercha» (før: «merget»).\nSkald kjører ikke. \
         Endringen gjelder når Skald starter.\n"
    );
    let ran = skald(&paths, &["mic", "use", USB]);
    assert_eq!(
        ran.out,
        "Bruker «Shure MV7» foran rekkefølgen så lenge den er koblet til.\nSkald kjører ikke. \
         Endringen gjelder når Skald starter.\n"
    );
}

#[test]
fn lowering_the_number_of_texts_drops_the_oldest_from_the_file_at_once() {
    let (_folder, paths) = folder();
    let ran = skald(&paths, &["config", "set", "history-size", "ingen"]);
    assert_eq!(ran.code, 0, "{ran:?}");
    assert_eq!(
        ran.out,
        "history_size er nå 0.\nSkald kjører ikke. Endringen gjelder når Skald starter.\n"
    );
    let state =
        skald_core::state::State::from_toml(&fs::read_to_string(paths.state_file()).unwrap())
            .unwrap();
    assert!(state.history.entries().is_empty(), "nothing kept on disk");
    assert_eq!(state.counts.get("mercha"), 2, "the counts stay");
    assert_eq!(skald(&paths, &["history"]).out, "Ingen tekster ennå.\n");
}

#[test]
fn a_history_edited_longer_than_the_number_kept_shows_as_many_as_kept() {
    let (_folder, paths) = folder();
    let config = fs::read_to_string(paths.config_file()).unwrap();
    fs::write(paths.config_file(), format!("history_size = 0\n{config}")).unwrap();
    assert_eq!(skald(&paths, &["last"]).out, "Ingen tekster ennå.\n");
    assert_eq!(
        skald(&paths, &["history", "--json"]).json()["texts"],
        json!([])
    );
}

#[test]
fn clearing_the_history_says_how_many_texts_went() {
    let (_folder, paths) = folder();
    assert_eq!(
        skald(&paths, &["history", "clear"]).out,
        "Tømte historikken: 2 tekster er borte.\n"
    );
    assert_eq!(
        skald(&paths, &["history", "clear"]).out,
        "Historikken var tom allerede.\n"
    );
    let state =
        skald_core::state::State::from_toml(&fs::read_to_string(paths.state_file()).unwrap())
            .unwrap();
    assert!(state.history.entries().is_empty());
    assert_eq!(state.counts.get("mercha"), 2, "the counts stay");
}

#[cfg(any(unix, windows))]
#[test]
fn start_stop_and_toggle_reach_the_running_skald_and_say_what_they_did() {
    use skald_control::TakeCommand::{Start, Stop, Toggle};

    let (_folder, paths) = folder();
    let (app, serving) = running(&paths);
    let started = skald(&paths, &["start", "--json"]);
    assert_eq!(started.code, 0, "{started:?}");
    assert_eq!(
        started.json(),
        json!({"running": true, "take": "hands_free", "changed": true, "transcription": null})
    );
    let again = skald(&paths, &["start"]);
    assert_eq!(again.code, 0, "{again:?}");
    assert_eq!(again.out, "Et håndfritt opptak går allerede.\n");
    let stopped = skald(&paths, &["stop"]);
    assert_eq!(stopped.code, 0, "{stopped:?}");
    assert_eq!(stopped.out, "Opptaket stoppet.\n");
    let nothing = skald(&paths, &["stop", "--json"]);
    assert_eq!(
        nothing.json(),
        json!({"running": true, "take": "none", "changed": false, "transcription": null})
    );
    assert_eq!(skald(&paths, &["stop"]).out, "Ingen opptak går.\n");
    assert_eq!(
        skald(&paths, &["toggle"]).out,
        "Håndfritt opptak startet.\n"
    );
    assert_eq!(
        skald(&paths, &["toggle", "--json"]).json(),
        json!({"running": true, "take": "none", "changed": true, "transcription": null})
    );
    let commands: Vec<_> = app.takes.lock().unwrap().iter().map(|(c, _)| *c).collect();
    assert_eq!(commands, [Start, Start, Stop, Stop, Stop, Toggle, Toggle]);
    serving.stop();
}

#[cfg(any(unix, windows))]
#[test]
fn the_model_leaves_the_running_skald_s_memory_and_comes_back() {
    use std::sync::atomic::Ordering;

    let (_folder, paths) = folder();
    let (app, serving) = running(&paths);
    let freed = skald(&paths, &["model", "free"]);
    assert_eq!(freed.code, 0, "{freed:?}");
    assert_eq!(
        freed.out,
        "NB-Whisper Large er tatt ut av minnet. Den lastes inn igjen ved neste opptak.\n"
    );
    assert!(!app.in_memory.load(Ordering::SeqCst));
    assert_eq!(
        skald(&paths, &["model", "load", "--json"]).json(),
        json!({"running": true, "id": "nb-whisper-large", "name": "NB-Whisper Large",
               "in_memory": true})
    );
    assert!(app.in_memory.load(Ordering::SeqCst));
    serving.stop();
}

#[cfg(any(unix, windows))]
#[test]
fn with_print_a_take_s_text_is_the_answer_with_the_corrections_applied() {
    use skald_control::TakeCommand::{Start, Stop};

    let (_folder, paths) = folder();
    let (app, serving) = running(&paths);
    let started = skald(&paths, &["start", "--print", "--json"]);
    assert_eq!(started.code, 0, "{started:?}");
    assert_eq!(
        started.json(),
        json!({"running": true, "take": "hands_free", "changed": true, "transcription": {
            "text": "Vi merget pull-requesten.", "model_text": "Vi mercha pull-requesten.",
            "corrections": [{"from": "mercha", "to": "merget"}], "heard_nothing": null}})
    );
    // The text alone, for a script.
    let stopped = skald(&paths, &["stop", "--print"]);
    assert_eq!(stopped.out, "Vi merget pull-requesten.\n");
    // Nothing to stop, so no text.
    let nothing = skald(&paths, &["stop", "--print"]);
    assert_eq!(nothing.code, 0, "{nothing:?}");
    assert_eq!(nothing.out, "Ingen opptak går.\n");
    assert_eq!(
        *app.takes.lock().unwrap(),
        [(Start, true), (Stop, true), (Stop, true)]
    );

    let misused = skald(&paths, &["last", "--print"]);
    assert_eq!(misused.code, 2, "{misused:?}");
    assert_eq!(
        misused.err,
        "--print hører til «skald start», «skald stop» og «skald toggle».\nSe «skald help».\n"
    );
    serving.stop();
}

#[test]
fn without_a_running_skald_there_is_no_take_to_start_or_stop() {
    let (_folder, paths) = folder();
    for command in ["start", "stop", "toggle"] {
        let ran = skald(&paths, &[command, "--json"]);
        assert_eq!(ran.code, 1, "{command}: {ran:?}");
        assert_eq!(ran.json()["error"]["code"], "not_running", "{command}");
    }
    let ran = skald(&paths, &["start"]);
    assert_eq!(
        ran.err,
        "Skald kjører ikke. «skald start», «skald stop» og «skald toggle» virker bare mens Skald kjører.\n"
    );
}
