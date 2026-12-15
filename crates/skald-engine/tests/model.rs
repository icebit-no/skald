//! Tests with the real models and clips. They are ignored by default, since CI has neither; run them with
//!
//! ```sh
//! SKALD_TEST_WHISPER=~/models/nb-whisper-large/ggml-model.bin \
//! SKALD_TEST_VAD=~/models/silero-vad-v6.2-F32.gguf \
//! SKALD_TEST_BOKFINK=~/models/nb-asr-bokfink02-BF16.gguf \
//! SKALD_TEST_NORDLYD=~/models/nordlyd-asr-qwen17b-dec26preview-Q8_0.gguf \
//! SKALD_TEST_PIANISSIMO=~/models/pianissimo-no-Q8_0.gguf \
//! SKALD_TEST_CLIPS=~/skald-clips SKALD_TEST_TAKES=~/skald-takes \
//!     cargo test -p skald-engine -- --ignored
//! ```
//!
//! The model files are those of docs/research/engine-check.md («What was run»), Bokfink's GGUF that of
//! docs/research/bokfink-gguf.md, BF16 or Q8_0, Nordlyd's that of docs/research/nordlyd.md, and Pianissimo's
//! Klang's own Q8_0 of docs/research/pianissimo.md. The clips
//! come from
//! `research/clips/fetch.py --out $SKALD_TEST_CLIPS`, the takes from
//! `research/engine-check/make_clips.py vocab --out $SKALD_TEST_TAKES` and
//! `make_clips.py silence --out $SKALD_TEST_TAKES --fleurs $SKALD_TEST_CLIPS`.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use skald_core::config::Language;
use skald_core::silence::Silence;
use skald_core::silence_gate::{Decision, Reason};
use skald_core::vocabulary::{CountTokens, Form, Prompt, Vocabulary};
use skald_engine::{Decoding, Engine, PROMPT_TOKENS, TakeOptions, Transcriber};

fn env_path(name: &str) -> PathBuf {
    let value = std::env::var_os(name)
        .unwrap_or_else(|| panic!("{name} is not set; see the top of tests/model.rs"));
    PathBuf::from(value)
}

/// Keeps one test on the GPU at a time.
fn gpu() -> MutexGuard<'static, ()> {
    static GPU: Mutex<()> = Mutex::new(());
    GPU.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The engine for one test, loaded fresh and dropped at its end: ggml's Metal backend aborts at exit while
/// a model is still loaded.
fn engine() -> (MutexGuard<'static, ()>, Engine) {
    let guard = gpu();
    let engine = Engine::load(&env_path("SKALD_TEST_WHISPER"), &env_path("SKALD_TEST_VAD"))
        .expect("load the models");
    (guard, engine)
}

fn read_wav(path: &Path) -> Vec<f32> {
    let mut reader = hound::WavReader::open(path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    let spec = reader.spec();
    assert_eq!((spec.channels, spec.sample_rate), (1, 16_000), "{path:?}");
    let scale = (1i64 << (spec.bits_per_sample - 1)) as f32;
    reader
        .samples::<i32>()
        .map(|sample| sample.unwrap() as f32 / scale)
        .collect()
}

fn reference(wav: &Path) -> String {
    std::fs::read_to_string(wav.with_extension("txt"))
        .unwrap()
        .trim()
        .to_owned()
}

/// The loudest level reading as skald-audio's meter takes it: the RMS of each 60 ms, in dBFS.
fn loudest_dbfs(samples: &[f32]) -> f32 {
    samples
        .chunks(960)
        .map(|chunk| {
            let mean =
                chunk.iter().map(|&s| f64::from(s).powi(2)).sum::<f64>() / chunk.len() as f64;
            ((10.0 * mean.log10()) as f32).max(-100.0)
        })
        .fold(-100.0, f32::max)
}

fn wavs(dir: &Path, prefix: &str) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{dir:?}: {e}"))
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "wav")
                && path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with(prefix))
        })
        .collect();
    found.sort();
    assert!(!found.is_empty(), "no {prefix}*.wav in {dir:?}");
    found
}

