//! Whether this Skald can replace itself where it lies (D-99), and the folder where its update is staged: beside
//! `Skald.app` on macOS, inside the installed folder on Windows and Linux.

use std::path::{Path, PathBuf};

use crate::install::Install;
use crate::keys::Keys;
use crate::version::Version;

/// Set by the release workflow when it builds Skald; a build from the source has it unset.
pub const RELEASED: bool = option_env!("SKALD_RELEASE_BUILD").is_some();

/// Where an update is downloaded, unpacked and staged. On the installed build's volume, so the swap is made of
/// renames; its leading dot hides it in Finder and a Linux file manager.
const STAGE: &str = ".skald-update";

/// A Skald that can replace itself: what is replaced, and where its update is staged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// `Skald.app` on macOS; the folder of `skald.exe` on Windows; on Linux the prefix the binary lies in,
    /// as `~/.local` for `~/.local/bin/skald`.
    pub(crate) installed: PathBuf,
    pub(crate) stage: PathBuf,
    pub(crate) os: &'static str,
}

/// Why a Skald does not update itself. A package manager's install and a build from the source are the
/// common cases, and Om then shows how to update by hand (D-98).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fixed {
    /// Not built by the release workflow.
    NotReleased,
    /// This build trusts no update signing key.
    NoKey,
    /// A package manager installed it and updates it.
    PackageManager,
    /// Not a build this system's updater replaces: on macOS a program outside `Skald.app`, on Windows a program
    /// not named `skald.exe`, on Linux one outside a `bin` folder, or a system the release has no archive for.
    Unsupported,
    /// macOS runs it from a read-only copy because it was opened from where it was downloaded.
    Translocated,
    /// The user cannot write where it lies.
    ReadOnly,
}

impl std::fmt::Display for Fixed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotReleased => "not built by the release workflow",
            Self::NoKey => "this build trusts no update signing key",
            Self::PackageManager => "a package manager installed it",
            Self::Unsupported => "not a build this system's updater can replace",
            Self::Translocated => "macOS runs it from a read-only copy (App Translocation)",
            Self::ReadOnly => "the folder it lies in cannot be written",
        })
    }
}

impl Target {
    /// For the program running now.
    pub fn find(keys: &Keys) -> Result<Self, Fixed> {
        // The Windows zip and the Linux tarball are built for x86-64 alone; the Mac zip holds both.
        if std::env::consts::OS != "macos" && std::env::consts::ARCH != "x86_64" {
            return Err(Fixed::Unsupported);
        }
        let program = std::env::current_exe().map_err(|_| Fixed::Unsupported)?;
        Self::of(
            &program,
            std::env::consts::OS,
            RELEASED,
            keys,
            Install::find(),
            writable,
        )
    }

    /// From where the program lies, on the system `os` names as `std::env::consts::OS` does. `writable`
    /// answers whether the user can write a folder.
    pub fn of(
        program: &Path,
        os: &'static str,
        released: bool,
        keys: &Keys,
        install: Install,
        writable: impl Fn(&Path) -> bool,
    ) -> Result<Self, Fixed> {
        if !released {
            return Err(Fixed::NotReleased);
        }
        if keys.is_empty() {
            return Err(Fixed::NoKey);
        }
        if install != Install::Other {
            return Err(Fixed::PackageManager);
        }
        let (installed, written) = match os {
            "macos" => {
                let installed = bundle_of(program).ok_or(Fixed::Unsupported)?;
                if installed.to_string_lossy().contains("/AppTranslocation/") {
                    return Err(Fixed::Translocated);
                }
                let folder = installed.parent().ok_or(Fixed::Unsupported)?;
                // The folder takes the swap; the build's own folders are emptied when the old build is deleted.
                let written = vec![
                    folder.to_path_buf(),
                    installed.clone(),
                    installed.join("Contents"),
                    installed.join("Contents/MacOS"),
                ];
                (installed, written)
            }
            "windows" => {
                let named = program
                    .file_name()
                    .is_some_and(|name| name.eq_ignore_ascii_case("skald.exe"));
                let folder = program.parent().filter(|_| named);
                let folder = folder.ok_or(Fixed::Unsupported)?.to_path_buf();
                (folder.clone(), vec![folder])
            }
            "linux" => {
                let bin = program.parent().ok_or(Fixed::Unsupported)?;
                let prefix = bin
                    .parent()
                    .filter(|_| bin.file_name().is_some_and(|name| name == "bin"))
                    .ok_or(Fixed::Unsupported)?;
                if prefix.starts_with("/usr") {
                    return Err(Fixed::PackageManager);
                }
                (
                    prefix.to_path_buf(),
                    vec![prefix.to_path_buf(), bin.to_path_buf()],
                )
            }
            _ => return Err(Fixed::Unsupported),
        };
        if !written.iter().all(|path| writable(path)) {
            return Err(Fixed::ReadOnly);
        }
        Ok(Self::at(installed, os))
    }

