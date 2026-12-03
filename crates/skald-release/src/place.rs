//! Whether this Skald can replace itself where it lies (D-99), and the hidden folder beside it where an update
//! is staged.

use std::path::{Path, PathBuf};

use crate::install::Install;
use crate::keys::Keys;
use crate::version::Version;

/// Set by the release workflow when it builds Skald; a build from the source has it unset.
pub const RELEASED: bool = option_env!("SKALD_RELEASE_BUILD").is_some();

/// The folder beside the installed build where an update is downloaded, unpacked and staged. On the same
/// volume, so the swap is a rename; hidden, so Finder and a file manager do not show it.
const STAGE: &str = ".skald-update";

/// A Skald that can replace itself: what is replaced, and where its update is staged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// `Skald.app` on macOS.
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
    /// Not a build this system's updater replaces: on macOS, a program outside `Skald.app`.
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
        let installed = match os {
            "macos" => bundle_of(program).ok_or(Fixed::Unsupported)?,
            _ => return Err(Fixed::Unsupported),
        };
        if installed.to_string_lossy().contains("/AppTranslocation/") {
            return Err(Fixed::Translocated);
        }
        let folder = installed.parent().ok_or(Fixed::Unsupported)?;
        // The folder takes the swap; the build's own folders are emptied when the old build is deleted.
        let inside = [
            installed.clone(),
            installed.join("Contents"),
            installed.join("Contents/MacOS"),
        ];
        if !writable(folder) || !inside.iter().all(|path| writable(path)) {
            return Err(Fixed::ReadOnly);
        }
        Ok(Self::at(installed, os))
    }

    /// `installed` with its stage beside it.
    pub(crate) fn at(installed: PathBuf, os: &'static str) -> Self {
        let stage = installed.with_file_name(STAGE);
        Self {
            installed,
            stage,
            os,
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

    /// What a staged build, or the old one after a swap, is kept as.
    pub(crate) fn staged(&self) -> PathBuf {
        self.stage
            .join(self.installed.file_name().unwrap_or_default())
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

#[cfg(not(unix))]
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
        for os in ["windows", "linux"] {
            assert_eq!(
                Target::of(
                    Path::new("/opt/skald/skald"),
                    os,
                    true,
                    &keys(),
                    Install::Other,
                    anywhere
                ),
                Err(Fixed::Unsupported)
            );
        }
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
