//! The sounds of a take, from the set the user chose (D-64): one as the take arms, one as its text is inserted,
//! and in Skald's own sets a muted one for «Hørte ingenting». «Systemets» plays the system's own sounds, Tink
//! and Pop on macOS, and «Av» plays nothing.
//! Skald's sets are built into the binary; scripts/sounds/sounds.py renders them into assets/sounds.
//!
//! Every sound plays on a thread of its own, and on macOS and Linux in a player process of its own, so a sound
//! output that will not start, which can hold a thread for seconds (D-29), holds up neither the keys nor the
//! insertion.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use skald_core::config::SoundSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sound {
    Armed,
    Inserted,
    /// «Hørte ingenting»: the take was heard as silence, so nothing is inserted.
    Nothing,
}

/// What a set plays for a sound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Source {
    /// One of Skald's sounds: its file's name in assets/sounds, and the file.
    Skald {
        name: &'static str,
        wav: &'static [u8],
    },
    /// A sound file of the system's.
    System(PathBuf),
}

/// One set's sounds as its file names and files, in the order of [`Sound`].
type Files = [(&'static str, &'static [u8]); 3];

macro_rules! files {
    ($set:literal) => {
        [
            files!($set, "armed"),
            files!($set, "inserted"),
            files!($set, "nothing"),
        ]
    };
    ($set:literal, $sound:literal) => {
        (
            concat!($set, "-", $sound, ".wav"),
            include_bytes!(concat!(
                "../../../assets/sounds/",
                $set,
                "-",
                $sound,
                ".wav"
            ))
            .as_slice(),
        )
    };
}

const RUNEPINNE: Files = files!("runepinne");
const SMIDD_JERN: Files = files!("smidd-jern");
const TROMME: Files = files!("tromme");

/// The sound `set` plays for `sound`, or none: «Av» plays nothing, and the system's sounds have none for
/// «Hørte ingenting». A set this version does not know is resolved before it gets here
/// (`Config::played_sound_set`), and plays nothing should it arrive.
pub(crate) fn source(set: &SoundSet, sound: Sound) -> Option<Source> {
    let files = match set {
        SoundSet::Off | SoundSet::Unknown(_) => return None,
        SoundSet::System => return system_file(sound).map(Source::System),
        SoundSet::Runepinne => &RUNEPINNE,
        SoundSet::SmiddJern => &SMIDD_JERN,
        SoundSet::Tromme => &TROMME,
    };
    let index = match sound {
        Sound::Armed => 0,
        Sound::Inserted => 1,
        Sound::Nothing => 2,
    };
    let (name, wav) = files[index];
    Some(Source::Skald { name, wav })
}

/// macOS's own Tink and Pop.
#[cfg(target_os = "macos")]
fn system_file(sound: Sound) -> Option<PathBuf> {
    match sound {
        Sound::Armed => Some(PathBuf::from("/System/Library/Sounds/Tink.aiff")),
        Sound::Inserted => Some(PathBuf::from("/System/Library/Sounds/Pop.aiff")),
        Sound::Nothing => None,
    }
}

/// The freedesktop sound theme's short tick as a take arms, as macOS's Tink, and its chime of something done
/// as the text is inserted, as Pop (D-47). On Omarchy the text is inserted to the theme's short
/// «dialog-information» tick instead: Omarchy has no sounds of its own, and «complete» lasts 1.1 s at nearly
/// full scale, too long and too loud for every take (D-85).
#[cfg(target_os = "linux")]
fn system_file(sound: Sound) -> Option<PathBuf> {
    linux_system_file(sound, omarchy())
}

#[cfg(target_os = "linux")]
fn linux_system_file(sound: Sound, omarchy: bool) -> Option<PathBuf> {
    let theme = Path::new("/usr/share/sounds/freedesktop/stereo");
    match sound {
        Sound::Armed => Some(theme.join("audio-volume-change.oga")),
        Sound::Inserted if omarchy => Some(theme.join("dialog-information.oga")),
        Sound::Inserted => Some(theme.join("complete.oga")),
        Sound::Nothing => None,
    }
}