    /// `installed` with its stage: beside a Mac bundle, which must hold nothing but the bundle's own files;
    /// inside the installed folder elsewhere, since that is where the user can write.
    pub(crate) fn at(installed: PathBuf, os: &'static str) -> Self {
        let stage = match os {
            "macos" => installed.with_file_name(STAGE),
            _ => installed.join(STAGE),
        };
        Self {
            installed,
            stage,
            os,
        }
    }

    /// What starts the installed build: the bundle on macOS, the executable elsewhere.
    pub fn program(&self) -> PathBuf {
        match self.os {
            "macos" => self.installed.clone(),
            _ => self.installed.join(self.program_inside()),
        }
    }

    /// The executable's place within a Windows or Linux build.
    pub(crate) fn program_inside(&self) -> PathBuf {
        match self.os {
            "windows" => PathBuf::from("skald.exe"),
            _ => ["bin", "skald"].iter().collect(),
        }
    }

    pub fn installed(&self) -> &Path {
        &self.installed
    }

    pub(crate) fn downloads(&self) -> PathBuf {
        self.stage.join("download")
    }

    pub(crate) fn unpacked(&self) -> PathBuf {
        self.stage.join("unpacked")
    }

    /// What a staged build is kept as. On macOS the old bundle takes its place after a swap; elsewhere the
    /// staged files are laid out as in the installed folder.
    pub(crate) fn staged(&self) -> PathBuf {
        match self.os {
            "macos" => self
                .stage
                .join(self.installed.file_name().unwrap_or_default()),
            _ => self.stage.join("new"),
        }
    }

    /// On Windows and Linux, where the files a swap replaced are kept until the new build has started.
    pub(crate) fn old(&self) -> PathBuf {
        self.stage.join("old")
    }

    /// On Windows and Linux, the staged build's version, written once it is checked.
    pub(crate) fn version_file(&self) -> PathBuf {
        self.stage.join("version")
    }

    /// On Windows and Linux, the record of a swap under way, so a start can finish one cut short.
    pub(crate) fn record(&self) -> PathBuf {
        self.stage.join("swapping")
    }

    /// This system's archive of `version`, as the release names it.
    pub(crate) fn archive(&self, version: &Version) -> String {
        archive(version, self.os)
    }
}

/// The release's archive for the system `os` names: the Mac zip, the Windows zip or the Linux tarball.
pub(crate) fn archive(version: &Version, os: &str) -> String {
    match os {
        "macos" => format!("Skald-{version}.zip"),
        "windows" => format!("skald-{version}-windows-x86_64.zip"),
        _ => format!("skald-{version}-linux-x86_64.tar.gz"),
    }
}

/// `Skald.app` for a program at `Skald.app/Contents/MacOS/skald`, whatever the bundle is named.
fn bundle_of(program: &Path) -> Option<PathBuf> {
    let macos = program.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let named = |path: &Path, name: &str| path.file_name().is_some_and(|file| file == name);
    let is_app = bundle
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("app"));
    (named(macos, "MacOS") && named(contents, "Contents") && is_app).then(|| bundle.to_path_buf())
}

/// Whether the user may write `path`, as the system decides it for this process.
#[cfg(unix)]
fn writable(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(path) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: a NUL-terminated path that lives through the call.
    unsafe { libc::access(path.as_ptr(), libc::W_OK) == 0 }
}

