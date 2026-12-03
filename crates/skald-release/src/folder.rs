//! The update of a Skald that is a folder of files rather than a bundle (D-99): the Windows zip's folder, and the
//! files the Linux tarball laid under the binary's prefix. The system's `tar` unpacks the archive, the unpacked
//! program must answer `--version` with the offered version, and the files are staged in the stage's `new`,
//! laid out as in the installed folder.
//!
//! The swap renames each installed file aside into the stage's `old` and the staged file into its place. Windows
//! lets a running program and its loaded modules be renamed, though not deleted, and Linux keeps a renamed file
//! for the process that has it open, so the quitting Skald can swap itself. The renames are written down first,
//! so a start that finds a swap cut short finishes it, or undoes it when it cannot. The old files are deleted
//! once the new build has started.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::place::{Target, archive};
use crate::update::{Error, Staged, disk};
use crate::version::Version;

/// How long the unpacked program has to answer `--version`.
const ANSWER_WITHIN: Duration = Duration::from_secs(20);

/// Unpacks `archive`, checks that its program says `version` as `says` hears it, and stages its files.
pub(crate) fn unpack(
    target: &Target,
    archive: &Path,
    version: &Version,
    says: impl Fn(&Path) -> Result<String, Error>,
) -> Result<Staged, Error> {
    let unpacked = target.unpacked();
    let _ = fs::remove_dir_all(&unpacked);
    fs::create_dir_all(&unpacked).map_err(disk(&unpacked))?;
    let output = Command::new(tar())
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(&unpacked)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| Error::Unpack(format!("tar: {error}")))?;
    if !output.status.success() {
        return Err(Error::Unpack(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ));
    }
    let root = root_of(target, &unpacked, version)?;
    let program = root.join(target.program_inside());
    if !program.is_file() {
        return Err(Error::Unpack(format!(
            "it holds no {}",
            target.program_inside().display()
        )));
    }
    let said = says(&program)?;
    let found = said.strip_prefix("skald ").unwrap_or(&said);
    if found != version.to_string() {
        return Err(Error::Version {
            offered: version.to_string(),
            found: found.to_string(),
        });
    }
    discard(target);
    let staged = target.staged();
    fs::create_dir_all(&target.stage).map_err(disk(&target.stage))?;
    fs::rename(&root, &staged).map_err(disk(&staged))?;
    // Written last, so a stage cut short before it is no staged build.
    let file = target.version_file();
    fs::write(&file, version.to_string()).map_err(disk(&file))?;
    Ok(Staged {
        version: version.clone(),
        path: staged,
    })
}

/// The folder in what was unpacked that is laid out as the installed folder: the zip's top on Windows; on
/// Linux the `usr` inside the tarball's one folder, named for the archive.
fn root_of(target: &Target, unpacked: &Path, version: &Version) -> Result<PathBuf, Error> {
    if target.os == "windows" {
        return Ok(unpacked.to_path_buf());
    }
    let name = archive(version, target.os);
    let folder = name.trim_end_matches(".tar.gz");
    let held: Vec<String> = fs::read_dir(unpacked)
        .map_err(disk(unpacked))?
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    if held != [folder] {
        return Err(Error::Unpack(format!(
            "it holds {held:?}, not {folder} alone"
        )));
    }
    Ok(unpacked.join(folder).join("usr"))
}

/// The system's own `tar`, which on Windows also reads a zip.
fn tar() -> PathBuf {
    if cfg!(windows)
        && let Some(root) = std::env::var_os("SystemRoot")
    {
        return Path::new(&root).join("System32").join("tar.exe");
    }
    PathBuf::from("tar")
}

