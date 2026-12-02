//! Agenter: what `skald`, the skill and the MCP server let the user and an AI agent do, and how to set them
//! up, each with the command that does it from a terminal (docs/design.md, Settings; D-70, D-77).
//!
//! The tab is drawn from a [`Setup`], found on this machine by [`Setup::find`]: where `skald` is on the
//! PATH, how this Skald was installed, and what the skill's folder holds. [`AgentsTab::of`] turns
//! it into what the tab says, with no window and no file in it, so it is tested without either. Nothing
//! here is a setting: an agent already does all of it through `skald`.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use skald_control::skill::{self, Installed};
use skald_core::config::Language;

/// What the tab opens with. It names no agent: the skill's format and MCP are read by several (D-77).
pub fn intro(say: Language) -> &'static str {
    say.pick(
        "Alt du kan stille inn i Skald, kan en KI-agent stille inn med kommandoen skald, og du kan bruke \
         den selv i terminalen. Har agenten skillen eller MCP-verktøyene, kan du skrive til den at Skald \
         skrev «Rosen borg» der det skulle stå «Rosenborg», så legger den inn rettingen.",
        "Alt du kan stille inn i Skald, kan ein KI-agent stille inn med kommandoen skald, og du kan bruke \
         han sjølv i terminalen. Har agenten skillen eller MCP-verktøya, kan du skrive til han at Skald \
         skreiv «Rosen borg» der det skulle stå «Rosenborg», så legg han inn rettinga.",
    )
}

/// The headings, the button and the label read the same in nynorsk.
pub const PATH_HEADING: &str = "Kommandoen skald";
pub const SKILL_HEADING: &str = "Skillen";
pub const INSTALL_SKILL: &str = "Installer skillen";
pub const SKILL_COMMAND: &str = "skald skill install";
pub const MCP_HEADING: &str = "MCP-verktøy";
/// Above [`CLAUDE_CODE_MCP`], one client's way among many to add the server.
pub const CLAUDE_CODE_EXAMPLE: &str = "Eksempel for Claude Code:";

pub fn path_help(say: Language) -> &'static str {
    say.pick(
        "Skillen og MCP-verktøyene trenger at terminalen finner den.",
        "Skillen og MCP-verktøya treng at terminalen finn han.",
    )
}

pub fn skill_help(say: Language) -> &'static str {
    say.pick(
        "Lærer en KI-agent kommandoene til Skald. Skillen er i formatet Agent Skills, som flere agenter \
         leser.",
        "Lærer ein KI-agent kommandoane til Skald. Skillen er i formatet Agent Skills, som fleire agentar \
         les.",
    )
}

pub fn mcp_help(say: Language) -> &'static str {
    say.pick(
        "Legg til MCP-serveren skald mcp i agenten, så får den de samme kommandoene som verktøy:",
        "Legg til MCP-serveren skald mcp i agenten, så får han dei same kommandoane som verktøy:",
    )
}

/// The server any MCP client starts.
pub const MCP_SERVER: &str = "skald mcp";
/// Claude Code's line for adding the server, in the form packaging/skills/skald/SKILL.md gives.
pub const CLAUDE_CODE_MCP: &str = "claude mcp add --scope user skald -- skald mcp";

/// The commands the window shows in a box, each with its own «Kopier»: this tab's, and Om's that updates
/// Skald with its package manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Path,
    Skill,
    McpServer,
    ClaudeCodeMcp,
    Update,
}

/// What the tab is drawn from, found on this machine by [`Setup::find`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setup {
    pub system: System,
    /// The home folder, written `~` in the folders the tab names on macOS and Linux.
    pub home: Option<PathBuf>,
    /// Where `skald` is found on the PATH, if it is.
    pub found: Option<PathBuf>,
    /// How this Skald was installed; `None` when its program cannot be found.
    pub install: Option<Install>,
    /// `~/.local/bin` is on the PATH Skald runs with, so `skald` linked there needs no `sudo`.
    pub local_bin_on_path: bool,
    /// The folder `skald skill install` puts the skill in and what it holds, or why there is no such
    /// folder.
    pub skill: Result<(PathBuf, Installed), String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    MacOs,
    Windows,
    Linux,
}