/// Whether Skald runs on Omarchy: its session sets `OMARCHY_PATH` for every program it starts, and a start
/// outside that session still finds Omarchy where its package puts it.
#[cfg(target_os = "linux")]
fn omarchy() -> bool {
    std::env::var_os("OMARCHY_PATH").is_some_and(|path| !path.is_empty())
        || Path::new("/usr/share/omarchy").is_dir()
}

/// The sounds Windows gives speech input in its Media folder: «Speech On» as listening starts and «Speech
/// Off» as it ends.
#[cfg(windows)]
fn system_file(sound: Sound) -> Option<PathBuf> {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let media = Path::new(&root).join("Media");
    match sound {
        Sound::Armed => Some(media.join("Speech On.wav")),
        Sound::Inserted => Some(media.join("Speech Off.wav")),
        Sound::Nothing => None,
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn system_file(_: Sound) -> Option<PathBuf> {
    None
}

/// Plays a sound of a set without waiting for it.
pub(crate) trait Chime: Send + Sync {
    fn play(&self, set: &SoundSet, sound: Sound);
}

/// The one player of every set's sounds, on every system.
#[derive(Debug, Clone)]
pub(crate) struct Player {
    /// Where Skald's own sounds are written for a player process to read, on macOS and Linux.
    dir: PathBuf,
}

impl Player {
    pub(crate) fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// A set chosen in the settings window: its start, a pause, then its end, on a thread of their own
    /// (D-69). A set chosen meanwhile, as when the arrow keys walk the list, takes over: the earlier one's
    /// end is not played. «Av» has nothing to play, so choosing it only silences that end.
    pub(crate) fn preview(&self, set: &SoundSet) {
        let sources: Vec<Source> = [Sound::Armed, Sound::Inserted]
            .into_iter()
            .filter_map(|sound| source(set, sound))
            .collect();
        let dir = self.dir.clone();
        let this = PREVIEWS.fetch_add(1, Ordering::SeqCst) + 1;
        let _ = thread::Builder::new()
            .name("skald-sound".into())
            .spawn(move || {
                for (index, source) in sources.iter().enumerate() {
                    if index > 0 {
                        thread::sleep(PREVIEW_PAUSE);
                    }
                    if !latest_preview(this) {
                        return;
                    }
                    play(source, &dir);
                }
            });
    }
}

/// Between the start and the end in a preview, where a take would be.
const PREVIEW_PAUSE: std::time::Duration = std::time::Duration::from_millis(500);

/// Counts the previews started, so one knows whether another has started since.
static PREVIEWS: AtomicU64 = AtomicU64::new(0);

fn latest_preview(preview: u64) -> bool {
    PREVIEWS.load(Ordering::SeqCst) == preview
}

impl Chime for Player {
    fn play(&self, set: &SoundSet, sound: Sound) {
        let Some(source) = source(set, sound) else {
            return;
        };
        let dir = self.dir.clone();
        // A sound that cannot play is no reason to tell the user anything.
        let _ = thread::Builder::new()
            .name("skald-sound".into())
            .spawn(move || play(&source, &dir));
    }
}

/// The player programs tried, in order; one that is not installed is passed over. PipeWire's pw-play, or
/// paplay where PulseAudio's tools are there instead, on Linux.
#[cfg(target_os = "macos")]
const PLAYERS: &[&str] = &["/usr/bin/afplay"];
#[cfg(target_os = "linux")]
const PLAYERS: &[&str] = &["pw-play", "paplay"];

/// Plays a sound to its end, in a player process.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn play(source: &Source, dir: &Path) {
    use std::process::{Command, Stdio};

    let file = match source {
        Source::System(file) => file.clone(),
        Source::Skald { name, wav } => match written(dir, name, wav) {
            Some(file) => file,
            None => return,
        },
    };
    if !file.is_file() {
        return;
    }
    for player in PLAYERS {
        let spawned = Command::new(player)
            .arg(&file)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(mut playing) = spawned {
            // Waited for, so the finished process does not linger.
            let _ = playing.wait();
            return;
        }
    }
}

/// Plays a sound to its end through winmm, Skald's own straight from the binary; SND_NODEFAULT keeps
/// Windows from beeping in place of a file that is missing.
#[cfg(windows)]
fn play(source: &Source, _: &Path) {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;

    use windows_sys::Win32::Media::Audio::{
        PlaySoundW, SND_FILENAME, SND_MEMORY, SND_NODEFAULT, SND_SYNC,
    };

    match source {
        Source::Skald { wav, .. } => {
            // SAFETY: with SND_MEMORY the first argument points at a whole WAV file in memory, which is
            // static, so it outlives the synchronous call.
            unsafe {
                PlaySoundW(
                    wav.as_ptr().cast(),
                    ptr::null_mut(),
                    SND_MEMORY | SND_SYNC | SND_NODEFAULT,
                );
            }
        }
        Source::System(file) => {
            let wide: Vec<u16> = file.as_os_str().encode_wide().chain([0]).collect();
            // SAFETY: the path is a NUL-terminated wide string that outlives the synchronous call.
            unsafe {
                PlaySoundW(
                    wide.as_ptr(),
                    ptr::null_mut(),
                    SND_FILENAME | SND_SYNC | SND_NODEFAULT,
                );
            }
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn play(_: &Source, _: &Path) {}

/// The path of one of Skald's sounds in `dir`, written there first unless the file already holds it. A file
/// written by another version is replaced; the new one is written beside it and renamed into place, so a
/// player never reads half a file.
#[cfg_attr(windows, allow(dead_code))]
fn written(dir: &Path, name: &str, wav: &[u8]) -> Option<PathBuf> {
    use std::fs;

    let file = dir.join(name);
    if fs::read(&file).is_ok_and(|held| held == wav) {
        return Some(file);
    }
    fs::create_dir_all(dir).ok()?;
    let partial = dir.join(format!("{name}.{}.partial", std::process::id()));
    fs::write(&partial, wav).ok()?;
    if fs::rename(&partial, &file).is_err() {
        let _ = fs::remove_file(&partial);
        return None;
    }
    Some(file)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;
    use std::io::Cursor;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use super::*;
    use crate::files::tests::Scratch;

    /// Remembers what it was asked to play.
    #[derive(Debug, Default, Clone)]
    pub(crate) struct Played(pub(crate) Arc<Mutex<Vec<(SoundSet, Sound)>>>);

    impl Played {
        pub(crate) fn sounds(&self) -> Vec<(SoundSet, Sound)> {
            self.0.lock().unwrap().clone()
        }
    }

    impl Chime for Played {
        fn play(&self, set: &SoundSet, sound: Sound) {
            self.0.lock().unwrap().push((set.clone(), sound));
        }
    }

    const SOUNDS: [Sound; 3] = [Sound::Armed, Sound::Inserted, Sound::Nothing];

    #[test]
    fn each_of_skalds_sets_plays_its_own_file_for_each_sound() {
        for (set, prefix) in [
            (SoundSet::Runepinne, "runepinne"),
            (SoundSet::SmiddJern, "smidd-jern"),
            (SoundSet::Tromme, "tromme"),
        ] {
            for (sound, suffix) in SOUNDS.into_iter().zip(["armed", "inserted", "nothing"]) {
                let Some(Source::Skald { name, wav }) = source(&set, sound) else {
                    panic!("{set:?} has no sound of its own for {sound:?}");
                };
                assert_eq!(name, format!("{prefix}-{suffix}.wav"));
                let on_disk = Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../assets/sounds")
                    .join(name);
                assert_eq!(wav, fs::read(&on_disk).unwrap(), "{name}");
            }
        }
    }

    #[test]
    fn off_and_an_unknown_set_play_nothing() {
        for sound in SOUNDS {
            assert_eq!(source(&SoundSet::Off, sound), None);
            assert_eq!(source(&SoundSet::Unknown("bukkehorn".into()), sound), None);
        }
    }

    #[test]
    fn the_systems_set_has_a_start_and_an_end_and_no_muted_sound() {
        assert_eq!(source(&SoundSet::System, Sound::Nothing), None);
        let file = |sound| match source(&SoundSet::System, sound) {
            Some(Source::System(file)) => file,
            other => panic!("{sound:?}: {other:?}"),
        };
        if cfg!(target_os = "macos") {
            assert_eq!(
                file(Sound::Armed),
                Path::new("/System/Library/Sounds/Tink.aiff")
            );
            assert_eq!(
                file(Sound::Inserted),
                Path::new("/System/Library/Sounds/Pop.aiff")
            );
            for sound in [Sound::Armed, Sound::Inserted] {
                assert!(file(sound).is_file(), "{sound:?}");
            }
            assert!(Path::new("/usr/bin/afplay").is_file());
        } else if cfg!(target_os = "linux") {
            assert_eq!(
                file(Sound::Armed),
                Path::new("/usr/share/sounds/freedesktop/stereo/audio-volume-change.oga")
            );
            assert!(file(Sound::Inserted).starts_with("/usr/share/sounds/freedesktop/stereo"));
        } else if cfg!(windows) {
            assert!(file(Sound::Armed).ends_with("Media/Speech On.wav"));
            assert!(file(Sound::Inserted).ends_with("Media/Speech Off.wav"));
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn omarchy_inserts_to_a_short_tick_and_other_desktops_to_complete() {
        let theme = Path::new("/usr/share/sounds/freedesktop/stereo");
        for omarchy in [false, true] {
            assert_eq!(
                linux_system_file(Sound::Armed, omarchy),
                Some(theme.join("audio-volume-change.oga"))
            );
            assert_eq!(linux_system_file(Sound::Nothing, omarchy), None);
        }
        assert_eq!(
            linux_system_file(Sound::Inserted, true),
            Some(theme.join("dialog-information.oga"))
        );
        assert_eq!(
            linux_system_file(Sound::Inserted, false),
            Some(theme.join("complete.oga"))
        );
    }

    /// Every one of Skald's sounds is short, gentle and silent at both ends, as docs/design.md asks.
    #[test]
    fn skalds_sounds_are_short_and_gentle() {
        for set in [SoundSet::Runepinne, SoundSet::SmiddJern, SoundSet::Tromme] {
            for sound in SOUNDS {
                let Some(Source::Skald { name, wav }) = source(&set, sound) else {
                    unreachable!()
                };
                let mut reader = hound::WavReader::new(Cursor::new(wav)).unwrap();
                let spec = reader.spec();
                assert_eq!(
                    (spec.channels, spec.sample_rate, spec.bits_per_sample),
                    (1, 48_000, 16),
                    "{name}"
                );
                let samples: Vec<i16> = reader.samples::<i16>().map(Result::unwrap).collect();
                let length = Duration::from_secs_f64(samples.len() as f64 / 48_000.0);
                let longest = match sound {
                    Sound::Armed => Duration::from_millis(200),
                    Sound::Inserted | Sound::Nothing => Duration::from_millis(400),
                };
                assert!(length < longest, "{name} lasts {length:?}");
                let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
                // -9 dBFS.
                assert!(peak < 11_600, "{name} peaks at {peak}");
                assert_eq!(samples.first(), Some(&0), "{name} starts with a click");
                assert_eq!(samples.last(), Some(&0), "{name} ends with a click");
            }
        }
    }

    #[test]
    fn a_newer_preview_takes_over_from_one_still_playing() {
        let scratch = Scratch::new("sounds-preview");
        let player = Player::new(scratch.0.join("sounds"));
        // «Av» has nothing to play, so the test makes no sound.
        player.preview(&SoundSet::Off);
        let first = PREVIEWS.load(Ordering::SeqCst);
        assert!(latest_preview(first));
        player.preview(&SoundSet::Off);
        assert!(!latest_preview(first), "the first one's end is not played");
        assert!(latest_preview(first + 1));
    }

    #[test]
    fn a_sound_is_written_once_and_replaced_when_it_changed() {
        let scratch = Scratch::new("sounds-written");
        let dir = scratch.0.join("sounds");
        let file = written(&dir, "tromme-armed.wav", b"RIFF one").unwrap();
        assert_eq!(file, dir.join("tromme-armed.wav"));
        assert_eq!(fs::read(&file).unwrap(), b"RIFF one");

        let before = fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(
            written(&dir, "tromme-armed.wav", b"RIFF one"),
            Some(file.clone())
        );
        assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), before);

        written(&dir, "tromme-armed.wav", b"RIFF two").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"RIFF two");
        assert_eq!(
            fs::read_dir(&dir).unwrap().count(),
            1,
            "no partial file left"
        );
    }
}
