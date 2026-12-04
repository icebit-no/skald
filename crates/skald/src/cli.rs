//! The command line. With no command, `skald` runs the app, or takes dictation in the terminal with
//! `--terminal`; with one (`skald last`, `skald vocab add`, …) the arguments go to skald-control (D-25),
//! with the folder `--dir` names, and `skald bench …` goes to skald-bench.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::start::Started;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Options {
    /// Every file in this one folder instead of the system's own (`Paths::in_one_folder`), as for tests.
    pub(crate) dir: Option<PathBuf>,
    pub(crate) model: Option<PathBuf>,
    pub(crate) vad: Option<PathBuf>,
    /// Timings for every take.
    pub(crate) verbose: bool,
    /// Dictation in the terminal alone, without the overlay and the menu bar item, as for debugging.
    pub(crate) terminal: bool,
    /// Who started the app, as an argument Skald gives itself says: `--login` from what starts it at login,
    /// `--restarted` or `--updated` from its own restart (D-106). They are left out of the help.
    pub(crate) started: Started,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Invocation {
    Dictate(Options),
    /// With the folder `--dir` named before it, whose configuration sets the key the help names.
    Help {
        dir: Option<PathBuf>,
    },
    Version,
    /// The command and everything after it, and the options before it this binary does not take, such as
    /// `--json`.
    Command {
        dir: Option<PathBuf>,
        args: Vec<OsString>,
    },
    /// The arguments after `bench`, and the options before it this binary does not take.
    Bench(Vec<OsString>),
}

/// What macOS adds when it starts the app from Finder or at login on some versions: the process serial
/// number, `-psn_0_12345`. It says nothing to Skald.
fn from_launch_services(arg: &OsString) -> bool {
    arg.to_str().is_some_and(|arg| arg.starts_with("-psn_"))
}

/// Reads the arguments after the program's name. The error is the line to show the user.
pub(crate) fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Invocation, String> {
    let mut options = Options::default();
    let mut theirs = Vec::new();
    let mut args = args.into_iter().filter(|arg| !from_launch_services(arg));
    while let Some(arg) = args.next() {
        let Some(flag) = arg.to_str() else {
            return Err(format!("Forstår ikke argumentet {}.", arg.display()));
        };
        if let Some(started) = Started::from_argument(flag) {
            options.started = started;
            continue;
        }
        let mut path = |name: &str| {
            args.next()
                .map(PathBuf::from)
                .ok_or_else(|| format!("{name} trenger en sti."))
        };
        match flag {
            "--dir" => options.dir = Some(path("--dir")?),
            "--model" => options.model = Some(path("--model")?),
            "--vad" => options.vad = Some(path("--vad")?),
            "-v" | "--verbose" => options.verbose = true,
            "--terminal" => options.terminal = true,
            "-h" | "--help" => return Ok(Invocation::Help { dir: options.dir }),
            "-V" | "--version" => return Ok(Invocation::Version),
            flag if flag.starts_with('-') => theirs.push(arg),
            "bench" => {
                // skald-bench reads Skald's own folders and takes `--model` and `--vad` in its own form.
                if options != Options::default() {
                    return Err("Valgene til skald bench står etter «bench».".into());
                }
                theirs.extend(args);
                return Ok(Invocation::Bench(theirs));
            }
            _ => {
                theirs.push(arg);
                theirs.extend(args);
                return Ok(Invocation::Command {
                    dir: options.dir,
                    args: theirs,
                });
            }
        }
    }
    match theirs.first() {
        Some(flag) => Err(format!("Ukjent valg: {}.", flag.display())),
        None => Ok(Invocation::Dictate(options)),
    }
}

/// The width the help is wrapped to.
const WIDTH: usize = 80;