fn research_prompt(name: &str) -> Prompt {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../research/engine-check/prompts")
        .join(name);
    let sentence = std::fs::read_to_string(path).unwrap().trim().to_owned();
    let mut vocabulary = Vocabulary::default();
    vocabulary.sentence = sentence;
    vocabulary.prompt()
}

fn options(prompt: &Prompt) -> TakeOptions<'_> {
    TakeOptions {
        language: Language::Bokmal,
        prompt,
        decoding: Decoding::Greedy,
    }
}

/// Lower-case words with the punctuation around them left out, as docs/research/engine-check.md scores
/// them: hyphens and decimal points stay.
fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|word| {
            word.trim_matches(|c: char| ".,!?;:«»\"“”()[]".contains(c))
                .to_lowercase()
        })
        .filter(|word| !word.is_empty())
        .collect()
}

fn word_error_rate(reference: &str, text: &str) -> f64 {
    let (reference, text) = (words(reference), words(text));
    let mut row: Vec<usize> = (0..=text.len()).collect();
    for (i, r) in reference.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, t) in text.iter().enumerate() {
            let substitution = diagonal + usize::from(r != t);
            diagonal = row[j + 1];
            row[j + 1] = substitution.min(row[j] + 1).min(row[j + 1] + 1);
        }
    }
    row[text.len()] as f64 / reference.len() as f64
}

