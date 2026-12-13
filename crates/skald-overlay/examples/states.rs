//! Every state of the overlay in every theme, one after the other, with sample levels and text:
//!
//! ```sh
//! cargo run -p skald-overlay --example states
//! cargo run -p skald-overlay --example states -- --theme system --still
//! cargo run -p skald-overlay --example states -- --hold-key right-control
//! cargo run -p skald-overlay --example states -- --nynorsk
//! ```
//!
//! `--theme runepinne|smidd-jern|rund|system` shows one theme only, `--still` shows reduced motion,
//! `--hold-key right-command|right-control` the hint for that key, and `--nynorsk` the words in nynorsk.
//! On Linux, System takes Omarchy's current theme from `~/.local/state/omarchy/current` as the app does,
//! and follows a change of theme while it runs; give `HOME` another folder to try another theme. The frame
//! rate is printed while the pill shows. Ctrl-C ends it.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::{ActivationPolicy, App, AsyncApp, QuitMode};
use skald_core::config::{HoldKey, Language, OverlayTheme};
use skald_core::omarchy::{self, Watch};
use skald_core::paths::Env;
use skald_overlay::{Motion, Overlay};

const LONG_TEXT: &str = "Kan du sende meg notatene fra møtet i går, så ser jeg på dem før lunsj.";
const SHORT_TEXT: &str = "Hei, dette er en prøve.";
const BUILT_IN: &str = "MacBook Pro-mikrofon";
const PLUGGED_IN: &str = "Shure MV7";

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let still = arguments.iter().any(|argument| argument == "--still");
    let nynorsk = arguments.iter().any(|argument| argument == "--nynorsk");
    let themes: Vec<OverlayTheme> =
        match arguments.iter().position(|argument| argument == "--theme") {
            Some(at) => vec![OverlayTheme::from(
                arguments.get(at + 1).cloned().unwrap_or_default(),
            )],
            None => vec![
                OverlayTheme::Runepinne,
                OverlayTheme::SmiddJern,
                OverlayTheme::Rund,
                OverlayTheme::System,
            ],
        };
    let hold_key = arguments
        .iter()
        .position(|argument| argument == "--hold-key")
        .and_then(|at| arguments.get(at + 1))
        .map(|name| HoldKey::from(name.clone()));

    let application = gpui_kit::application().with_quit_mode(QuitMode::Explicit);
    application.run(move |cx: &mut App| {
        // No Dock icon and no menu bar, as Skald itself runs.
        cx.set_activation_policy(ActivationPolicy::Accessory);
        let overlay = Rc::new(RefCell::new(Overlay::new(&themes[0], cx)));
        if still {
            overlay.borrow_mut().set_motion(Some(Motion::Reduced), cx);
        }
        if let Some(key) = &hold_key {
            overlay.borrow_mut().set_hold_key(key, cx);
        }
        if nynorsk {
            overlay.borrow_mut().set_language(Language::Nynorsk, cx);
        }
        follow_omarchy(&overlay, cx);
        cx.spawn(async move |cx| {
            loop {
                for theme in &themes {
                    println!("── {theme:?}");
                    cx.update(|cx| overlay.borrow_mut().set_theme(theme, cx));
                    show_every_state(&overlay, cx).await;
                }
            }
        })
        .detach();
    });
}

/// Hands the overlay Omarchy's current theme, and the theme again each time it changes, as the app does.
fn follow_omarchy(overlay: &Rc<RefCell<Overlay>>, cx: &mut App) {
    let Some(mut watch) = omarchy::current_dir(&Env::from_process())
        .filter(|_| cfg!(target_os = "linux"))
        .map(Watch::new)
    else {
        return;
    };
    let desktop = watch.theme().copied();
    println!(
        "Omarchy: {}",
        if desktop.is_some() {
            "a theme"
        } else {
            "no palette"
        }
    );
    overlay.borrow_mut().set_desktop_theme(desktop, cx);
    let overlay = Rc::clone(overlay);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            if let Some(desktop) = watch.changed() {
                println!("Omarchy: the theme changed");
                cx.update(|cx| overlay.borrow_mut().set_desktop_theme(desktop, cx));
            }
        }
    })
    .detach();
}