/// What `skald --help` says. `key` names the key held to talk, as the configuration sets it, «høyre Super»;
/// `lines` is the folder the Hyprland lines were installed in beside skald, on Linux, when they were.
pub(crate) fn help(key: &str, lines: Option<&Path>) -> String {
    format!(
        "Skald: norsk tale til tekst, rett på maskinen.\n\nBruk: skald [valg]\n\n{}\n{OPTIONS}",
        wrap(&how_it_runs(key, lines), WIDTH)
    )
}

/// What `skald` with no command does, with this system's place for the item, the key set and this system's
/// chord.
#[cfg(target_os = "macos")]
fn how_it_runs(key: &str, _lines: Option<&Path>) -> String {
    format!(
        "Uten kommando starter skald, med ᚨ i menylinjen: hold {key}, snakk, slipp, og teksten settes inn \
         der markøren er. ⌃⌘X starter og stopper et håndfritt opptak. Avslutt Skald fra menyen, eller med \
         Ctrl-C i terminalen."
    )
}

/// On Linux the desktop holds the keys, so the help says where the lines that bind them are: the settings
/// window shows the hold key's, and all of them are in the folder installed beside skald, or in the README
/// on GitHub for a skald that came without them. The address ends the paragraph with no full stop after it,
/// which a terminal would take into the link.
#[cfg(target_os = "linux")]
fn how_it_runs(key: &str, lines: Option<&Path>) -> String {
    let all = match lines {
        Some(folder) => format!(
            "i {}: hyprland.conf for Hyprland og hyprland.lua for Omarchy.",
            folder.display()
        ),
        None => format!("på {LINUX_README}"),
    };
    format!(
        "Uten kommando starter skald, med ᚨ i panelet: hold {key}, snakk, slipp, og teksten settes inn der \
         markøren er. Ctrl+Super+X starter og stopper et håndfritt opptak. Avslutt Skald fra menyen, eller \
         med Ctrl-C i terminalen. Skrivebordet holder tastene og kaller skald start, skald stop og skald \
         toggle. Innstillingsvinduet viser Hyprland-linjene for tasten under «Tasten du holder inne for å \
         snakke»; alle linjene står {all}"
    )
}

/// The Linux README, with every line for Hyprland, where a skald without them installed beside it finds them.
#[cfg(target_os = "linux")]
const LINUX_README: &str = "https://github.com/icebit-no/skald/blob/main/packaging/linux/README.md";