#[test]
#[ignore = "needs the models; see the top of the file"]
fn a_model_takes_memory_while_it_is_loaded_and_gives_it_back() {
    let _guard = gpu();
    let path = env_path("SKALD_TEST_WHISPER");
    let size = std::fs::metadata(&path).unwrap().len();
    let read = || skald_engine::memory().expect("this system tells its memory");
    let say = |when: &str, memory: &skald_core::memory::Memory| {
        eprintln!(
            "{when}: {} · {} %, others {}, free {}",
            memory.of_total(),
            memory.percent(),
            skald_core::memory::gigabytes(memory.others),
            skald_core::memory::gigabytes(memory.free())
        );
    };
    let before = read();
    say("before", &before);
    let transcriber = Transcriber::load(&path).expect("load the model");
    let loaded = read();
    say("loaded", &loaded);
    drop(transcriber);
    let after = read();
    say("dropped", &after);
    // The weights are the most of it; what a take adds beside them differs from card to card.
    assert!(loaded.skald - before.skald >= size / 10 * 9, "{size}");
    assert!(loaded.skald - after.skald >= size / 10 * 9, "{size}");
    // The system may count it as someone else's for a moment before it is free.
    let dropped = std::time::Instant::now();
    while read().free() < loaded.free() + size / 2 {
        assert!(dropped.elapsed().as_secs() < 5, "still not free");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    eprintln!("free after {:.2?}", dropped.elapsed());
    let started = std::time::Instant::now();
    drop(Transcriber::load(&path).expect("load the model again"));
    eprintln!("loaded again in {:.2?}", started.elapsed());
}

#[test]
#[ignore = "needs the models; see the top of the file"]
fn runs_on_metal_and_writes_the_engine_check_text() {
    let (_gpu, mut engine) = engine();
    if cfg!(target_os = "macos") {
        assert!(engine.transcriber().device().starts_with("MTL"));
    }
    // The whole clip, as docs/research/engine-check.md transcribed it (section 5).
    let samples = read_wav(&env_path("SKALD_TEST_CLIPS").join("fleurs-nb-1994.wav"));
    let empty = Vocabulary::default().prompt();
    let transcript = engine
        .transcriber_mut()
        .transcribe(&samples, &options(&empty))
        .unwrap();
    assert_eq!(
        transcript.text,
        "Hvis du allerede kan et romansk språk, vil det være lettere for deg å lære portugisisk."
    );
    assert!(transcript.complete);
    assert_eq!(transcript.prompt.tokens, 0);
}

#[test]
#[ignore = "needs the models; see the top of the file"]
fn counts_prompt_tokens_as_the_engine_check() {
    let (_gpu, engine) = engine();
    // docs/research/engine-check.md, section 2.
    assert_eq!(research_prompt("ordskatt.txt").tokens(&engine), 67);
    assert_eq!(research_prompt("ordskatt-long.txt").tokens(&engine), 213);
    assert_eq!(engine.count_tokens(""), 0);
    assert_eq!(
        engine.count_tokens("  Skald "),
        engine.count_tokens("Skald")
    );

    let tokenizer = engine.tokenizer();
    let sentence = "Vi merget pull-requesten i går.";
    let counted = std::thread::spawn({
        let tokenizer = tokenizer.clone();
        move || tokenizer.count(sentence)
    });
    assert_eq!(counted.join().unwrap(), Some(engine.count_tokens(sentence)));
    drop(engine);
    assert_eq!(tokenizer.count(sentence), None, "the model is freed");
}

#[test]
#[ignore = "needs the models; see the top of the file"]
fn a_prompt_over_the_budget_loses_its_front() {
    let (_gpu, mut engine) = engine();
    let mut vocabulary = Vocabulary::default();
    vocabulary.sentence = "Jeg har merget pull-requesten og deployet releasen.".into();
    for n in 0..120 {
        vocabulary.add_word(&format!("Verktøy{n}"));
    }
    vocabulary.add_word("PostgreSQL");
    let prompt = vocabulary.prompt();
    assert!(prompt.tokens(&engine) > PROMPT_TOKENS);

    let samples = read_wav(&env_path("SKALD_TEST_TAKES").join("vocab-01.wav"));
    let transcript = engine
        .transcriber_mut()
        .transcribe(&samples, &options(&prompt))
        .unwrap();
    assert!(transcript.prompt.tokens <= PROMPT_TOKENS);
    assert!(
        transcript.prompt.dropped > 1,
        "the sentence and the first words go"
    );
    assert!(transcript.prompt.text.ends_with("PostgreSQL."));
}

#[test]
#[ignore = "needs the models; see the top of the file"]
fn takes_without_speech_heard_nothing_and_skip_the_model() {
    let (_gpu, mut engine) = engine();
    let empty = Vocabulary::default().prompt();
    for wav in wavs(&env_path("SKALD_TEST_TAKES"), "silent-") {
        let samples = read_wav(&wav);
        let take = engine
            .take(
                &samples,
                loudest_dbfs(&samples),
                &options(&empty),
                &Silence::default(),
            )
            .unwrap();
        assert!(
            matches!(
                take.decision,
                Decision::HeardNothing(Reason::BelowSpeechLevel | Reason::TooLittleSpeech)
            ),
            "{wav:?}: {take:?}"
        );
        assert_eq!(take.transcript, None, "{wav:?}");
    }
}

#[test]
#[ignore = "needs the models; see the top of the file"]
fn takes_with_speech_are_inserted() {
    let (_gpu, mut engine) = engine();
    let empty = Vocabulary::default().prompt();
    let mut takes = wavs(&env_path("SKALD_TEST_CLIPS"), "fleurs-nb-");
    takes.extend(wavs(&env_path("SKALD_TEST_TAKES"), "word-"));
    for wav in takes {
        let samples = read_wav(&wav);
        let take = engine
            .take(
                &samples,
                loudest_dbfs(&samples),
                &options(&empty),
                &Silence::default(),
            )
            .unwrap();
        // A lone «Ja.» too: its 444 ms of speech is more than a known phrase may hold.
        assert_eq!(take.decision, Decision::Insert, "{wav:?}: {take:?}");
        assert!(take.transcript.is_some(), "{wav:?}");
        assert!(take.speech.duration().as_millis() >= 380, "{wav:?}");
    }
}

/// Cutting the silence around the speech costs no more than a word or two over the 20 clips
/// (`TRIM_MARGIN` has the survey).
#[test]
#[ignore = "needs the models; see the top of the file"]
fn cutting_the_silence_around_the_speech_keeps_the_words() {
    let (_gpu, mut engine) = engine();
    let empty = Vocabulary::default().prompt();
    let (mut whole_errors, mut trimmed_errors, mut reference_words) = (0.0, 0.0, 0);
    for wav in wavs(&env_path("SKALD_TEST_CLIPS"), "fleurs-nb-") {
        let samples = read_wav(&wav);
        let reference = reference(&wav);
        let n = words(&reference).len();
        let whole = engine
            .transcriber_mut()
            .transcribe(&samples, &options(&empty))
            .unwrap();
        let take = engine
            .take(
                &samples,
                loudest_dbfs(&samples),
                &options(&empty),
                &Silence::default(),
            )
            .unwrap();
        let trimmed = take.transcript.unwrap();
        whole_errors += word_error_rate(&reference, &whole.text) * n as f64;
        trimmed_errors += word_error_rate(&reference, &trimmed.text) * n as f64;
        reference_words += n;
    }
    eprintln!(
        "word errors over {reference_words} words: whole {whole_errors}, trimmed {trimmed_errors}"
    );
    assert!(trimmed_errors <= whole_errors + 2.0);
}

/// The take that broke with a full ordskatt carried into every window: 61 % word errors in stock
/// transcribe.cpp 0.5.1, 10.5 % in whisper.cpp (docs/research/engine-check.md, section 2).
#[test]
#[ignore = "needs the models; see the top of the file"]
fn a_long_take_keeps_its_text_with_a_full_ordskatt() {
    let (_gpu, mut engine) = engine();
    let wav = env_path("SKALD_TEST_TAKES").join("vocab-long.wav");
    let samples = read_wav(&wav);
    for name in ["ordskatt.txt", "ordskatt-long.txt"] {
        let prompt = research_prompt(name);
        let transcript = engine
            .transcriber_mut()
            .transcribe(&samples, &options(&prompt))
            .unwrap();
        let rate = word_error_rate(&reference(&wav), &transcript.text);
        eprintln!(
            "{name}: {:.1} % word errors\n{}",
            rate * 100.0,
            transcript.text
        );
        assert!(rate < 0.2, "{name}: {:.1} % word errors", rate * 100.0);
    }
}

/// Bokfink writes the standard its language prefix names, the clip's text as docs/research/bokfink-gguf.md
/// has it from transcribe.cpp, and is sent nothing for a Kenningar with a sentence and no words.
#[test]
#[ignore = "needs the models; see the top of the file"]
fn bokfink_writes_bokmal_or_nynorsk_as_asked() {
    writes_bokmal_or_nynorsk_as_asked("SKALD_TEST_BOKFINK", QWEN_TEXTS);
}

/// Nordlyd takes Bokfink's prefixes and writes the same text for this clip (docs/research/nordlyd.md).
#[test]
#[ignore = "needs the models; see the top of the file"]
fn nordlyd_writes_bokmal_or_nynorsk_as_asked() {
    writes_bokmal_or_nynorsk_as_asked("SKALD_TEST_NORDLYD", QWEN_TEXTS);
}

/// Pianissimo is told the standard by its language prompt's row, and writes the more conservative nynorsk
/// form, «Om» for «Viss» (docs/research/pianissimo.md).
#[test]
#[ignore = "needs the models; see the top of the file"]
fn pianissimo_writes_bokmal_or_nynorsk_as_asked() {
    writes_bokmal_or_nynorsk_as_asked(
        "SKALD_TEST_PIANISSIMO",
        [
            "Hvis du allerede kan et romansk språk, vil det være lettere for deg å lære portugisisk.",
            "Om du allereie kan eit romansk språk, vil det vere lettare for deg å lære portugisisk.",
        ],
    );
}

/// What Bokfink and Nordlyd write for FLEURS clip 1994, in bokmål and in nynorsk.
const QWEN_TEXTS: [&str; 2] = [
    "Hvis du allerede kan et romansk språk, vil det være lettere for deg å lære portugisisk.",
    "Viss du allereie kan eit romansk språk, vil det vera lettare for deg å læra portugisisk.",
];

/// A model of a family that takes terms, Bokfink, Nordlyd or Pianissimo, in the file the environment
/// variable `model` names.
fn terms_model(model: &str) -> (MutexGuard<'static, ()>, Transcriber) {
    let guard = gpu();
    let transcriber =
        Transcriber::load(&env_path(model)).unwrap_or_else(|e| panic!("load {model}: {e}"));
    (guard, transcriber)
}

fn writes_bokmal_or_nynorsk_as_asked(model: &str, [bokmal, nynorsk]: [&str; 2]) {
    let (_gpu, mut transcriber) = terms_model(model);
    let samples = read_wav(&env_path("SKALD_TEST_CLIPS").join("fleurs-nb-1994.wav"));
    let mut vocabulary = Vocabulary::default();
    vocabulary.sentence = "Vi merget pull-requesten i går.".into();
    let prompt = vocabulary.prompt();
    for (language, text) in [(Language::Bokmal, bokmal), (Language::Nynorsk, nynorsk)] {
        let options = TakeOptions {
            language,
            prompt: &prompt,
            decoding: Decoding::Greedy,
        };
        let transcript = transcriber.transcribe(&samples, &options).unwrap();
        assert_eq!(transcript.text, text);
        assert!(transcript.complete);
        assert_eq!(
            (transcript.prompt.text.as_str(), transcript.prompt.dropped),
            ("", 0)
        );
    }
}

/// Kenningar's words reach Bokfink as terms, the most important first, without the sentence: the keyword
/// of docs/research/bokfink-gguf.md turns «mosauer» into «mosasaurer» in clip 1970, as in NbAiLab's own
/// script.
#[test]
#[ignore = "needs the models; see the top of the file"]
fn bokfink_is_given_the_words_as_terms_the_most_important_first() {
    is_given_the_words_as_terms_the_most_important_first("SKALD_TEST_BOKFINK");
}

/// Nordlyd gets the words as Bokfink does, and the same keyword turns its «mosaurer» into «mosasaurer»
/// (docs/research/nordlyd.md).
#[test]
#[ignore = "needs the models; see the top of the file"]
fn nordlyd_is_given_the_words_as_terms_the_most_important_first() {
    is_given_the_words_as_terms_the_most_important_first("SKALD_TEST_NORDLYD");
}

/// Pianissimo gets the words as terms its decoder is drawn towards, counted in words, since transcribe.cpp
/// gives no token count for a Parakeet model. They change nothing in this clip: its «mosaurer» stays.
#[test]
#[ignore = "needs the models; see the top of the file"]
fn pianissimo_is_given_the_words_as_terms_counted_in_words() {
    let (_gpu, mut transcriber) = terms_model("SKALD_TEST_PIANISSIMO");
    assert_eq!(transcriber.form(), Form::Terms);
    let samples = read_wav(&env_path("SKALD_TEST_CLIPS").join("fleurs-nb-1970.wav"));
    let mut vocabulary = Vocabulary::default();
    vocabulary.sentence = "Vi merget pull-requesten i går.".into();
    for word in ["Tromsø", "Ola Nordmann", "mosasaurer"] {
        vocabulary.add_word(word);
    }
    let prompt = vocabulary.prompt();
    let transcript = transcriber.transcribe(&samples, &options(&prompt)).unwrap();
    assert_eq!(transcript.prompt.text, "mosasaurer Ola Nordmann Tromsø");
    assert_eq!(transcript.prompt.dropped, 0);
    assert_eq!(transcript.prompt.tokens, 4);
    assert!(
        transcript.text.contains("Kostholdet"),
        "{}",
        transcript.text
    );
}

fn is_given_the_words_as_terms_the_most_important_first(model: &str) {
    let (_gpu, mut transcriber) = terms_model(model);
    assert_eq!(transcriber.form(), Form::Terms);
    let samples = read_wav(&env_path("SKALD_TEST_CLIPS").join("fleurs-nb-1970.wav"));
    let mut vocabulary = Vocabulary::default();
    vocabulary.sentence = "Vi merget pull-requesten i går.".into();
    for word in ["Tromsø", "Ola Nordmann", "mosasaurer"] {
        vocabulary.add_word(word);
    }
    let prompt = vocabulary.prompt();
    let transcript = transcriber.transcribe(&samples, &options(&prompt)).unwrap();
    assert_eq!(transcript.prompt.text, "mosasaurer Ola Nordmann Tromsø");
    assert_eq!(transcript.prompt.dropped, 0);
    assert_eq!(
        transcript.prompt.tokens,
        transcriber.count_tokens("mosasaurer Ola Nordmann Tromsø")
    );
    assert!(
        words(&transcript.text).contains(&"mosasaurer".to_owned()),
        "{}",
        transcript.text
    );
    // Counted as the system message holds it, with no space before it.
    assert_eq!(
        transcriber.count_tokens("mosasaurer"),
        transcriber.tokenizer().count(" mosasaurer").unwrap()
    );
}

/// What Bokfink writes for digital silence, given the whole take with no gate before it: nothing in bokmål,
/// and in nynorsk a known phrase or, given words, one of them. The gate takes each for silence.
#[test]
#[ignore = "needs the models; see the top of the file"]
fn bokfinks_texts_for_silence_are_silence_to_the_gate() {
    texts_for_silence_are_silence_to_the_gate("SKALD_TEST_BOKFINK");
}

/// Nordlyd wrote nothing for digital silence in either standard (docs/research/nordlyd.md); whatever it
/// writes, the gate takes for silence.
#[test]
#[ignore = "needs the models; see the top of the file"]
fn nordlyds_texts_for_silence_are_silence_to_the_gate() {
    texts_for_silence_are_silence_to_the_gate("SKALD_TEST_NORDLYD");
}

/// Pianissimo wrote nothing for digital silence in either standard (docs/research/pianissimo.md).
#[test]
#[ignore = "needs the models; see the top of the file"]
fn pianissimos_texts_for_silence_are_silence_to_the_gate() {
    texts_for_silence_are_silence_to_the_gate("SKALD_TEST_PIANISSIMO");
}

fn texts_for_silence_are_silence_to_the_gate(model: &str) {
    let (_gpu, mut transcriber) = terms_model(model);
    let silence = vec![0.0; 5 * 16_000];
    let little = std::time::Duration::from_millis(300);
    let mut vocabulary = Vocabulary::default();
    for words in [&[][..], &["Tromsø", "PostgreSQL", "Skald"][..]] {
        vocabulary.words = words.iter().map(|word| word.to_string()).collect();
        let prompt = vocabulary.prompt();
        for language in [Language::Bokmal, Language::Nynorsk] {
            let options = TakeOptions {
                language,
                prompt: &prompt,
                decoding: Decoding::Greedy,
            };
            let text = transcriber.transcribe(&silence, &options).unwrap().text;
            eprintln!("{model}, {language:?}, {} words: «{text}»", words.len());
            if language == Language::Bokmal {
                assert_eq!(text, "");
            }
            assert!(
                skald_core::silence_gate::check_text(
                    &text,
                    little,
                    &Silence::default(),
                    prompt.in_form(Form::Terms).parts()
                )
                .is_err(),
                "{language:?}: «{text}»"
            );
        }
    }
}

#[test]
fn word_error_rate_counts_edits_over_reference_words() {
    assert_eq!(word_error_rate("Vi vet ikke.", "vi vet ikke"), 0.0);
    assert_eq!(
        word_error_rate("Vi vet ikke helt", "Du vet det ikke helt"),
        0.5
    );
    assert_eq!(
        words("«Hei», sa han: 2,4 GHz."),
        ["hei", "sa", "han", "2,4", "ghz"]
    );
}