/// What `program --version` prints, trimmed. It gets no input and a short while to answer.
pub(crate) fn version_said(program: &Path) -> Result<String, Error> {
    let failed =
        |reason: String| Error::Unpack(format!("{} --version: {reason}", program.display()));
    let mut child = Command::new(program)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| failed(error.to_string()))?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() < ANSWER_WITHIN => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(failed("no answer".into()));
            }
            Err(error) => return Err(failed(error.to_string())),
        }
    }
    let mut said = String::new();
    if let Some(mut out) = child.stdout.take() {
        out.read_to_string(&mut said)
            .map_err(|error| failed(error.to_string()))?;
    }
    Ok(said.trim().to_string())
}

/// The staged build, where it is newer than `running`, or where a swap of it was cut short and must be
/// finished whatever this build is.
pub(crate) fn pending(target: &Target, running: &Version) -> Option<Staged> {
    let version = staged_version(target)?;
    let cut_short = target.record().exists();
    (cut_short || (version > *running && target.staged().is_dir())).then(|| Staged {
        version,
        path: target.staged(),
    })
}

fn staged_version(target: &Target) -> Option<Version> {
    fs::read_to_string(target.version_file())
        .ok()?
        .trim()
        .parse()
        .ok()
}

/// Puts the staged files in place of the installed ones, or finishes a swap cut short. A rename that fails
/// undoes those made before it; what cannot be undone stays written down for the next start.
pub(crate) fn swap(target: &Target, staged: &Staged) -> Result<(), Error> {
    let steps = match read_record(target) {
        Some(steps) => steps,
        None => {
            let found = staged_version(target).map(|version| version.to_string());
            if found.as_deref() != Some(&staged.version.to_string()) {
                return Err(Error::Version {
                    offered: staged.version.to_string(),
                    found: found.unwrap_or_default(),
                });
            }
            let old = target.old();
            let _ = fs::remove_dir_all(&old);
            if old.exists() {
                return Err(Error::Disk(format!(
                    "{} is still there from the update before",
                    old.display()
                )));
            }
            let steps = plan(target)?;
            write_record(target, &steps)?;
            steps
        }
    };
    for (done, step) in steps.iter().enumerate() {
        if let Err(error) = step.forward(target) {
            let undone = steps[..=done]
                .iter()
                .rev()
                .try_for_each(|step| step.back(target));
            if undone.is_ok() {
                let _ = fs::remove_file(target.record());
            }
            return Err(error);
        }
    }
    let _ = fs::remove_file(target.record());
    let _ = fs::remove_file(target.version_file());
    let _ = fs::remove_dir_all(target.staged());
    Ok(())
}

/// Deletes what an earlier update left in the stage: the replaced files, the staged build when it is not newer
/// than `running`, and a download or an unpacking cut short. A swap still written down is left for the start
/// to finish, or undone where no staged version says what it was. Whether files replaced by an update were
/// found, so the first start after one can say so.
pub(crate) fn tidy(target: &Target, running: &Version) -> bool {
    let _ = fs::remove_dir_all(target.downloads());
    let _ = fs::remove_dir_all(target.unpacked());
    if let Some(steps) = read_record(target) {
        let undone = staged_version(target).is_none()
            && steps
                .iter()
                .rev()
                .try_for_each(|step| step.back(target))
                .is_ok();
        if undone {
            let _ = fs::remove_file(target.record());
        }
        return false;
    }
    if pending(target, running).is_none() {
        discard(target);
    }
    let old = target.old();
    let updated = old.exists();
    let _ = fs::remove_dir_all(&old);
    let _ = fs::remove_dir(&target.stage);
    updated
}

/// Deletes the staged build.
pub(crate) fn discard(target: &Target) {
    let _ = fs::remove_file(target.version_file());
    let _ = fs::remove_dir_all(target.staged());
    let _ = fs::remove_dir(&target.stage);
}