async fn show_every_state(overlay: &Rc<RefCell<Overlay>>, cx: &mut AsyncApp) {
    let act = |cx: &mut AsyncApp, action: &dyn Fn(&mut Overlay, &mut App)| {
        cx.update(|cx| action(&mut overlay.borrow_mut(), cx));
    };

    println!("Opptak, Rister with the text early");
    act(cx, &|overlay, cx| overlay.record(cx));
    speak(overlay, cx, Duration::from_millis(3400), 1.0).await;
    act(cx, &|overlay, cx| overlay.release(cx));
    wait(overlay, cx, Duration::from_millis(250)).await;
    act(cx, &|overlay, cx| overlay.inserted(LONG_TEXT, cx));
    wait(overlay, cx, Duration::from_millis(1600)).await;

    println!("Opptak, Rister with the text late");
    act(cx, &|overlay, cx| overlay.record(cx));
    speak(overlay, cx, Duration::from_millis(2400), 1.0).await;
    act(cx, &|overlay, cx| overlay.release(cx));
    wait(overlay, cx, Duration::from_millis(1400)).await;
    act(cx, &|overlay, cx| overlay.inserted(SHORT_TEXT, cx));
    wait(overlay, cx, Duration::from_millis(1600)).await;

    println!("Opptak, the model still loading at the release, then Rister");
    act(cx, &|overlay, cx| overlay.record(cx));
    speak(overlay, cx, Duration::from_millis(1500), 1.0).await;
    act(cx, &|overlay, cx| overlay.release_before_model(cx));
    wait(overlay, cx, Duration::from_millis(1800)).await;
    act(cx, &|overlay, cx| overlay.model_loaded(cx));
    wait(overlay, cx, Duration::from_millis(800)).await;
    act(cx, &|overlay, cx| overlay.inserted(SHORT_TEXT, cx));
    wait(overlay, cx, Duration::from_millis(1600)).await;

    println!("Hørte ingenting");
    act(cx, &|overlay, cx| overlay.record(cx));
    speak(overlay, cx, Duration::from_millis(1500), 0.05).await;
    act(cx, &|overlay, cx| overlay.release(cx));
    wait(overlay, cx, Duration::from_millis(300)).await;
    act(cx, &|overlay, cx| overlay.heard_nothing(BUILT_IN, cx));
    wait(overlay, cx, Duration::from_millis(2600)).await;

    println!("Ikke satt inn");
    act(cx, &|overlay, cx| overlay.record(cx));
    speak(overlay, cx, Duration::from_millis(1500), 1.0).await;
    act(cx, &|overlay, cx| overlay.release(cx));
    wait(overlay, cx, Duration::from_millis(600)).await;
    act(cx, &|overlay, cx| overlay.not_inserted(cx));
    wait(overlay, cx, Duration::from_millis(2600)).await;

    println!("Transkriberingen feilet");
    act(cx, &|overlay, cx| overlay.record(cx));
    speak(overlay, cx, Duration::from_millis(1500), 1.0).await;
    act(cx, &|overlay, cx| overlay.release(cx));
    wait(overlay, cx, Duration::from_millis(600)).await;
    act(cx, &|overlay, cx| overlay.transcription_failed(cx));
    wait(overlay, cx, Duration::from_millis(2600)).await;

    println!("Ingen mikrofon");
    act(cx, &|overlay, cx| overlay.no_microphone(cx));
    wait(overlay, cx, Duration::from_millis(2600)).await;

    println!("Mikrofon åpnet ikke");
    act(cx, &|overlay, cx| {
        overlay.microphone_not_opened(PLUGGED_IN, cx)
    });
    wait(overlay, cx, Duration::from_millis(2600)).await;

    println!("Mikrofon byttet");
    act(cx, &|overlay, cx| {
        overlay.microphone_changed(PLUGGED_IN, cx)
    });
    wait(overlay, cx, Duration::from_millis(3100)).await;

    println!("Håndfritt");
    act(cx, &|overlay, cx| overlay.record_hands_free(cx));
    speak(overlay, cx, Duration::from_millis(3000), 1.0).await;
    act(cx, &|overlay, cx| overlay.release(cx));
    wait(overlay, cx, Duration::from_millis(600)).await;
    act(cx, &|overlay, cx| overlay.inserted("Ferdig.", cx));
    wait(overlay, cx, Duration::from_millis(1600)).await;
}

/// A level reading every 60 ms for `length`, shaped like speech: phrases, syllables and pauses.
async fn speak(overlay: &Rc<RefCell<Overlay>>, cx: &mut AsyncApp, length: Duration, loudness: f32) {
    let start = Instant::now();
    let mut reading = 0u32;
    while start.elapsed() < length {
        let level = speech(reading) * loudness;
        // The overlay draws −60 dBFS and below as its lowest bar and −15 dBFS as its highest.
        let dbfs = -60.0 + 45.0 * level;
        cx.update(|cx| overlay.borrow_mut().level(dbfs, cx));
        reading += 1;
        wait(overlay, cx, Duration::from_millis(60)).await;
    }
}

/// Waits, printing the frame rate once a second.
async fn wait(overlay: &Rc<RefCell<Overlay>>, cx: &mut AsyncApp, length: Duration) {
    thread_local! {
        static LAST: RefCell<(Instant, u64)> = RefCell::new((Instant::now(), 0));
    }
    cx.background_executor().timer(length).await;
    let frames = cx.update(|cx| overlay.borrow().frames_drawn(cx));
    LAST.with(|last| {
        let mut last = last.borrow_mut();
        let seconds = last.0.elapsed().as_secs_f64();
        if seconds >= 1.0 {
            let rate = (frames - last.1) as f64 / seconds;
            if rate > 0.0 {
                println!("   {rate:.0} frames a second");
            }
            *last = (Instant::now(), frames);
        }
    });
}

/// A speech-like level from 0 to 1 for reading `index`.
fn speech(index: u32) -> f32 {
    let t = index as f32 * 0.06;
    let phrase = smooth(((noise(t * 0.6, 5) - 0.25) * 4.0).clamp(0.0, 1.0));
    let syllable = smooth(((noise(t * 3.6, 9) - 0.2) * 1.7).clamp(0.0, 1.0));
    let fine = noise(t * 11.0, 2);
    (phrase * (0.06 + 1.25 * syllable * syllable * (0.45 + 0.75 * fine)) + 0.015).clamp(0.0, 1.0)
}

fn noise(x: f32, seed: u32) -> f32 {
    let lattice = |i: i32| {
        let mut h = (i as u32).wrapping_mul(374_761_393) ^ seed.wrapping_mul(1_442_695_041);
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        (h ^ (h >> 16)) as f32 / u32::MAX as f32
    };
    let i = x.floor();
    let f = x - i;
    let (a, b) = (lattice(i as i32), lattice(i as i32 + 1));
    a + (b - a) * smooth(f)
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
