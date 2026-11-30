//! whisper.cpp's `whisper-cli` as a second engine, for measuring what transcribe.cpp cannot do yet: M3
//! takes its beam search column from it, beside its greedy column, which shows how closely the two
//! engines agree (D-71). It is a tool for a developer's Mac, used only when `--whisper-cli` names it.
//!
//! The tool runs once per take. It gets the samples the configuration would give transcribe.cpp as a
//! 16 kHz mono WAV of 32-bit floats on standard input, so they reach it unchanged and nothing is written
//! to disk, and it writes the text as plain lines on standard output. It decodes as Skald does where
//! whisper.cpp has the setting: the same language, the same prompt carried into every window, no
//! timestamps, and the tokens the model's own configuration suppresses (`--suppress-nst`), without which
//! NB-Whisper writes «<|nocaptions|>» for noisy speech (docs/research/engine-check.md).
//!
//! Beam size and best-of are always given, never left to the tool's defaults (five and five). Best-of is
//! one: transcribe.cpp, like Hugging Face, samples one candidate at each fallback temperature, so greedy
//! decoding and beam search here differ only in the beams at temperature 0.

use std::ffi::OsString;
use std::io::{Cursor, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

use skald_audio::SAMPLE_RATE;
use skald_core::config::Language;

use crate::configuration::Decoding;

/// The candidates sampled at each fallback temperature.
const BEST_OF: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhisperCli {
    path: PathBuf,
    version: String,
}

/// How a take is transcribed.
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    pub model: &'a Path,
    pub language: Language,
    /// Empty for none. Over the 223 tokens a prompt may take, whisper.cpp keeps its last tokens where
    /// Skald drops whole parts from its front, so give one that fits.
    pub prompt: &'a str,
    pub decoding: Decoding,
}

/// What the tool wrote for a take.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub text: String,
    /// The tool's own time for the take: the spectrogram, encoding, decoding and sampling, without
    /// starting the process and loading the model.
    pub took: Duration,
    /// Windows decoded again at a higher temperature.
    pub fallbacks: u32,
    /// The compute device, as whisper.cpp names it.
    pub device: String,
}