#[cfg(windows)]
fn how_it_runs(key: &str, _lines: Option<&Path>) -> String {
    format!(
        "Uten kommando starter skald, med ᚨ i systemstatusfeltet: hold {key}, snakk, slipp, og teksten \
         settes inn der markøren er. Ctrl+Win+X starter og stopper et håndfritt opptak. Avslutt Skald fra \
         menyen; med --terminal, med Ctrl-C."
    )
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn how_it_runs(key: &str, _lines: Option<&Path>) -> String {
    format!(
        "Uten kommando starter skald: hold {key}, snakk, slipp, og teksten settes inn der markøren er. \
         Avslutt Skald med Ctrl-C i terminalen."
    )
}

/// The words of `text` on lines no wider than `width`, a word longer than that on a line of its own.
fn wrap(text: &str, width: usize) -> String {
    let mut wrapped = String::new();
    let mut line = 0;
    for word in text.split_whitespace() {
        let length = word.chars().count();
        if line > 0 && line + 1 + length > width {
            wrapped.push('\n');
            line = 0;
        }
        if line > 0 {
            wrapped.push(' ');
            line += 1;
        }
        wrapped.push_str(word);
        line += length;
    }
    wrapped.push('\n');
    wrapped
}

const OPTIONS: &str = "\
Valg:
  --terminal       ta imot diktering i terminalen, uten overlegg og meny
  --dir <mappe>    hold innstillinger, historikk og modeller i denne ene mappen
  --model <fil>    talemodellen (ellers <modeller>/<modell>/ggml-model.bin)
  --vad <fil>      Silero VAD (ellers Skalds egen, i <modeller>)
  -v, --verbose    vis tider for hvert opptak
  -h, --help       vis denne hjelpen
  -V, --version    vis versjonen

Kommandoene for opptak, Kenningar, rettinger, innstillinger og historikk: skald help
Testsett gjennom konfigurasjonene: skald bench --help";

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Invocation, String> {
        super::parse(args.iter().map(OsString::from))
    }

    #[test]
    fn no_arguments_take_dictation_with_the_system_folders() {
        assert_eq!(parse(&[]), Ok(Invocation::Dictate(Options::default())));
    }

    #[test]
    fn every_option_is_read() {
        let options = Options {
            dir: Some(PathBuf::from("/tmp/skald test")),
            model: Some(PathBuf::from("m.bin")),
            vad: Some(PathBuf::from("v.gguf")),
            verbose: true,
            terminal: true,
            started: Started::AtLogin,
        };
        let args = [
            "--dir",
            "/tmp/skald test",
            "--model",
            "m.bin",
            "-v",
            "--login",
            "--terminal",
            "--vad",
            "v.gguf",
        ];
        assert_eq!(parse(&args), Ok(Invocation::Dictate(options)));
        assert_eq!(
            parse(&["--verbose"]),
            Ok(Invocation::Dictate(Options {
                verbose: true,
                ..Options::default()
            }))
        );
    }

    #[test]
    fn the_arguments_skald_gives_itself_say_who_started_it_and_stay_out_of_the_help() {
        for (argument, started) in [
            ("--login", Started::AtLogin),
            ("--restarted", Started::ByItself),
            ("--updated", Started::ToUpdate),
        ] {
            assert_eq!(
                parse(&[argument]),
                Ok(Invocation::Dictate(Options {
                    started,
                    ..Options::default()
                }))
            );
            assert!(!help("F13", None).contains(argument), "{argument}");
        }
        assert_eq!(
            parse(&[]),
            Ok(Invocation::Dictate(Options {
                started: Started::ByUser,
                ..Options::default()
            })),
            "a start with none is the user's"
        );
    }

    #[test]
    fn help_and_version_win_over_the_rest() {
        assert_eq!(parse(&["-v", "--help"]), Ok(Invocation::Help { dir: None }));
        assert_eq!(parse(&["-h"]), Ok(Invocation::Help { dir: None }));
        assert_eq!(
            parse(&["--dir", "/tmp/s", "--help", "last"]),
            Ok(Invocation::Help {
                dir: Some(PathBuf::from("/tmp/s"))
            }),
            "the folder whose configuration names the key"
        );
        assert_eq!(parse(&["--version"]), Ok(Invocation::Version));
        assert_eq!(parse(&["-V"]), Ok(Invocation::Version));
    }

    fn command(dir: Option<&str>, args: &[&str]) -> Result<Invocation, String> {
        Ok(Invocation::Command {
            dir: dir.map(PathBuf::from),
            args: args.iter().map(OsString::from).collect(),
        })
    }

    #[test]
    fn a_command_goes_on_with_everything_but_the_folder() {
        assert_eq!(
            parse(&["last", "--json"]),
            command(None, &["last", "--json"])
        );
        assert_eq!(
            parse(&["--dir", "/tmp/s", "--json", "vocab", "add", "--dir"]),
            command(Some("/tmp/s"), &["--json", "vocab", "add", "--dir"])
        );
        assert_eq!(
            parse(&["help"]),
            command(None, &["help"]),
            "the commands' own help"
        );
    }

    #[test]
    fn the_process_serial_number_macos_adds_is_ignored() {
        assert_eq!(
            parse(&["-psn_0_1234567"]),
            Ok(Invocation::Dictate(Options::default()))
        );
        assert_eq!(
            parse(&["--terminal", "-psn_0_42"]),
            Ok(Invocation::Dictate(Options {
                terminal: true,
                ..Options::default()
            }))
        );
        assert_eq!(
            parse(&["-psn_0_42", "last", "--json"]),
            command(None, &["last", "--json"])
        );
    }

    #[test]
    fn bench_goes_to_skald_bench_with_its_own_options() {
        let bench =
            |args: &[&str]| Ok(Invocation::Bench(args.iter().map(OsString::from).collect()));
        assert_eq!(
            parse(&["bench", "opptak", "--config", "greedy,no-trim"]),
            bench(&["opptak", "--config", "greedy,no-trim"])
        );
        assert_eq!(
            parse(&["--json", "bench", "opptak", "--vad", "v.gguf"]),
            bench(&["--json", "opptak", "--vad", "v.gguf"])
        );
        assert_eq!(parse(&["bench"]), bench(&[]));
        for before in [&["--dir", "/tmp/s"][..], &["--vad", "v.gguf"], &["-v"]] {
            let args: Vec<&str> = before.iter().chain(&["bench", "opptak"]).copied().collect();
            assert_eq!(
                parse(&args),
                Err("Valgene til skald bench står etter «bench».".into())
            );
        }
    }

    #[test]
    fn the_help_names_the_key_set() {
        // The paragraph is wrapped to the terminal, and where it breaks differs by system: Windows calls
        // the panel «systemstatusfeltet». So the words are read with every break as a space.
        let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let super_key = help("høyre Super", None);
        assert!(
            flat(&super_key).contains("hold høyre Super, snakk"),
            "{super_key}"
        );
        assert!(!flat(&super_key).contains("høyre Ctrl"), "{super_key}");
        assert!(
            super_key.starts_with("Skald: norsk tale til tekst"),
            "{super_key}"
        );
        assert!(super_key.ends_with("skald bench --help"), "{super_key}");
        let f13 = help("F13", None);
        assert!(flat(&f13).contains("hold F13, snakk"), "{f13}");
    }

    #[test]
    fn what_skald_does_with_no_command_is_wrapped_to_the_terminal() {
        let folder = Path::new("/usr/share/skald");
        for key in ["høyre ⌘", "venstre Windows-tast", "F13"] {
            for lines in [None, Some(folder)] {
                let paragraph = wrap(&how_it_runs(key, lines), WIDTH);
                assert!(help(key, lines).contains(&paragraph));
                for line in paragraph.lines() {
                    assert!(
                        line.chars().count() <= WIDTH || !line.contains(' '),
                        "{line}"
                    );
                }
            }
        }
        assert_eq!(wrap("en to tre", 6), "en to\ntre\n");
        assert_eq!(wrap("en https://a.b/c d", 5), "en\nhttps://a.b/c\nd\n");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn on_linux_the_help_says_where_the_lines_are_for_an_installed_skald() {
        let installed = help("høyre Ctrl", Some(Path::new("/usr/share/skald")));
        let one_line = installed.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            one_line.contains("«Tasten du holder inne for å snakke»"),
            "{installed}"
        );
        assert!(
            one_line.contains(
                "i /usr/share/skald: hyprland.conf for Hyprland og hyprland.lua for Omarchy."
            ),
            "{installed}"
        );
        assert!(!one_line.contains("packaging/linux"), "{installed}");

        let built = wrap(&how_it_runs("høyre Ctrl", None), WIDTH);
        assert!(
            built.ends_with(
                "\nhttps://github.com/icebit-no/skald/blob/main/packaging/linux/README.md\n"
            ),
            "the address alone, with nothing after it: {built}"
        );
        assert!(!built.contains("/usr/share/skald"), "{built}");
    }

    #[test]
    fn mistakes_say_what_is_wrong_in_bokmål() {
        assert_eq!(parse(&["--model"]), Err("--model trenger en sti.".into()));
        assert_eq!(parse(&["--fast"]), Err("Ukjent valg: --fast.".into()));
        assert_eq!(parse(&["--json"]), Err("Ukjent valg: --json.".into()));
    }
}
