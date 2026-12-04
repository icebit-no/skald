//! «Se etter ny versjon nå» and `skald version check` (D-105): GitHub's newest release as the command line
//! answers it, and the check made here, on the calling thread, where no menu bar item and no settings window
//! will show what it finds: for a command while no Skald runs, and in `skald --terminal`. Either way it is
//! D-98's request and nothing is downloaded.

use skald_control::protocol::{HowToUpdate, NewerRelease, VersionCheck};
use skald_control::{Error, ErrorCode};
use skald_release::{Checker, Install, Release, Version};
use skald_settings::Updating;

/// This build's version.
pub(crate) const BUILD: &str = env!("CARGO_PKG_VERSION");

/// What came of a check: `newer` is the release GitHub named, when it is newer than this build, and
/// `updating` how far Skald has come downloading it, where it updates itself. Where it updates itself and has
/// not started, Om offers «Oppdater nå» (D-107).
pub(crate) fn answer(
    newer: Option<&Release>,
    install: Install,
    updating: Option<&Updating>,
) -> VersionCheck {
    VersionCheck {
        version: BUILD.to_owned(),
        newer: newer.map(|release| NewerRelease {
            version: release.version.to_string(),
            page: release.page(),
            update: match updating {
                Some(Updating::Downloading(version)) if *version == release.version => {
                    HowToUpdate::Downloading
                }
                Some(Updating::Ready(version)) if *version == release.version => HowToUpdate::Ready,
                Some(Updating::Idle) => HowToUpdate::Button,
                _ => match install.update() {
                    Some((manager, command)) => HowToUpdate::Command {
                        manager: manager.to_owned(),
                        command: command.to_owned(),
                    },
                    None => HowToUpdate::Page,
                },
            },
        }),
    }
}

/// The command's error when GitHub gave no answer Skald could read, with the reason, since an agent has no
/// other terminal to read it in.
pub(crate) fn no_answer(reason: impl std::fmt::Display) -> Error {
    Error::new(
        ErrorCode::Failed,
        format!("Fikk ikke svar fra GitHub. Prøv igjen senere. ({reason})"),
    )
}

/// Asks GitHub on this thread and answers; nothing is shown elsewhere and nothing is downloaded.
pub(crate) fn here() -> Result<VersionCheck, Error> {
    let release = Checker::new(BUILD).latest().map_err(no_answer)?;
    Ok(answer(
        newer_than_build(release).as_ref(),
        Install::find(),
        None,
    ))
}

/// The release, when it is newer than this build.
fn newer_than_build(release: Release) -> Option<Release> {
    let build: Version = BUILD.parse().ok()?;
    release.is_newer_than(&build).then_some(release)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(version: &str) -> Release {
        Release {
            version: version.parse().unwrap(),
        }
    }

    #[test]
    fn the_newest_build_hears_of_no_release() {
        assert_eq!(
            answer(None, Install::Homebrew, None),
            VersionCheck {
                version: BUILD.to_owned(),
                newer: None,
            }
        );
        assert_eq!(newer_than_build(release(BUILD)), None, "the same version");
        assert_eq!(newer_than_build(release("0.0.1")), None);
        assert_eq!(
            newer_than_build(release("999.0.0")),
            Some(release("999.0.0"))
        );
    }

    #[test]
    fn a_newer_release_says_how_this_skald_gets_it() {
        let newer = release("0.9.0");
        let how = |install, updating: Option<Updating>| {
            answer(Some(&newer), install, updating.as_ref())
                .newer
                .unwrap()
                .update
        };
        assert_eq!(
            how(Install::Homebrew, None),
            HowToUpdate::Command {
                manager: "Homebrew".into(),
                command: "brew upgrade --cask skald".into(),
            }
        );
        assert_eq!(how(Install::Other, None), HowToUpdate::Page);
        assert_eq!(
            how(Install::Other, Some(Updating::Idle)),
            HowToUpdate::Button,
            "updating itself turned off: Om offers «Oppdater nå»"
        );
        assert_eq!(
            how(
                Install::Other,
                Some(Updating::Downloading("0.9.0".parse().unwrap()))
            ),
            HowToUpdate::Downloading
        );
        assert_eq!(
            how(
                Install::Other,
                Some(Updating::Ready("0.9.0".parse().unwrap()))
            ),
            HowToUpdate::Ready
        );
        assert_eq!(
            how(
                Install::Other,
                Some(Updating::Failed("0.9.0".parse().unwrap()))
            ),
            HowToUpdate::Page,
            "a download that failed leaves the page"
        );
        let full = answer(Some(&newer), Install::Other, None).newer.unwrap();
        assert_eq!(full.version, "0.9.0");
        assert_eq!(
            full.page,
            "https://github.com/icebit-no/skald/releases/tag/v0.9.0"
        );
    }

    #[test]
    fn no_answer_says_so_plainly_with_the_reason() {
        let error = no_answer(skald_release::Error::Status(403));
        assert_eq!(error.code, ErrorCode::Failed);
        assert_eq!(
            error.message,
            "Fikk ikke svar fra GitHub. Prøv igjen senere. (GitHub answered HTTP 403)"
        );
    }
}