impl System {
    pub fn this() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(windows) {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}

/// How this Skald was installed, by where its program lies (packaging/ and packaging/RELEASING.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Install {
    /// The program inside Skald.app. Homebrew's cask links it into Homebrew's folder on the PATH; the
    /// release's zip, unpacked by hand, puts it nowhere.
    MacApp(PathBuf),
    /// Scoop, which puts a shim for `skald` on the PATH.
    Scoop,
    /// A program anywhere else: in /usr/bin, as skald-bin from the AUR and the Linux tarball put it, which is
    /// on every PATH; a program built from the source; or the Windows zip, unpacked by hand or by winget.
    Program(PathBuf),
}

impl Install {
    pub fn of(program: &Path, system: System) -> Self {
        // Compared as text, so a Windows path is read the same on every system.
        let text = program.to_string_lossy().to_lowercase().replace('\\', "/");
        if system == System::Windows && text.contains("/scoop/apps/skald/") {
            Self::Scoop
        } else if system == System::MacOs && text.ends_with(".app/contents/macos/skald") {
            Self::MacApp(program.to_path_buf())
        } else {
            Self::Program(program.to_path_buf())
        }
    }
}

/// What the tab says, drawn by the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentsTab {
    pub path: PathSection,
    pub skill: SkillSection,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathSection {
    pub found: bool,
    /// «På PATH: /opt/homebrew/bin/skald» or «Ikke funnet på PATH.»
    pub status: String,
    /// What the command does, shown above it while `skald` is not found.
    pub how: Option<String>,
    pub command: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillSection {
    /// Whether it is installed, and where.
    pub status: String,
    /// This version's skill is in the folder.
    pub installed: bool,
    /// The skill can be installed: it is missing, or another version of it is there.
    pub can_install: bool,
}

impl AgentsTab {
    /// In `say`, the interface's language. A message from skald-control, why the skills folder cannot be
    /// read, is the command line's and stays bokmål (D-66).
    pub fn of(setup: &Setup, say: Language) -> Self {
        Self {
            path: path_section(setup, say),
            skill: skill_section(setup, say),
        }
    }
}

fn path_section(setup: &Setup, say: Language) -> PathSection {
    if let Some(found) = &setup.found {
        return PathSection {
            found: true,
            // The same in nynorsk.
            status: format!("På PATH: {}", setup.shown(found)),
            how: None,
            command: None,
        };
    }
    let (how, command) = match (&setup.install, setup.system) {
        (None, _) => (None, None),
        (Some(Install::Scoop), _) => (
            Some(
                say.pick(
                    "Scoop lager snarveien til skald på nytt med denne linjen:",
                    "Scoop lagar snarvegen til skald på nytt med denne linja:",
                )
                .to_owned(),
            ),
            Some("scoop reset skald".to_owned()),
        ),
        (Some(Install::MacApp(program) | Install::Program(program)), System::Windows) => {
            let program = program.to_string_lossy();
            // Cut as text, so a Windows path is read the same on every system.
            let folder = program
                .rsplit_once(['\\', '/'])
                .map_or(&*program, |(folder, _)| folder);
            (
                Some(
                    say.pick(
                        "Denne linjen i PowerShell legger mappen Skald ligger i, til PATH. Åpne en ny \
                         terminal etterpå.",
                        "Denne linja i PowerShell legg mappa Skald ligg i, til PATH. Opne ein ny \
                         terminal etterpå.",
                    )
                    .to_owned(),
                ),
                Some(add_to_windows_path(folder)),
            )
        }
        (Some(Install::MacApp(program) | Install::Program(program)), _) => {
            let (folder, command) = link(program, setup.local_bin_on_path);
            let what = if matches!(setup.install, Some(Install::MacApp(_))) {
                say.pick(
                    format!(
                        "Kommandoen er programmet inne i Skald.app. Denne linjen lenker det inn i \
                         {folder}, så det alltid er samme versjon som appen."
                    ),
                    format!(
                        "Kommandoen er programmet inne i Skald.app. Denne linja lenkar det inn i \
                         {folder}, så det alltid er same versjon som appen."
                    ),
                )
            } else {
                say.pick(
                    format!("Denne linjen lenker programmet inn i {folder}."),
                    format!("Denne linja lenkar programmet inn i {folder}."),
                )
            };
            let password = if setup.local_bin_on_path {
                ""
            } else {
                // The same in nynorsk.
                " Terminalen spør om passordet ditt."
            };
            (Some(format!("{what}{password}")), Some(command))
        }
    };
    PathSection {
        found: false,
        status: say
            .pick("Ikke funnet på PATH.", "Ikkje funne på PATH.")
            .to_owned(),
        how,
        command,
    }
}

fn skill_section(setup: &Setup, say: Language) -> SkillSection {
    let (status, can_install) = match &setup.skill {
        Err(message) => (message.clone(), false),
        Ok((dir, installed)) => {
            let dir = setup.shown(dir);
            match installed {
                Installed::No => (
                    say.pick("Ikke installert.", "Ikkje installert.").to_owned(),
                    true,
                ),
                // The same in nynorsk.
                Installed::Current => (format!("Installert i {dir}."), false),
                Installed::Changed => (
                    say.pick(
                        format!("En annen versjon av skillen ligger i {dir}."),
                        format!("Ein annan versjon av skillen ligg i {dir}."),
                    ),
                    true,
                ),
                Installed::Another => (
                    say.pick(
                        format!("{dir} holder en annen skill, så Skald rører den ikke."),
                        format!("{dir} held ein annan skill, så Skald rører han ikkje."),
                    ),
                    false,
                ),
            }
        }
    };
    SkillSection {
        status,
        installed: matches!(setup.skill, Ok((_, Installed::Current))),
        can_install,
    }
}

/// The line that links `program` into a folder on the PATH: `~/.local/bin` when it is on the PATH, else
/// /usr/local/bin, which every terminal's PATH holds on macOS (/etc/paths) and Linux, with `sudo`. A link
/// rather than a copy, so the command stays the same build as the app after every update.
fn link(program: &Path, local_bin: bool) -> (&'static str, String) {
    let program = shell_quoted(program);
    if local_bin {
        (
            "~/.local/bin",
            format!("mkdir -p ~/.local/bin && ln -sf {program} ~/.local/bin/skald"),
        )
    } else {
        (
            "/usr/local/bin",
            format!("sudo mkdir -p /usr/local/bin && sudo ln -sf {program} /usr/local/bin/skald"),
        )
    }
}

/// A path as one word for a POSIX shell: as it is when it holds nothing the shell reads, else in single
/// quotes.
fn shell_quoted(path: &Path) -> String {
    let text = path.to_string_lossy();
    let plain = |c: char| c.is_ascii_alphanumeric() || "/._-+@%:,".contains(c);
    if !text.is_empty() && text.chars().all(plain) {
        text.into_owned()
    } else {
        format!("'{}'", text.replace('\'', r"'\''"))
    }
}

/// The PowerShell line that adds `folder` to the user's own Path, which a terminal opened after it reads.
fn add_to_windows_path(folder: &str) -> String {
    let folder = folder.replace('\'', "''");
    format!(
        "[Environment]::SetEnvironmentVariable('Path', [Environment]::GetEnvironmentVariable('Path', \
         'User') + ';{folder}', 'User')"
    )
}

impl Setup {
    /// Looks on this machine: the PATH, the program running, and the skill's folder. It reads a
    /// few folders and two small files, and writes nothing.
    pub fn find() -> Self {
        let system = System::this();
        let var = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
        let home = var("HOME")
            .or_else(|| var("USERPROFILE"))
            .map(PathBuf::from);
        let path: Vec<PathBuf> = var("PATH")
            .map(|path| std::env::split_paths(&path).collect())
            .unwrap_or_default();
        let etc = if system == System::MacOs {
            etc_paths()
        } else {
            Vec::new()
        };
        let folders = search_folders(system, &path, &etc, home.as_deref());
        let program = std::env::current_exe()
            .ok()
            .map(|exe| fs::canonicalize(&exe).unwrap_or(exe));
        let local_bin_on_path = home
            .as_ref()
            .is_some_and(|home| path.contains(&home.join(".local").join("bin")));
        let skill = skill::dir(None)
            .and_then(|dir| skill::installed(&dir).map(|installed| (dir, installed)))
            .map_err(|error| error.message);
        Self {
            system,
            found: find_program(&folders, system),
            install: program.map(|program| Install::of(&program, system)),
            home,
            local_bin_on_path,
            skill,
        }
    }

    /// A path as the tab shows it: under the home folder with `~` on macOS and Linux.
    pub fn shown(&self, path: &Path) -> String {
        if self.system != System::Windows
            && let Some(home) = &self.home
            && let Ok(rest) = path.strip_prefix(home)
        {
            if rest.as_os_str().is_empty() {
                return "~".to_owned();
            }
            return format!("~/{}", rest.display());
        }
        path.display().to_string()
    }
}

/// «Installer skillen»: what `skald skill install` does, into the folder the tab names.
pub fn install_skill(setup: &Setup) -> Result<(), String> {
    let (dir, _) = setup.skill.as_ref().map_err(Clone::clone)?;
    skill::install(dir).map(drop).map_err(|error| error.message)
}

/// The folders a terminal looks for `skald` in, in order, each once. An app started from the Dock, Finder or
/// at login on macOS is given only the system's own folders, so to the PATH Skald runs with are added those
/// a terminal's PATH holds there: the ones /etc/paths and /etc/paths.d list, which path_helper reads, and
/// Homebrew's. On macOS and Linux `~/.local/bin` and `~/bin` are added too, which a shell's profile puts on
/// the PATH when they are used.
fn search_folders(
    system: System,
    path: &[PathBuf],
    etc_paths: &[PathBuf],
    home: Option<&Path>,
) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = path.to_vec();
    if system == System::MacOs {
        folders.extend(etc_paths.iter().cloned());
        folders.push("/opt/homebrew/bin".into());
        folders.push("/usr/local/bin".into());
    }
    if system != System::Windows
        && let Some(home) = home
    {
        folders.push(home.join(".local").join("bin"));
        folders.push(home.join("bin"));
    }
    let mut seen = Vec::new();
    folders.retain(|folder| {
        let new = !folder.as_os_str().is_empty() && !seen.contains(folder);
        seen.push(folder.clone());
        new
    });
    folders
}

