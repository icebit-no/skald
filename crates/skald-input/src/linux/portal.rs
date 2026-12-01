//! The hold key and the hands-free chord from the GlobalShortcuts portal, where the desktop offers it:
//! Hyprland through xdg-desktop-portal-hyprland, KDE Plasma, GNOME. Skald registers a shortcut for each,
//! the desktop binds a key to it, and the portal reports the hold key going down and coming up and the
//! chord being pressed. Each reaches the listener as a key binding's `skald start`, `skald stop` and
//! `skald toggle` do. What came of the registration reaches the listener too, so the terminal can say it;
//! on a desktop without the portal the bindings are the way in.
//!
//! The portal scopes shortcuts to a program, and xdg-desktop-portal 1.21 and later turns down a program
//! started outside a sandbox that has not given its name through the portal's registry (1.20 and later).
//! The registry takes the name only as a D-Bus connection's first word to the portal, and only for a
//! program with a desktop entry by that name (`app.icebit.skald.desktop`) where the portal looks for them. GPUI and the overlay
//! ask the Settings portal on ashpd's shared connection from the start, so the shortcuts get a connection
//! of their own.

use std::env;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Once;
use std::thread;

use ashpd::PortalError;
use ashpd::desktop::global_shortcuts::{BindShortcutsOptions, GlobalShortcuts, NewShortcut};
use ashpd::desktop::{CreateSessionOptions, Session};
use ashpd::zbus;
use futures_lite::{Stream, StreamExt};

use super::listener::{press_hold_key, report_shortcuts, toggle_hands_free};
use crate::listening::Shortcuts;

/// The name the desktop knows Skald by, the bundle identifier on macOS (D-34), so the shortcuts read
/// `app.icebit.skald:hold` and `app.icebit.skald:hands-free`.
const APP_ID: &str = "app.icebit.skald";

/// The desktop entry the portal's registry looks the name up by, under `applications` in each data folder.
const DESKTOP_ENTRY: &str = "applications/app.icebit.skald.desktop";

const HOLD: &str = "hold";
const HANDS_FREE: &str = "hands-free";

/// What the desktop lists the shortcuts as.
const HOLD_DESCRIPTION: &str = "Hold inne for å snakke";
const HANDS_FREE_DESCRIPTION: &str = "Start eller stopp et håndfritt opptak";

/// What a shortcut of Skald's did.
enum Pressed {
    Hold { down: bool },
    HandsFree,
}

static STARTED: Once = Once::new();

/// Registers the shortcuts on a thread of its own, which then listens for as long as the process runs.
/// Called again, it does nothing: one registration serves every listener the process starts.
pub(crate) fn start() {
    STARTED.call_once(|| {
        let _ = thread::Builder::new()
            .name("skald-shortcut".into())
            .spawn(|| futures_lite::future::block_on(listen()));
    });
}

async fn listen() {
    let connection = match zbus::Connection::session().await {
        Ok(connection) => connection,
        Err(error) => return report_shortcuts(Shortcuts::NoPortal(error.to_string())),
    };
    // Turned down by a portal older than the registry too, which then takes the shortcuts under no name.
    // A portal from 1.21 on takes them only once it has the name.
    let unnamed = match ashpd::AppID::try_from(APP_ID) {
        Ok(app_id) => ashpd::register_host_app_with_connection(connection.clone(), app_id)
            .await
            .err()
            .map(|error| reason(&error)),
        Err(error) => Some(reason(&error)),
    };
    let (_session, mut presses) = match register(connection).await {
        Ok(registered) => registered,
        Err(error) => return report_shortcuts(refused(&error, unnamed, desktop_entry_found)),
    };
    report_shortcuts(Shortcuts::Registered {
        named: unnamed.is_none(),
    });
    while let Some(pressed) = presses.next().await {
        // With no listener running there is no take for the key to start or end.
        let _ = match pressed {
            Pressed::Hold { down } => press_hold_key(down),
            Pressed::HandsFree => toggle_hands_free(),
        };
    }
}

/// Binds the two shortcuts in a session that lasts as long as the session handed back, and gives the
/// presses the portal reports for them.
async fn register(
    connection: zbus::Connection,
) -> ashpd::Result<(
    Session<GlobalShortcuts>,
    impl Stream<Item = Pressed> + Unpin,
)> {
    let portal = GlobalShortcuts::with_connection(connection).await?;
    // Listened for before the shortcuts exist, so a first press is not missed.
    let pressed =
        portal
            .receive_activated()
            .await?
            .filter_map(|activated| match activated.shortcut_id() {
                HOLD => Some(Pressed::Hold { down: true }),
                HANDS_FREE => Some(Pressed::HandsFree),
                _ => None,
            });
    let released = portal
        .receive_deactivated()
        .await?
        .filter(|deactivated| deactivated.shortcut_id() == HOLD)
        .map(|_| Pressed::Hold { down: false });
    let session = portal
        .create_session(CreateSessionOptions::default())
        .await?;
    portal
        .bind_shortcuts(
            &session,
            &[
                NewShortcut::new(HOLD, HOLD_DESCRIPTION),
                NewShortcut::new(HANDS_FREE, HANDS_FREE_DESCRIPTION),
            ],
            None,
            BindShortcutsOptions::default(),
        )
        .await?
        .response()?;
    Ok((session, pressed.or(released)))
}

/// What a failed registration means: no portal to register with, or a portal that turned Skald down.
/// `entry_found` is asked only when the portal would not take Skald's name.
fn refused(
    error: &ashpd::Error,
    unnamed: Option<String>,
    entry_found: impl FnOnce() -> bool,
) -> Shortcuts {
    if no_portal(error) {
        return Shortcuts::NoPortal(reason(error));
    }
    Shortcuts::Refused {
        reason: reason(error),
        desktop_entry: unnamed.is_none() || entry_found(),
        unnamed,
    }
}

