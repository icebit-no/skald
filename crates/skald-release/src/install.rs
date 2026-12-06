//! How this Skald was installed, which decides how it is updated: with the package manager that installed it,
//! where Skald can tell, or from the release's page (packaging/ and packaging/RELEASING.md).

use std::path::Path;

/// Where Homebrew keeps what it knows of each cask it installed. Skald ships for Apple Silicon (D-34), whose
/// Homebrew lives in /opt/homebrew; /usr/local is the Intel Mac's.
const CASKROOMS: [&str; 2] = ["/opt/homebrew/Caskroom/skald", "/usr/local/Caskroom/skald"];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Install {
    /// The cask from icebit-no/homebrew-tap: Skald.app in the Applications folder, which Homebrew alone
    /// does not tell apart from the zip unpacked there by hand, so its Caskroom decides.
    Homebrew,
    /// A folder under `scoop\apps\skald`.
    Scoop,
    /// The zip or the tarball unpacked by hand, the Windows setup, run by hand or by winget, skald-bin from the
    /// AUR, or a build from the source.
    #[default]
    Other,
}

impl Install {
    /// For the program running now.
    pub fn find() -> Self {
        match std::env::current_exe() {
            Ok(program) => Self::of(&program, std::env::consts::OS, |path| path.exists()),
            Err(_) => Self::Other,
        }
    }

    /// From where the program lies, on the system `os` names as `std::env::consts::OS` does, and on macOS
    /// whether Homebrew's Caskroom holds Skald, which `exists` answers.
    pub fn of(program: &Path, os: &str, exists: impl Fn(&Path) -> bool) -> Self {
        // Compared as text, so a Windows path is read the same on every system.
        let text = program.to_string_lossy().to_lowercase().replace('\\', "/");
        match os {
            "windows" if text.contains("/scoop/apps/skald/") => Self::Scoop,
            "macos"
                if (text.ends_with(".app/contents/macos/skald")
                    || text == "/opt/homebrew/bin/skald"
                    || text == "/usr/local/bin/skald")
                    && CASKROOMS.iter().any(|caskroom| exists(Path::new(caskroom))) =>
            {
                Self::Homebrew
            }
            _ => Self::Other,
        }
    }

    /// The package manager's name and the command that updates Skald with it; `None` where Skald cannot tell
    /// that one installed it.
    pub fn update(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Homebrew => Some(("Homebrew", "brew upgrade --cask skald")),
            Self::Scoop => Some(("Scoop", "scoop update skald")),
            Self::Other => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caskroom(path: &Path) -> bool {
        path == Path::new("/opt/homebrew/Caskroom/skald")
    }

    fn nothing(_: &Path) -> bool {
        false
    }

    #[test]
    fn homebrew_is_told_by_its_caskroom_not_by_where_the_app_lies() {
        let app = Path::new("/Applications/Skald.app/Contents/MacOS/skald");
        assert_eq!(Install::of(app, "macos", caskroom), Install::Homebrew);
        assert_eq!(
            Install::of(Path::new("/opt/homebrew/bin/skald"), "macos", caskroom),
            Install::Homebrew,
            "the command line the cask links"
        );
        assert_eq!(
            Install::of(app, "macos", nothing),
            Install::Other,
            "the zip unpacked by hand"
        );
        assert_eq!(
            Install::of(
                Path::new("/Users/kari/src/skald/target/release/skald"),
                "macos",
                caskroom
            ),
            Install::Other,
            "a build from the source beside the cask"
        );
    }

    #[test]
    fn scoop_is_told_by_its_folder() {
        let scoop = Path::new(r"C:\Users\kari\scoop\apps\skald\current\skald.exe");
        assert_eq!(Install::of(scoop, "windows", nothing), Install::Scoop);
        let unpacked = Path::new(r"C:\Users\kari\Downloads\skald-0.1.0-windows-x86_64\skald.exe");
        assert_eq!(Install::of(unpacked, "windows", nothing), Install::Other);
        let setup = Path::new(r"C:\Users\kari\AppData\Local\Programs\Skald\skald.exe");
        assert_eq!(
            Install::of(setup, "windows", nothing),
            Install::Other,
            "the setup's folder, run by hand or by winget, where Skald updates itself"
        );
    }

    #[test]
    fn linux_and_anything_unknown_get_the_releases_page() {
        for program in ["/usr/bin/skald", "/home/kari/.local/bin/skald"] {
            assert_eq!(
                Install::of(Path::new(program), "linux", caskroom),
                Install::Other
            );
        }
        assert_eq!(Install::Other.update(), None);
    }

    #[test]
    fn each_package_manager_has_its_command() {
        assert_eq!(
            Install::Homebrew.update(),
            Some(("Homebrew", "brew upgrade --cask skald"))
        );
        assert_eq!(
            Install::Scoop.update(),
            Some(("Scoop", "scoop update skald"))
        );
    }
}