/// One file's part of a swap.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Step {
    kind: Kind,
    /// Its place within the installed folder.
    file: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// The installed file goes aside and the staged one takes its place.
    Replace,
    /// The staged file is new to the installed folder.
    Add,
    /// The installed file goes aside with nothing in its place: a Windows module the new build does not carry,
    /// which ggml would otherwise load beside the new ones.
    Remove,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Self::Replace => "replace",
            Self::Add => "add",
            Self::Remove => "remove",
        }
    }

    fn from_word(word: &str) -> Option<Self> {
        [Self::Replace, Self::Add, Self::Remove]
            .into_iter()
            .find(|kind| kind.word() == word)
    }
}

impl Step {
    fn places(&self, target: &Target) -> (PathBuf, PathBuf, PathBuf) {
        (
            target.installed.join(&self.file),
            target.staged().join(&self.file),
            target.old().join(&self.file),
        )
    }

    /// Takes the step, or what of it a swap cut short left undone.
    fn forward(&self, target: &Target) -> Result<(), Error> {
        let (installed, new, old) = self.places(target);
        match self.kind {
            Kind::Replace if there(&new) => {
                if there(&installed) {
                    // Set aside already, yet still installed: renaming the new file in would lose the old one.
                    if there(&old) {
                        return Err(Error::Disk(format!(
                            "{} is in the way of {}",
                            old.display(),
                            installed.display()
                        )));
                    }
                    rename(&installed, &old)?;
                }
                rename(&new, &installed)
            }
            Kind::Add if there(&new) => rename(&new, &installed),
            Kind::Remove if there(&installed) && !there(&old) => rename(&installed, &old),
            _ => Ok(()),
        }
    }

    /// Undoes what of the step was taken.
    fn back(&self, target: &Target) -> Result<(), Error> {
        let (installed, new, old) = self.places(target);
        if matches!(self.kind, Kind::Replace | Kind::Add) && !there(&new) && there(&installed) {
            rename(&installed, &new)?;
        }
        if matches!(self.kind, Kind::Replace | Kind::Remove) && there(&old) && !there(&installed) {
            rename(&old, &installed)?;
        }
        Ok(())
    }
}

/// The steps that put the staged files in place, the program last.
///
/// On Linux a file of the tarball takes part only where the installed folder has it already, the program
/// always: a binary copied alone into `~/.local/bin` stays alone, and nothing is added to the user's
/// `~/.local/share`.
fn plan(target: &Target) -> Result<Vec<Step>, Error> {
    let staged = target.staged();
    let program = target.program_inside();
    let mut files = Vec::new();
    files_under(&staged, Path::new(""), &mut files)?;
    files.sort_by_key(|file| (*file == program, file.clone()));
    let mut steps = Vec::new();
    for file in &files {
        let kind = if there(&target.installed.join(file)) {
            Kind::Replace
        } else if target.os == "windows" || *file == program {
            Kind::Add
        } else {
            continue;
        };
        steps.push(Step {
            kind,
            file: file.clone(),
        });
    }
    if target.os == "windows" {
        let installed = &target.installed;
        for entry in fs::read_dir(installed).map_err(disk(installed))?.flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let module = (name.starts_with("ggml") || name.starts_with("transcribe"))
                && name.ends_with(".dll");
            let file = PathBuf::from(entry.file_name());
            if module && entry.path().is_file() && !files.contains(&file) {
                steps.insert(
                    0,
                    Step {
                        kind: Kind::Remove,
                        file,
                    },
                );
            }
        }
    }
    Ok(steps)
}

/// Every file under `root`, by its place within it.
fn files_under(root: &Path, within: &Path, into: &mut Vec<PathBuf>) -> Result<(), Error> {
    let folder = root.join(within);
    for entry in fs::read_dir(&folder).map_err(disk(&folder))?.flatten() {
        let file = within.join(entry.file_name());
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            files_under(root, &file, into)?;
        } else {
            into.push(file);
        }
    }
    Ok(())
}