/// The desktop runs no portal, or one without GlobalShortcuts.
fn no_portal(error: &ashpd::Error) -> bool {
    match error {
        ashpd::Error::PortalNotFound(_) => true,
        ashpd::Error::Zbus(zbus::Error::MethodError(name, _, _)) => {
            name.as_str() == "org.freedesktop.DBus.Error.ServiceUnknown"
        }
        ashpd::Error::Zbus(zbus::Error::FDO(error)) => {
            matches!(**error, zbus::fdo::Error::ServiceUnknown(_))
        }
        _ => false,
    }
}

/// The portal's own words, without the D-Bus error's name.
fn reason(error: &ashpd::Error) -> String {
    match error {
        ashpd::Error::Portal(
            PortalError::Failed(message)
            | PortalError::InvalidArgument(message)
            | PortalError::NotFound(message)
            | PortalError::Exist(message)
            | PortalError::NotAllowed(message)
            | PortalError::Cancelled(message)
            | PortalError::WindowDestroyed(message),
        )
        | ashpd::Error::Zbus(zbus::Error::MethodError(_, Some(message), _)) => message.clone(),
        error => error.to_string(),
    }
}

/// Whether `app.icebit.skald.desktop` is in one of the folders the portal finds desktop entries in.
fn desktop_entry_found() -> bool {
    data_folders(
        env::var_os("XDG_DATA_HOME"),
        env::var_os("HOME"),
        env::var_os("XDG_DATA_DIRS"),
    )
    .iter()
    .any(|folder| folder.join(DESKTOP_ENTRY).is_file())
}

/// The data folders the XDG base directory specification names, the user's first: `XDG_DATA_HOME`, or
/// `~/.local/share` without it, then `XDG_DATA_DIRS`, or `/usr/local/share` and `/usr/share` without it.
/// Relative paths count for nothing.
fn data_folders(
    data_home: Option<OsString>,
    home: Option<OsString>,
    data_dirs: Option<OsString>,
) -> Vec<PathBuf> {
    let set = |value: Option<OsString>| value.filter(|value| !value.is_empty());
    let user = set(data_home)
        .map(PathBuf::from)
        .or_else(|| set(home).map(|home| PathBuf::from(home).join(".local/share")));
    let system = set(data_dirs).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    user.into_iter()
        .chain(env::split_paths(&system))
        .filter(|folder| folder.is_absolute())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn method_error(name: &str, message: &str) -> ashpd::Error {
        let call = zbus::message::Message::method_call("/", "Call")
            .unwrap()
            .build(&())
            .unwrap();
        let error = zbus::message::Message::error(&call.header(), name)
            .unwrap()
            .build(&message)
            .unwrap();
        ashpd::Error::Zbus(zbus::Error::from(error))
    }

    #[test]
    fn the_data_folders_follow_the_base_directory_specification() {
        let folders = |data_home: Option<&str>, data_dirs: Option<&str>| {
            data_folders(
                data_home.map(OsString::from),
                Some("/home/eir".into()),
                data_dirs.map(OsString::from),
            )
        };
        assert_eq!(
            folders(None, None),
            ["/home/eir/.local/share", "/usr/local/share", "/usr/share"].map(PathBuf::from)
        );
        assert_eq!(
            folders(Some("/data/eir"), Some("/opt/share:relative:/usr/share")),
            ["/data/eir", "/opt/share", "/usr/share"].map(PathBuf::from)
        );
        assert_eq!(
            folders(Some(""), Some("")),
            ["/home/eir/.local/share", "/usr/local/share", "/usr/share"].map(PathBuf::from)
        );
        assert_eq!(
            data_folders(None, None, Some("/usr/share".into())),
            [PathBuf::from("/usr/share")]
        );
    }

    #[test]
    fn a_portal_that_turns_skald_down_says_why_and_whether_the_desktop_entry_is_there() {
        // xdg-desktop-portal 1.22 on Omarchy, with no desktop entry: the registry would not take the name,
        // so the session was refused.
        let unnamed = reason(&method_error(
            "org.freedesktop.portal.Error.Failed",
            "Could not register app ID: App info not found for 'app.icebit.skald'",
        ));
        assert_eq!(
            unnamed,
            "Could not register app ID: App info not found for 'app.icebit.skald'"
        );
        let session = ashpd::Error::Portal(PortalError::NotAllowed("An app id is required".into()));
        assert_eq!(
            refused(&session, Some(unnamed.clone()), || false),
            Shortcuts::Refused {
                reason: "An app id is required".into(),
                unnamed: Some(unnamed),
                desktop_entry: false,
            }
        );
        // The name was taken, so where the entry is does not matter and is not looked for.
        assert_eq!(
            refused(&ashpd::Error::NoResponse, None, || unreachable!()),
            Shortcuts::Refused {
                reason: "Portal request didn't receive a response".into(),
                unnamed: None,
                desktop_entry: true,
            }
        );
    }

    #[test]
    fn a_desktop_without_the_portal_has_none_to_refuse() {
        let interface = "org.freedesktop.portal.GlobalShortcuts".try_into().unwrap();
        assert!(matches!(
            refused(&ashpd::Error::PortalNotFound(interface), None, || true),
            Shortcuts::NoPortal(_)
        ));
        let unknown = method_error(
            "org.freedesktop.DBus.Error.ServiceUnknown",
            "The name is not activatable",
        );
        assert_eq!(
            refused(&unknown, Some("no registry".into()), || true),
            Shortcuts::NoPortal("The name is not activatable".into())
        );
    }
}