/// Whether the user may write `path`. Under Program Files or Windows' own folder never, even for an
/// administrator: no place for a program that replaces itself. Elsewhere the folder's attributes answer, and
/// creating the stage is the true test.
#[cfg(windows)]
fn writable(path: &Path) -> bool {
    let lower = |path: &Path| path.to_string_lossy().to_lowercase();
    let folder = |path: &Path| format!("{}\\", lower(path).trim_end_matches('\\'));
    let inside = folder(path);
    let mut system = [
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
        "SystemRoot",
    ]
    .into_iter()
    .filter_map(std::env::var_os);
    if system.any(|root| inside.starts_with(&folder(Path::new(&root)))) {
        return false;
    }
    std::fs::metadata(path).is_ok_and(|meta| meta.is_dir() && !meta.permissions().readonly())
}

#[cfg(not(any(unix, windows)))]
fn writable(_: &Path) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::tests::{listed, pair};

    const APP: &str = "/Applications/Skald.app/Contents/MacOS/skald";

    fn keys() -> Keys {
        listed(&[&pair(1)])
    }

    fn anywhere(_: &Path) -> bool {
        true
    }

    #[test]
    fn a_released_bundle_unpacked_by_hand_where_the_user_writes_updates_itself() {
        let target = Target::of(
            Path::new(APP),
            "macos",
            true,
            &keys(),
            Install::Other,
            anywhere,
        )
        .unwrap();
        assert_eq!(target.installed(), Path::new("/Applications/Skald.app"));
        assert_eq!(target.stage, Path::new("/Applications/.skald-update"));
        assert_eq!(
            target.staged(),
            Path::new("/Applications/.skald-update/Skald.app")
        );
        assert_eq!(
            target.stage.parent(),
            target.installed.parent(),
            "beside it, so the swap never crosses a volume"
        );
        let home = Path::new("/Users/kari/Applications/Skald.app/Contents/MacOS/skald");
        assert!(Target::of(home, "macos", true, &keys(), Install::Other, anywhere).is_ok());
    }

    #[test]
    fn every_other_build_keeps_the_notice() {
        let of = |program: &str,
                  released: bool,
                  keys: &Keys,
                  install: Install,
                  writable: fn(&Path) -> bool| {
            Target::of(
                Path::new(program),
                "macos",
                released,
                keys,
                install,
                writable,
            )
            .unwrap_err()
        };
        assert_eq!(
            of(APP, false, &keys(), Install::Other, anywhere),
            Fixed::NotReleased
        );
        assert_eq!(
            of(APP, true, &Keys::default(), Install::Other, anywhere),
            Fixed::NoKey
        );
        assert_eq!(
            of(APP, true, &keys(), Install::Homebrew, anywhere),
            Fixed::PackageManager
        );
        assert_eq!(
            of(
                "/Users/kari/src/skald/target/release/skald",
                true,
                &keys(),
                Install::Other,
                anywhere
            ),
            Fixed::Unsupported,
            "outside a bundle"
        );
        assert_eq!(
            of(
                "/private/var/folders/x/AppTranslocation/1234/d/Skald.app/Contents/MacOS/skald",
                true,
                &keys(),
                Install::Other,
                anywhere
            ),
            Fixed::Translocated
        );
        assert_eq!(
            of(APP, true, &keys(), Install::Other, |path| path
                != Path::new("/Applications")),
            Fixed::ReadOnly,
            "a folder the user cannot write"
        );
        assert_eq!(
            of(APP, true, &keys(), Install::Other, |path| !path
                .ends_with("Contents/MacOS")),
            Fixed::ReadOnly,
            "a bundle another user owns"
        );
        assert_eq!(
            Target::of(
                Path::new("/opt/skald/skald"),
                "freebsd",
                true,
                &keys(),
                Install::Other,
                anywhere
            ),
            Err(Fixed::Unsupported)
        );
    }

    fn on(os: &'static str, program: &str, writable: fn(&Path) -> bool) -> Result<Target, Fixed> {
        Target::of(
            Path::new(program),
            os,
            true,
            &keys(),
            Install::Other,
            writable,
        )
    }

    #[test]
    fn a_windows_folder_unpacked_by_hand_updates_itself_with_its_stage_inside() {
        let target = on("windows", "/Users/kari/Skald/skald.exe", anywhere).unwrap();
        assert_eq!(target.installed(), Path::new("/Users/kari/Skald"));
        assert_eq!(target.stage, Path::new("/Users/kari/Skald/.skald-update"));
        assert_eq!(target.staged(), target.stage.join("new"));
        assert_eq!(target.program(), Path::new("/Users/kari/Skald/skald.exe"));
        assert!(on("windows", "/Users/kari/Skald/SKALD.EXE", anywhere).is_ok());
        assert_eq!(
            on("windows", "/Users/kari/Skald/other.exe", anywhere),
            Err(Fixed::Unsupported)
        );
        assert_eq!(
            on("windows", "/Users/kari/Skald/skald.exe", |_| false),
            Err(Fixed::ReadOnly)
        );
    }

    #[test]
    fn the_windows_setups_folder_updates_itself_with_its_stage_inside() {
        let folder = "C:/Users/kari/AppData/Local/Programs/Skald";
        let target = on("windows", &format!("{folder}/skald.exe"), anywhere).unwrap();
        assert_eq!(target.installed(), Path::new(folder));
        assert_eq!(target.stage, Path::new(folder).join(".skald-update"));
    }

    /// The setup installs for the user alone, into a folder of the user's own, which no rule for Program Files
    /// or Windows' own folder keeps from being written.
    #[test]
    #[cfg(windows)]
    fn the_windows_setups_folder_can_be_written() {
        let local = std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA is set on Windows");
        let folder = Path::new(&local)
            .join("Programs")
            .join(format!("icebit-skald-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let answer = writable(&folder);
        std::fs::remove_dir(&folder).unwrap();
        assert!(answer, "{} can be written", folder.display());
        let programs = std::env::var_os("ProgramFiles").expect("ProgramFiles is set on Windows");
        assert!(!writable(Path::new(&programs)));
    }

    #[test]
    fn a_linux_tarball_updates_itself_under_the_binarys_prefix_but_never_under_usr() {
        let target = on("linux", "/home/kari/.local/bin/skald", anywhere).unwrap();
        assert_eq!(target.installed(), Path::new("/home/kari/.local"));
        assert_eq!(target.stage, Path::new("/home/kari/.local/.skald-update"));
        assert_eq!(target.program(), Path::new("/home/kari/.local/bin/skald"));
        let in_place = "/home/kari/Nedlastinger/skald-0.1.1-linux-x86_64/usr/bin/skald";
        assert_eq!(
            on("linux", in_place, anywhere).unwrap().installed(),
            Path::new("/home/kari/Nedlastinger/skald-0.1.1-linux-x86_64/usr")
        );
        for system in ["/usr/bin/skald", "/usr/local/bin/skald"] {
            assert_eq!(on("linux", system, anywhere), Err(Fixed::PackageManager));
        }
        assert_eq!(
            on("linux", "/home/kari/apps/skald", anywhere),
            Err(Fixed::Unsupported),
            "outside a bin folder"
        );
        assert_eq!(
            on("linux", "/home/kari/.local/bin/skald", |path| !path
                .ends_with("bin")),
            Err(Fixed::ReadOnly)
        );
        assert_eq!(
            on("linux", "/home/kari/.local/bin/skald", |path| path
                .ends_with("bin")),
            Err(Fixed::ReadOnly),
            "a prefix the user cannot write"
        );
    }

    #[test]
    fn each_system_has_its_archive() {
        let version: Version = "0.1.1".parse().unwrap();
        assert_eq!(archive(&version, "macos"), "Skald-0.1.1.zip");
        assert_eq!(
            archive(&version, "windows"),
            "skald-0.1.1-windows-x86_64.zip"
        );
        assert_eq!(
            archive(&version, "linux"),
            "skald-0.1.1-linux-x86_64.tar.gz"
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_system_answers_whether_a_folder_can_be_written() {
        assert!(writable(&std::env::temp_dir()));
        assert!(!writable(Path::new("/")));
        assert!(!writable(Path::new("/no/such/folder")));
    }
}