impl WhisperCli {
    /// The tool at `path`, which must answer `--version` as whisper-cli does.
    pub fn new(path: &Path) -> Result<Self, String> {
        let output = Command::new(path)
            .arg("--version")
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let version = output
            .status
            .success()
            .then(|| version(&String::from_utf8_lossy(&output.stdout)))
            .flatten()
            .ok_or_else(|| {
                format!(
                    "{} svarer ikke på --version slik whisper-cli gjør.",
                    path.display()
                )
            })?;
        Ok(Self {
            path: path.to_owned(),
            version,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    /// Transcribes 16 kHz mono samples.
    pub fn transcribe(&self, samples: &[f32], request: &Request) -> Result<Run, String> {
        let wav = wav(samples)?;
        let mut child = Command::new(&self.path)
            .args(arguments(request))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{}: {e}", self.path.display()))?;
        let mut stdin = child.stdin.take().expect("standard input is piped");
        // The take is written from a thread of its own, so the tool cannot stall on a full output pipe
        // while the take is still being written; the pipe closes when the thread is done with it.
        let (written, output) = std::thread::scope(|scope| {
            let writer = scope.spawn(move || stdin.write_all(&wav));
            let output = child.wait_with_output();
            (writer.join(), output)
        });
        let output = output.map_err(|e| format!("{}: {e}", self.path.display()))?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !output.status.success() {
            return Err(failure(&output, &stderr));
        }
        match written {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(format!("{}: {e}", self.path.display())),
            Err(_) => return Err("Skrivingen til whisper-cli stoppet uventet.".to_owned()),
        }
        let stdout = String::from_utf8(output.stdout)
            .map_err(|_| "whisper-cli skrev tekst som ikke er gyldig UTF-8.".to_owned())?;
        let (took, fallbacks) = timings(&stderr)?;
        Ok(Run {
            text: text(&stdout),
            took,
            fallbacks,
            device: device(&stderr).to_owned(),
        })
    }
}

/// The tool's exit and the last line it wrote on standard error, which says what went wrong.
fn failure(output: &Output, stderr: &str) -> String {
    let last = stderr
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .unwrap_or("ingen melding");
    format!("whisper-cli avsluttet med {}: {last}", output.status)
}

/// whisper.cpp's language tokens for NB-Whisper: `no` writes bokmål, `nn` nynorsk.
fn language(language: Language) -> &'static str {
    match language {
        Language::Bokmal => "no",
        Language::Nynorsk => "nn",
    }
}

fn arguments(request: &Request) -> Vec<OsString> {
    let beam_size: u32 = match request.decoding {
        Decoding::Greedy => 1,
        Decoding::Beam5 => 5,
    };
    let mut args: Vec<OsString> = vec![
        "--model".into(),
        request.model.into(),
        "--language".into(),
        language(request.language).into(),
        "--beam-size".into(),
        beam_size.to_string().into(),
        "--best-of".into(),
        BEST_OF.to_string().into(),
        "--no-timestamps".into(),
        "--suppress-nst".into(),
    ];
    if !request.prompt.is_empty() {
        args.extend([
            "--prompt".into(),
            request.prompt.into(),
            "--carry-initial-prompt".into(),
        ]);
    }
    // The text as plain lines on standard output, and the take on standard input.
    args.extend([
        "--output-txt".into(),
        "--output-file".into(),
        "-".into(),
        "-".into(),
    ]);
    args
}

/// The samples as a WAV file of 32-bit floats, which whisper.cpp reads without converting them.
fn wav(samples: &[f32]) -> Result<Vec<u8>, String> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut file = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(&mut file, spec).map_err(|e| e.to_string())?;
    for &sample in samples {
        writer.write_sample(sample).map_err(|e| e.to_string())?;
    }
    writer.finalize().map_err(|e| e.to_string())?;
    Ok(file.into_inner())
}

/// The text from the tool's plain lines: one per 30-second window, each with its leading space taken
/// off, so they are joined with one space.
fn text(stdout: &str) -> String {
    stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The time the tool spent on the take, and its fallbacks, from the timings it writes last on standard
/// error:
///
/// ```text
/// whisper_print_timings:     load time =  1708.28 ms
/// whisper_print_timings:     fallbacks =   0 p /   0 h
/// whisper_print_timings:      mel time =     5.97 ms
/// whisper_print_timings:   sample time =    15.64 ms /     1 runs (    15.64 ms per run)
/// …
/// ```
fn timings(stderr: &str) -> Result<(Duration, u32), String> {
    let mut millis = 0.0;
    let mut stages = 0;
    let mut fallbacks = 0;
    for line in stderr.lines() {
        let Some(timing) = line.strip_prefix("whisper_print_timings:") else {
            continue;
        };
        let Some((name, value)) = timing.split_once('=') else {
            continue;
        };
        match name.trim() {
            "mel time" | "sample time" | "encode time" | "decode time" | "batchd time"
            | "prompt time" => {
                millis += value
                    .split_whitespace()
                    .next()
                    .and_then(|ms| ms.parse::<f64>().ok())
                    .ok_or_else(|| format!("Kan ikke lese tiden i «{}».", line.trim()))?;
                stages += 1;
            }
            // Fallbacks for a low log probability and for a high entropy: `0 p / 0 h`.
            "fallbacks" => {
                fallbacks = value
                    .split_whitespace()
                    .filter_map(|word| word.parse::<u32>().ok())
                    .sum();
            }
            _ => {}
        }
    }
    if stages == 0 {
        return Err("whisper-cli skrev ingen tider.".to_owned());
    }
    Ok((Duration::from_secs_f64(millis / 1000.0), fallbacks))
}

/// The device from `whisper_backend_init_gpu: using MTL0 backend`; the CPU when no GPU was used.
fn device(stderr: &str) -> &str {
    stderr
        .lines()
        .find_map(|line| {
            line.split_once("whisper_backend_init_gpu: using ")?
                .1
                .strip_suffix(" backend")
        })
        .unwrap_or("CPU")
}

/// The version from `whisper.cpp version: 1.9.6`.
fn version(stdout: &str) -> Option<String> {
    stdout.lines().find_map(|line| {
        let version = line.trim().strip_prefix("whisper.cpp version:")?.trim();
        (!version.is_empty()).then(|| version.to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const STDERR: &str = "\
whisper_backend_init_gpu: device 1: MTL0 (type: 1)
whisper_backend_init_gpu: found GPU device 1: MTL0 (type: 1, cnt: 0)
whisper_backend_init_gpu: using MTL0 backend
main: processing '-' (93867 samples, 5.9 sec), 4 threads, 1 processors, 1 beams + best of 1, lang = nn, task = transcribe, timestamps = 0 ...

whisper_print_timings:     load time =  1708.28 ms
whisper_print_timings:     fallbacks =   1 p /   2 h
whisper_print_timings:      mel time =     5.97 ms
whisper_print_timings:   sample time =    15.64 ms /     1 runs (    15.64 ms per run)
whisper_print_timings:   encode time =  1088.61 ms /     1 runs (  1088.61 ms per run)
whisper_print_timings:   decode time =  2045.60 ms /    34 runs (    60.16 ms per run)
whisper_print_timings:   batchd time =   308.67 ms /     4 runs (    77.17 ms per run)
whisper_print_timings:   prompt time =     0.10 ms /     1 runs (     0.10 ms per run)
whisper_print_timings:    total time =  5347.23 ms
";

    fn request(decoding: Decoding, prompt: &str) -> Request<'_> {
        Request {
            model: Path::new("/models/ggml-model.bin"),
            language: Language::Nynorsk,
            prompt,
            decoding,
        }
    }

    fn strings(args: &[OsString]) -> Vec<&str> {
        args.iter().map(|arg| arg.to_str().unwrap()).collect()
    }

    #[test]
    fn greedy_and_beam_search_state_beam_size_and_best_of() {
        let greedy = arguments(&request(Decoding::Greedy, ""));
        assert_eq!(
            strings(&greedy),
            [
                "--model",
                "/models/ggml-model.bin",
                "--language",
                "nn",
                "--beam-size",
                "1",
                "--best-of",
                "1",
                "--no-timestamps",
                "--suppress-nst",
                "--output-txt",
                "--output-file",
                "-",
                "-"
            ]
        );
        let beam = arguments(&request(Decoding::Beam5, ""));
        let beam = strings(&beam);
        assert_eq!(beam[4..8], ["--beam-size", "5", "--best-of", "1"]);
    }

    #[test]
    fn a_prompt_is_carried_into_every_window() {
        let args = arguments(&request(Decoding::Greedy, "Vi merga pull-requesten."));
        let args = strings(&args);
        assert_eq!(
            args[10..13],
            [
                "--prompt",
                "Vi merga pull-requesten.",
                "--carry-initial-prompt"
            ]
        );
        assert_eq!(
            args[args.len() - 4..],
            ["--output-txt", "--output-file", "-", "-"]
        );
    }

    #[test]
    fn bokmal_and_nynorsk_have_their_own_language_codes() {
        assert_eq!(language(Language::Bokmal), "no");
        assert_eq!(language(Language::Nynorsk), "nn");
    }

    #[test]
    fn the_wav_holds_the_samples_unchanged() {
        let samples = [0.0, 0.25, -0.5, 1.0e-7, 0.999];
        let wav = wav(&samples).unwrap();
        let mut reader = hound::WavReader::new(Cursor::new(wav)).unwrap();
        let spec = reader.spec();
        assert_eq!((spec.channels, spec.sample_rate), (1, SAMPLE_RATE));
        let read: Vec<f32> = reader.samples::<f32>().map(Result::unwrap).collect();
        assert_eq!(read, samples);
    }

    #[test]
    fn the_text_is_the_lines_joined() {
        assert_eq!(text("Eg kjem i dag.\n"), "Eg kjem i dag.");
        assert_eq!(
            text("\nFørste vindauge.\n Andre vindauge.\n\n"),
            "Første vindauge. Andre vindauge."
        );
        assert_eq!(text(""), "");
    }

    #[test]
    fn the_time_is_the_stages_without_loading() {
        let (took, fallbacks) = timings(STDERR).unwrap();
        let millis = 5.97 + 15.64 + 1088.61 + 2045.60 + 308.67 + 0.10;
        assert!(
            (took.as_secs_f64() * 1000.0 - millis).abs() < 0.01,
            "{took:?}"
        );
        assert_eq!(fallbacks, 3);
        assert!(timings("error: failed to read audio data\n").is_err());
        assert!(timings("whisper_print_timings:   encode time = fast\n").is_err());
    }

    #[test]
    fn the_device_and_version_are_read() {
        assert_eq!(device(STDERR), "MTL0");
        assert_eq!(device("whisper_backend_init_gpu: no GPU found\n"), "CPU");
        assert_eq!(
            version("whisper.cpp version: 1.9.6\n"),
            Some("1.9.6".to_owned())
        );
        assert_eq!(version("usage: whisper-cli [options]\n"), None);
        assert_eq!(version("whisper.cpp version: \n"), None);
    }

    /// A stand-in for whisper-cli: a shell script that answers `--version`, checks that a WAV came on
    /// standard input, and writes text and timings as the tool does, or fails as it does.
    #[cfg(unix)]
    fn fake_tool(name: &str, run: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("skald-bench-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("whisper-cli");
        let script = format!(
            "#!/bin/sh\n\
             if [ \"$1\" = --version ]; then echo 'whisper.cpp version: 1.9.6'; exit 0; fi\n\
             head -c 4 | grep -q RIFF || {{ echo 'error: no WAV on standard input' >&2; exit 2; }}\n\
             cat > /dev/null\n\
             {run}\n"
        );
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[cfg(unix)]
    #[test]
    fn a_take_goes_through_the_tool() {
        let timings: String = STDERR
            .lines()
            .map(|line| format!("echo '{line}' >&2\n"))
            .collect();
        let path = fake_tool("ok", &format!("printf 'Eg kjem i dag.\\n'\n{timings}"));
        let tool = WhisperCli::new(&path).unwrap();
        assert_eq!(tool.version(), "1.9.6");
        // Longer than a pipe holds, so the take is still being written while the tool runs.
        let samples = vec![0.1f32; 16_000 * 30];
        let run = tool
            .transcribe(&samples, &request(Decoding::Beam5, ""))
            .unwrap();
        assert_eq!(run.text, "Eg kjem i dag.");
        assert_eq!((run.fallbacks, run.device.as_str()), (3, "MTL0"));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_failing_tool_says_why() {
        let path = fake_tool(
            "fails",
            "echo 'error: failed to initialize whisper context' >&2; exit 3",
        );
        let tool = WhisperCli::new(&path).unwrap();
        let error = tool
            .transcribe(&[0.0; 160], &request(Decoding::Greedy, ""))
            .unwrap_err();
        assert!(
            error.contains("error: failed to initialize whisper context"),
            "{error}"
        );
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
        assert!(WhisperCli::new(Path::new("/nonexistent/whisper-cli")).is_err());
    }
}