/// The folders /etc/paths and the files in /etc/paths.d list, one to a line, as macOS's path_helper reads
/// them.
fn etc_paths() -> Vec<PathBuf> {
    let mut files = vec![PathBuf::from("/etc/paths")];
    if let Ok(entries) = fs::read_dir("/etc/paths.d") {
        let mut more: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
        more.sort();
        files.extend(more);
    }
    files
        .iter()
        .filter_map(|file| fs::read_to_string(file).ok())
        .flat_map(|text| {
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(PathBuf::from)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The first `skald` in the folders that can be run.
fn find_program(folders: &[PathBuf], system: System) -> Option<PathBuf> {
    let name: OsString = if system == System::Windows {
        "skald.exe".into()
    } else {
        "skald".into()
    };
    folders
        .iter()
        .map(|folder| folder.join(&name))
        .find(|program| runnable(program))
}

/// A file, through any link, that may be run.
fn runnable(program: &Path) -> bool {
    let Ok(metadata) = fs::metadata(program) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        metadata.is_file()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab_of(setup: &Setup) -> AgentsTab {
        AgentsTab::of(setup, Language::Bokmal)
    }

    fn setup(system: System) -> Setup {
        Setup {
            system,
            home: Some(PathBuf::from("/Users/kari")),
            found: None,
            install: None,
            local_bin_on_path: false,
            skill: Ok((
                PathBuf::from("/Users/kari/.claude/skills/skald"),
                Installed::No,
            )),
        }
    }

    const APP: &str = "/Applications/Skald.app/Contents/MacOS/skald";

    #[test]
    fn the_install_is_told_by_where_the_program_lies() {
        let of = |path: &str, system| Install::of(Path::new(path), system);
        assert_eq!(of(APP, System::MacOs), Install::MacApp(PathBuf::from(APP)));
        assert_eq!(
            of(
                r"C:\Users\kari\scoop\apps\skald\0.1.0\skald.exe",
                System::Windows
            ),
            Install::Scoop
        );
        assert_eq!(
            of("/usr/bin/skald", System::Linux),
            Install::Program(PathBuf::from("/usr/bin/skald"))
        );
        assert_eq!(
            of("/Users/kari/skald/target/release/skald", System::MacOs),
            Install::Program(PathBuf::from("/Users/kari/skald/target/release/skald"))
        );
    }

    #[test]
    fn skald_found_on_the_path_is_shown_with_no_command() {
        let tab = tab_of(&Setup {
            found: Some(PathBuf::from("/opt/homebrew/bin/skald")),
            install: Some(Install::MacApp(APP.into())),
            ..setup(System::MacOs)
        });
        assert!(tab.path.found);
        assert_eq!(tab.path.status, "På PATH: /opt/homebrew/bin/skald");
        assert_eq!(tab.path.command, None);

        let tab = tab_of(&Setup {
            found: Some(PathBuf::from("/Users/kari/.local/bin/skald")),
            ..setup(System::Linux)
        });
        assert_eq!(tab.path.status, "På PATH: ~/.local/bin/skald");
    }

    #[test]
    fn skald_app_off_the_path_is_linked_where_every_terminal_finds_it() {
        let app = Setup {
            install: Some(Install::MacApp(APP.into())),
            ..setup(System::MacOs)
        };
        let tab = tab_of(&app);
        assert!(!tab.path.found);
        assert_eq!(tab.path.status, "Ikke funnet på PATH.");
        assert_eq!(
            tab.path.command.as_deref(),
            Some(
                "sudo mkdir -p /usr/local/bin && sudo ln -sf \
                 /Applications/Skald.app/Contents/MacOS/skald /usr/local/bin/skald"
            )
        );
        let how = tab.path.how.unwrap();
        assert!(how.contains("inne i Skald.app"), "{how}");
        assert!(how.contains("passordet"), "{how}");

        let tab = tab_of(&Setup {
            local_bin_on_path: true,
            ..app
        });
        assert_eq!(
            tab.path.command.as_deref(),
            Some(
                "mkdir -p ~/.local/bin && ln -sf /Applications/Skald.app/Contents/MacOS/skald \
                 ~/.local/bin/skald"
            )
        );
        assert!(!tab.path.how.unwrap().contains("passordet"));
    }

    #[test]
    fn a_program_built_from_the_source_is_linked_and_quoted_for_the_shell() {
        let tab = tab_of(&Setup {
            install: Some(Install::Program("/home/kari/mine ting/skald".into())),
            local_bin_on_path: true,
            ..setup(System::Linux)
        });
        assert_eq!(
            tab.path.command.as_deref(),
            Some("mkdir -p ~/.local/bin && ln -sf '/home/kari/mine ting/skald' ~/.local/bin/skald")
        );
        assert_eq!(
            tab.path.how.as_deref(),
            Some("Denne linjen lenker programmet inn i ~/.local/bin.")
        );
        assert_eq!(
            shell_quoted(Path::new("/a/kari's/skald")),
            r"'/a/kari'\''s/skald'"
        );
    }

    #[test]
    fn windows_adds_skalds_folder_to_the_path_or_lets_scoop_make_its_shim_again() {
        let tab = tab_of(&Setup {
            install: Some(Install::Program(
                r"C:\Users\kari\Programs\Kari's Skald\skald.exe".into(),
            )),
            ..setup(System::Windows)
        });
        assert_eq!(
            tab.path.command.as_deref(),
            Some(
                r"[Environment]::SetEnvironmentVariable('Path', [Environment]::GetEnvironmentVariable('Path', 'User') + ';C:\Users\kari\Programs\Kari''s Skald', 'User')"
            )
        );
        assert!(tab.path.how.unwrap().contains("PowerShell"));

        let tab = tab_of(&Setup {
            install: Some(Install::Scoop),
            ..setup(System::Windows)
        });
        assert_eq!(tab.path.command.as_deref(), Some("scoop reset skald"));
    }

    #[test]
    fn the_skill_says_where_it_is_and_whether_it_can_be_installed() {
        let with = |installed| {
            tab_of(&Setup {
                skill: Ok(("/Users/kari/.claude/skills/skald".into(), installed)),
                ..setup(System::MacOs)
            })
            .skill
        };
        assert_eq!(
            with(Installed::No),
            SkillSection {
                status: "Ikke installert.".into(),
                installed: false,
                can_install: true
            }
        );
        assert_eq!(
            with(Installed::Current),
            SkillSection {
                status: "Installert i ~/.claude/skills/skald.".into(),
                installed: true,
                can_install: false
            }
        );
        assert!(with(Installed::Changed).can_install);
        assert!(!with(Installed::Changed).installed);
        assert!(!with(Installed::Another).can_install);
        assert!(!with(Installed::Another).installed);

        let nowhere = tab_of(&Setup {
            skill: Err("Finner ingen hjemmemappe".into()),
            ..setup(System::Linux)
        });
        assert_eq!(nowhere.skill.status, "Finner ingen hjemmemappe");
        assert!(!nowhere.skill.can_install);
    }

    #[test]
    fn a_terminals_folders_are_searched_on_macos_beyond_what_an_app_is_given() {
        let home = Path::new("/Users/kari");
        let folders = search_folders(
            System::MacOs,
            &["/usr/bin".into(), "/bin".into(), "".into()],
            &["/usr/local/bin".into(), "/usr/bin".into()],
            Some(home),
        );
        // The home folders are joined by the system the test runs on, as `search_folders` joins them.
        let expected: Vec<PathBuf> = vec![
            "/usr/bin".into(),
            "/bin".into(),
            "/usr/local/bin".into(),
            "/opt/homebrew/bin".into(),
            home.join(".local").join("bin"),
            home.join("bin"),
        ];
        assert_eq!(folders, expected);
        let windows = search_folders(System::Windows, &[r"C:\bin".into()], &[], Some(home));
        assert_eq!(windows, [PathBuf::from(r"C:\bin")]);
    }

    #[cfg(unix)]
    #[test]
    fn only_a_skald_that_can_be_run_is_found() {
        use std::os::unix::fs::PermissionsExt;

        let root = std::env::temp_dir().join(format!("skald-agents-{}", std::process::id()));
        let (first, second) = (root.join("first"), root.join("second"));
        fs::create_dir_all(&first).unwrap();
        fs::create_dir_all(&second).unwrap();
        let folders = [first.clone(), second.clone()];
        assert_eq!(find_program(&folders, System::Linux), None);

        fs::write(first.join("skald"), "").unwrap();
        fs::write(second.join("skald"), "").unwrap();
        fs::set_permissions(second.join("skald"), fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            find_program(&folders, System::Linux),
            Some(second.join("skald")),
            "the first cannot be run"
        );
        // A link that leads nowhere is no program.
        std::os::unix::fs::symlink(root.join("gone"), root.join("skald")).unwrap();
        assert_eq!(
            find_program(std::slice::from_ref(&root), System::Linux),
            None
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_agent_is_a_ki_agent_in_both_written_forms() {
        for say in [Language::Bokmal, Language::Nynorsk] {
            for text in [intro(say), skill_help(say)] {
                assert!(text.contains("KI-agent"), "{text}");
                assert!(!text.contains("AI"), "{text}");
            }
        }
    }

    #[test]
    fn in_nynorsk_agenter_says_where_and_how_in_nynorsk() {
        let say = Language::Nynorsk;
        let mut cases = vec![setup(System::MacOs)];
        for install in [
            Install::MacApp("/Applications/Skald.app/Contents/MacOS/skald".into()),
            Install::Program("/home/kari/src/skald/target/release/skald".into()),
        ] {
            for local_bin_on_path in [false, true] {
                cases.push(Setup {
                    install: Some(install.clone()),
                    local_bin_on_path,
                    ..setup(System::Linux)
                });
            }
        }
        cases.push(Setup {
            install: Some(Install::Scoop),
            ..setup(System::Windows)
        });
        cases.push(Setup {
            install: Some(Install::Program(r"C:\Programs\Skald\skald.exe".into())),
            ..setup(System::Windows)
        });
        for installed in [
            Installed::No,
            Installed::Current,
            Installed::Changed,
            Installed::Another,
        ] {
            cases.push(Setup {
                found: Some("/opt/homebrew/bin/skald".into()),
                skill: Ok(("/Users/kari/.claude/skills/skald".into(), installed)),
                ..setup(System::MacOs)
            });
        }
        for setup in &cases {
            let tab = AgentsTab::of(setup, say);
            let texts = [
                Some(tab.path.status.as_str()),
                tab.path.how.as_deref(),
                Some(tab.skill.status.as_str()),
            ];
            for text in texts.into_iter().flatten() {
                skald_core::nynorsk_check::assert_nynorsk(text);
            }
        }
        for text in [intro(say), path_help(say), skill_help(say), mcp_help(say)] {
            skald_core::nynorsk_check::assert_nynorsk(text);
        }
        skald_core::nynorsk_check::assert_nynorsk(CLAUDE_CODE_EXAMPLE);
        let app = Setup {
            install: Some(Install::MacApp(
                "/Applications/Skald.app/Contents/MacOS/skald".into(),
            )),
            ..setup(System::MacOs)
        };
        let tab = AgentsTab::of(&app, say);
        assert_eq!(tab.path.status, "Ikkje funne på PATH.");
        assert_eq!(
            tab.path.how.as_deref(),
            Some(
                "Kommandoen er programmet inne i Skald.app. Denne linja lenkar det inn i \
                 /usr/local/bin, så det alltid er same versjon som appen. Terminalen spør om \
                 passordet ditt."
            )
        );
        assert_eq!(
            tab.path.command,
            AgentsTab::of(&app, Language::Bokmal).path.command,
            "the command itself is the same in both"
        );
        assert_eq!(tab.skill.status, "Ikkje installert.");
    }
}