/// Writes the steps down whole before the first rename: to a file beside, made durable, then renamed into
/// place.
fn write_record(target: &Target, steps: &[Step]) -> Result<(), Error> {
    let text: String = steps
        .iter()
        .map(|step| {
            let parts: Vec<_> = step
                .file
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect();
            format!("{}\t{}\n", step.kind.word(), parts.join("/"))
        })
        .collect();
    let record = target.record();
    let written = record.with_extension("new");
    let mut file = File::create(&written).map_err(disk(&written))?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(disk(&written))?;
    fs::rename(&written, &record).map_err(disk(&record))
}

fn read_record(target: &Target) -> Option<Vec<Step>> {
    let text = fs::read_to_string(target.record()).ok()?;
    let steps = text
        .lines()
        .filter_map(|line| {
            let (word, file) = line.split_once('\t')?;
            Some(Step {
                kind: Kind::from_word(word)?,
                file: file.split('/').collect(),
            })
        })
        .collect();
    Some(steps)
}

/// Whether anything is at `path`, a link included.
fn there(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn rename(from: &Path, to: &Path) -> Result<(), Error> {
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder).map_err(disk(folder))?;
    }
    fs::rename(from, to).map_err(|error| {
        Error::Disk(format!(
            "{} could not be moved to {}: {error}",
            from.display(),
            to.display()
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::tests::Scratch;

    fn v(version: &str) -> Version {
        version.parse().unwrap()
    }

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_default()
    }

    /// A Linux prefix holding 0.1.1's binary and desktop entry, and 0.1.2 staged with its whole tree.
    fn linux(scratch: &Scratch) -> (Target, Staged) {
        let target = Target::at(scratch.0.join("local"), "linux");
        write(&target.installed.join("bin/skald"), "0.1.1");
        write(
            &target
                .installed
                .join("share/applications/app.icebit.skald.desktop"),
            "entry 0.1.1",
        );
        write(&target.installed.join("share/other/kept"), "not Skald's");
        let new = target.staged();
        write(&new.join("bin/skald"), "0.1.2");
        write(
            &new.join("share/applications/app.icebit.skald.desktop"),
            "entry 0.1.2",
        );
        write(&new.join("share/doc/skald/README.md"), "readme 0.1.2");
        write(&target.version_file(), "0.1.2");
        let staged = pending(&target, &v("0.1.1")).unwrap();
        (target, staged)
    }

    /// A Windows folder holding 0.1.1 with a CPU module 0.1.2 no longer carries, and 0.1.2 staged.
    fn windows(scratch: &Scratch) -> (Target, Staged) {
        let target = Target::at(scratch.0.join("Skald"), "windows");
        for file in [
            "skald.exe",
            "ggml.dll",
            "ggml-cpu-haswell.dll",
            "README.txt",
        ] {
            write(&target.installed.join(file), &format!("{file} 0.1.1"));
        }
        write(&target.installed.join("notes.txt"), "the user's");
        for file in ["skald.exe", "ggml.dll", "ggml-cpu-zen4.dll", "README.txt"] {
            write(&target.staged().join(file), &format!("{file} 0.1.2"));
        }
        write(&target.version_file(), "0.1.2");
        let staged = pending(&target, &v("0.1.1")).unwrap();
        (target, staged)
    }

    #[test]
    fn linux_replaces_the_files_it_has_and_adds_none_but_the_program() {
        let scratch = Scratch::new("linux-swap");
        let (target, staged) = linux(&scratch);
        swap(&target, &staged).unwrap();
        let installed = &target.installed;
        assert_eq!(read(&installed.join("bin/skald")), "0.1.2");
        assert_eq!(
            read(&installed.join("share/applications/app.icebit.skald.desktop")),
            "entry 0.1.2"
        );
        assert!(
            !installed.join("share/doc/skald/README.md").exists(),
            "nothing added to the user's share"
        );
        assert_eq!(read(&installed.join("share/other/kept")), "not Skald's");
        assert_eq!(
            read(&target.old().join("bin/skald")),
            "0.1.1",
            "kept until the next start"
        );
        assert!(!target.record().exists() && !target.staged().exists());
        assert_eq!(pending(&target, &v("0.1.2")), None);

        assert!(
            tidy(&target, &v("0.1.2")),
            "the first start after the update"
        );
        assert!(!target.stage.exists());
        assert!(!tidy(&target, &v("0.1.2")));
    }

    #[test]
    fn windows_replaces_the_folder_and_moves_a_module_it_no_longer_carries_aside() {
        let scratch = Scratch::new("windows-swap");
        let (target, staged) = windows(&scratch);
        swap(&target, &staged).unwrap();
        let installed = &target.installed;
        assert_eq!(read(&installed.join("skald.exe")), "skald.exe 0.1.2");
        assert_eq!(
            read(&installed.join("ggml-cpu-zen4.dll")),
            "ggml-cpu-zen4.dll 0.1.2"
        );
        assert!(!installed.join("ggml-cpu-haswell.dll").exists());
        assert_eq!(read(&installed.join("notes.txt")), "the user's");
        assert_eq!(
            read(&target.old().join("ggml-cpu-haswell.dll")),
            "ggml-cpu-haswell.dll 0.1.1"
        );
        assert!(tidy(&target, &v("0.1.2")));
        assert_eq!(read(&installed.join("notes.txt")), "the user's");
    }

    /// The setup's uninstaller lies in the folder it installed, beside files an update replaces.
    #[test]
    fn a_folder_the_setup_installed_keeps_its_uninstaller() {
        let scratch = Scratch::new("setup-swap");
        let (target, staged) = windows(&scratch);
        let installed = target.installed.clone();
        for file in ["unins000.exe", "unins000.dat"] {
            write(&installed.join(file), &format!("{file} of the setup"));
        }
        swap(&target, &staged).unwrap();
        assert_eq!(read(&installed.join("skald.exe")), "skald.exe 0.1.2");
        assert!(tidy(&target, &v("0.1.2")));
        assert!(!target.stage.exists());
        for file in ["unins000.exe", "unins000.dat"] {
            assert_eq!(read(&installed.join(file)), format!("{file} of the setup"));
        }
    }

    #[test]
    fn the_program_is_swapped_last() {
        let scratch = Scratch::new("order");
        let (target, _) = windows(&scratch);
        let steps = plan(&target).unwrap();
        assert_eq!(steps[0].kind, Kind::Remove);
        assert_eq!(steps.last().unwrap().file, Path::new("skald.exe"));
    }

    #[test]
    fn a_swap_cut_short_is_finished_by_the_next_start_whatever_build_starts() {
        for done in 0..3 {
            let scratch = Scratch::new("cut-short");
            let (target, staged) = linux(&scratch);
            let steps = plan(&target).unwrap();
            write_record(&target, &steps).unwrap();
            for step in &steps[..done] {
                step.forward(&target).unwrap();
            }
            // A step cut short after it moved the old file aside.
            if let Some(step) = steps.get(done) {
                let (installed, _, old) = step.places(&target);
                rename(&installed, &old).unwrap();
            }
            for running in ["0.1.1", "0.1.2"] {
                assert_eq!(
                    pending(&target, &v(running)).map(|staged| staged.version),
                    Some(v("0.1.2")),
                    "{done} steps taken, {running} started"
                );
            }
            assert!(!tidy(&target, &v("0.1.2")), "left for the swap to finish");
            swap(&target, &staged).unwrap();
            assert_eq!(read(&target.installed.join("bin/skald")), "0.1.2");
            assert_eq!(
                read(
                    &target
                        .installed
                        .join("share/applications/app.icebit.skald.desktop")
                ),
                "entry 0.1.2"
            );
            assert_eq!(read(&target.old().join("bin/skald")), "0.1.1");
            assert!(!target.record().exists());
        }
    }

    #[test]
    fn a_swap_cut_short_that_cannot_be_finished_is_undone() {
        let scratch = Scratch::new("undo");
        let (target, staged) = windows(&scratch);
        let steps = plan(&target).unwrap();
        write_record(&target, &steps).unwrap();
        // Cut short after the stale module and the README went aside, and the new README came in.
        steps[0].forward(&target).unwrap();
        steps[1].forward(&target).unwrap();
        // Something stands where the old program must go, so the program's step fails.
        let program = steps.last().unwrap();
        assert_eq!(program.file, Path::new("skald.exe"));
        fs::create_dir_all(target.old().join("skald.exe").join("in the way")).unwrap();
        assert!(swap(&target, &staged).is_err());
        for file in [
            "ggml.dll",
            "ggml-cpu-haswell.dll",
            "README.txt",
            "skald.exe",
        ] {
            assert_eq!(
                read(&target.installed.join(file)),
                format!("{file} 0.1.1"),
                "{file}"
            );
        }
        assert!(!target.installed.join("ggml-cpu-zen4.dll").exists());
        assert_eq!(
            read(&target.staged().join("README.txt")),
            "README.txt 0.1.2"
        );
        assert!(!target.record().exists(), "undone whole");
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_turned_read_only_midway_undoes_the_renames_made_before_it() {
        use std::os::unix::fs::PermissionsExt;
        let scratch = Scratch::new("read-only-midway");
        let (target, staged) = linux(&scratch);
        // The program is swapped last, after the desktop entry.
        let bin = target.installed.join("bin");
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o555)).unwrap();
        let swapped = swap(&target, &staged);
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(matches!(swapped, Err(Error::Disk(_))));
        assert_eq!(read(&bin.join("skald")), "0.1.1");
        let applications = target.installed.join("share/applications");
        assert_eq!(
            read(&applications.join("app.icebit.skald.desktop")),
            "entry 0.1.1",
            "the entry swapped before is put back"
        );
        assert!(!target.record().exists());
        assert_eq!(
            pending(&target, &v("0.1.1")),
            Some(staged.clone()),
            "still staged for the next try"
        );
        swap(&target, &staged).unwrap();
        assert_eq!(read(&target.installed.join("bin/skald")), "0.1.2");
    }

    #[cfg(unix)]
    #[test]
    fn a_record_that_cannot_be_written_stops_the_swap_before_any_rename() {
        use std::os::unix::fs::PermissionsExt;
        let scratch = Scratch::new("no-record");
        let (target, staged) = linux(&scratch);
        // As on a full disk: the one file a swap writes cannot be written.
        fs::set_permissions(&target.stage, fs::Permissions::from_mode(0o555)).unwrap();
        let swapped = swap(&target, &staged);
        fs::set_permissions(&target.stage, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(matches!(swapped, Err(Error::Disk(_))));
        assert_eq!(read(&target.installed.join("bin/skald")), "0.1.1");
        assert_eq!(read(&target.staged().join("bin/skald")), "0.1.2");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_on_another_volume_undoes_the_swap() {
        use std::os::unix::fs::MetadataExt;
        let shm = Path::new("/dev/shm");
        let scratch = Scratch::new("volumes");
        let (target, staged) = linux(&scratch);
        let Ok(elsewhere) = tempdir_in(shm) else {
            return;
        };
        if fs::metadata(shm).unwrap().dev() == fs::metadata(&scratch.0).unwrap().dev() {
            return;
        }
        // The prefix's bin lies on another volume, so the program, swapped last, cannot be renamed into the
        // stage.
        let bin = target.installed.join("bin");
        write(&elsewhere.join("skald"), "0.1.1");
        fs::remove_dir_all(&bin).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &bin).unwrap();
        let swapped = swap(&target, &staged);
        let program = read(&bin.join("skald"));
        let _ = fs::remove_dir_all(&elsewhere);
        assert!(matches!(swapped, Err(Error::Disk(_))));
        assert_eq!(program, "0.1.1");
        assert_eq!(
            read(
                &target
                    .installed
                    .join("share/applications/app.icebit.skald.desktop")
            ),
            "entry 0.1.1",
            "the entry swapped before is put back"
        );
        assert!(!target.record().exists());
    }

    #[cfg(target_os = "linux")]
    fn tempdir_in(root: &Path) -> std::io::Result<PathBuf> {
        let path = root.join(format!("skald-release-{}", std::process::id()));
        fs::create_dir_all(&path)?;
        Ok(path)
    }

    #[test]
    fn a_staged_folder_that_holds_another_version_is_never_swapped_in() {
        let scratch = Scratch::new("another-version");
        let (target, staged) = linux(&scratch);
        write(&target.version_file(), "0.1.1");
        assert!(matches!(swap(&target, &staged), Err(Error::Version { .. })));
        assert_eq!(read(&target.installed.join("bin/skald")), "0.1.1");
    }

    #[test]
    fn only_a_newer_staged_build_is_pending_and_an_older_one_is_deleted() {
        let scratch = Scratch::new("pending");
        let (target, _) = linux(&scratch);
        assert_eq!(pending(&target, &v("0.1.2")), None);
        assert!(!tidy(&target, &v("0.1.2")));
        assert!(!target.stage.exists());
        let kept = Scratch::new("kept");
        let (target, _) = linux(&kept);
        assert!(!tidy(&target, &v("0.1.1")));
        assert!(pending(&target, &v("0.1.1")).is_some(), "kept for the swap");
        fs::remove_file(target.version_file()).unwrap();
        assert_eq!(pending(&target, &v("0.1.1")), None, "a stage cut short");
    }

    /// The tarball's tree for `version`, packed as the release packs it.
    #[cfg(unix)]
    fn tarball(scratch: &Scratch, version: &str, says: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let name = format!("skald-{version}-linux-x86_64");
        let tree = scratch.0.join("tree");
        let program = tree.join(&name).join("usr/bin/skald");
        write(&program, &format!("#!/bin/sh\necho 'skald {says}'\n"));
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        write(
            &tree.join(&name).join("usr/share/skald/hyprland.conf"),
            "bind",
        );
        let archive = scratch.0.join(format!("{name}.tar.gz"));
        let packed = Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(&tree)
            .arg(&name)
            .status()
            .unwrap();
        assert!(packed.success());
        archive
    }

    #[cfg(unix)]
    #[test]
    fn a_tarball_is_unpacked_asked_its_version_and_staged() {
        let scratch = Scratch::new("tarball");
        let target = Target::at(scratch.0.join("local"), "linux");
        write(&target.installed.join("bin/skald"), "0.1.1");
        let archive = tarball(&scratch, "0.1.2", "0.1.2");
        let staged = unpack(&target, &archive, &v("0.1.2"), version_said).unwrap();
        assert_eq!(staged.version, v("0.1.2"));
        assert!(target.staged().join("bin/skald").is_file());
        assert!(target.staged().join("share/skald/hyprland.conf").is_file());
        assert_eq!(pending(&target, &v("0.1.1")), Some(staged));
    }

    #[cfg(unix)]
    #[test]
    fn a_tarball_whose_program_says_another_version_is_never_staged() {
        let scratch = Scratch::new("tarball-version");
        let target = Target::at(scratch.0.join("local"), "linux");
        let archive = tarball(&scratch, "0.1.2", "0.1.1");
        assert!(matches!(
            unpack(&target, &archive, &v("0.1.2"), version_said),
            Err(Error::Version { found, .. }) if found == "0.1.1"
        ));
        assert_eq!(pending(&target, &v("0.1.1")), None);
        let renamed = scratch.0.join("other.tar.gz");
        fs::rename(tarball(&scratch, "0.1.3", "0.1.2"), &renamed).unwrap();
        assert!(
            matches!(
                unpack(&target, &renamed, &v("0.1.2"), version_said),
                Err(Error::Unpack(_))
            ),
            "another release's tree"
        );
    }

    /// The Windows zip, made by the same tar that unpacks it; GNU tar on Linux writes no zip.
    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn a_windows_zip_is_unpacked_and_staged_flat() {
        let scratch = Scratch::new("zip");
        let target = Target::at(scratch.0.join("Skald"), "windows");
        write(&target.installed.join("skald.exe"), "0.1.1");
        let tree = scratch.0.join("tree");
        write(&tree.join("skald.exe"), "0.1.2");
        write(&tree.join("ggml.dll"), "0.1.2");
        let archive = scratch.0.join("skald-0.1.2-windows-x86_64.zip");
        let packed = Command::new(tar())
            .arg("-a")
            .arg("-cf")
            .arg(&archive)
            .arg("-C")
            .arg(&tree)
            .arg("skald.exe")
            .arg("ggml.dll")
            .status()
            .unwrap();
        assert!(packed.success());
        let says = |_: &Path| Ok("skald 0.1.2".to_string());
        let staged = unpack(&target, &archive, &v("0.1.2"), says).unwrap();
        assert_eq!(read(&target.staged().join("ggml.dll")), "0.1.2");
        swap(&target, &staged).unwrap();
        assert_eq!(read(&target.installed.join("skald.exe")), "0.1.2");
        assert_eq!(read(&target.installed.join("ggml.dll")), "0.1.2");
    }

    #[test]
    fn a_record_with_no_staged_version_is_undone_at_the_start() {
        let scratch = Scratch::new("no-version");
        let (target, _) = linux(&scratch);
        let steps = plan(&target).unwrap();
        write_record(&target, &steps).unwrap();
        steps[0].forward(&target).unwrap();
        fs::remove_file(target.version_file()).unwrap();
        assert_eq!(pending(&target, &v("0.1.1")), None);
        assert!(!tidy(&target, &v("0.1.1")));
        assert!(!target.record().exists());
        assert_eq!(
            read(
                &target
                    .installed
                    .join("share/applications/app.icebit.skald.desktop")
            ),
            "entry 0.1.1"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_silent_or_missing_program_says_no_version() {
        use std::os::unix::fs::PermissionsExt;
        let scratch = Scratch::new("silent");
        let program = scratch.0.join("skald");
        write(&program, "#!/bin/sh\nexit 3\n");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(version_said(&program).unwrap(), "");
        assert!(version_said(&scratch.0.join("missing")).is_err());
    }

    /// Started as the running program of the test below, by name.
    #[cfg(windows)]
    #[test]
    #[ignore = "the running program of the test below"]
    fn runs_for_a_while() {
        std::thread::sleep(Duration::from_secs(30));
    }

    /// Windows lets a running program be renamed aside, which the quitting Skald relies on; the old file can be
    /// deleted only once it has ended. This test's own program, copied in, runs as the old Skald.
    #[cfg(windows)]
    #[test]
    fn a_running_program_is_swapped_and_its_old_file_deleted_once_it_has_ended() {
        let scratch = Scratch::new("running");
        let (target, staged) = windows(&scratch);
        let program = target.installed.join("skald.exe");
        fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
        let mut running = Command::new(&program)
            .args(["--ignored", "--exact", "folder::tests::runs_for_a_while"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(running.try_wait().unwrap(), None, "the old program runs");
        swap(&target, &staged).unwrap();
        assert_eq!(read(&target.installed.join("skald.exe")), "skald.exe 0.1.2");
        assert!(
            fs::remove_file(target.old().join("skald.exe")).is_err(),
            "still running"
        );
        running.kill().unwrap();
        running.wait().unwrap();
        // Windows lets go of an ended program's file a moment after it ends.
        let until = Instant::now() + Duration::from_secs(5);
        while target.old().exists() && Instant::now() < until {
            tidy(&target, &v("0.1.2"));
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(!target.old().exists());
    }
}
