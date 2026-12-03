//! Turning a checked archive into a staged build, and the swap that puts it in the installed build's place
//! (D-99). On macOS, ditto unpacks `Skald.app`, Security.framework checks its code signature against Skald's
//! identifier and team, and one `renamex_np` exchanges it with the installed bundle, so the swap is whole or
//! not at all. The old bundle is left where the staged one was until the new build has started. Windows and
//! Linux builds are folders of files, updated file by file (`folder`).

use std::fs;
use std::path::Path;

use crate::folder;
use crate::place::Target;
#[cfg(target_os = "macos")]
use crate::update::disk;
use crate::update::{Error, Staged};
use crate::version::Version;

/// What the release workflow signs every Mac release with: Skald's identifier, a Developer ID certificate
/// from Apple, and team `Q4LJS2JYGD`, whose grants the microphone and Accessibility follow (D-34).
#[cfg(target_os = "macos")]
const REQUIREMENT: &str = r#"identifier "app.icebit.skald" and anchor apple generic and certificate leaf[subject.OU] = "Q4LJS2JYGD""#;

/// Unpacks `archive` beside the installed build, checks what it holds, and stages it.
pub(crate) fn unpack(target: &Target, archive: &Path, version: &Version) -> Result<Staged, Error> {
    match target.os {
        "macos" => unpack_bundle(target, archive, version),
        _ => folder::unpack(target, archive, version, folder::version_said),
    }
}

#[cfg(target_os = "macos")]
fn unpack_bundle(target: &Target, archive: &Path, version: &Version) -> Result<Staged, Error> {
    let unpacked = target.unpacked();
    let _ = fs::remove_dir_all(&unpacked);
    fs::create_dir_all(&unpacked).map_err(disk(&unpacked))?;
    let output = std::process::Command::new("/usr/bin/ditto")
        .arg("-x")
        .arg("-k")
        .arg(archive)
        .arg(&unpacked)
        .output()
        .map_err(|error| Error::Unpack(format!("ditto: {error}")))?;
    if !output.status.success() {
        return Err(Error::Unpack(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ));
    }
    let held: Vec<String> = fs::read_dir(&unpacked)
        .map_err(disk(&unpacked))?
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    if held != ["Skald.app"] {
        return Err(Error::Unpack(format!(
            "it holds {held:?}, not Skald.app alone"
        )));
    }
    let app = unpacked.join("Skald.app");
    check_code(&app, REQUIREMENT)?;
    let found = bundle_version(&app).unwrap_or_default();
    if found != version.to_string() {
        return Err(Error::Version {
            offered: version.to_string(),
            found,
        });
    }
    let staged = target.staged();
    if staged.exists() {
        fs::remove_dir_all(&staged).map_err(disk(&staged))?;
    }
    fs::rename(&app, &staged).map_err(disk(&staged))?;
    Ok(Staged {
        version: version.clone(),
        path: staged,
    })
}

#[cfg(not(target_os = "macos"))]
fn unpack_bundle(_: &Target, _: &Path, _: &Version) -> Result<Staged, Error> {
    Err(not_here())
}

/// A Mac bundle on another system.
#[cfg(not(target_os = "macos"))]
fn not_here() -> Error {
    Error::Unpack("a Mac bundle is updated on a Mac alone".into())
}

/// The staged build, where it is newer than `running`, or on Windows and Linux where its swap was cut short.
pub fn pending(target: &Target, running: &Version) -> Option<Staged> {
    if target.os != "macos" {
        return folder::pending(target, running);
    }
    let path = target.staged();
    let version: Version = bundle_version(&path)?.parse().ok()?;
    (version > *running).then_some(Staged { version, path })
}

/// Puts the staged build in the installed one's place, after checking its version once more and, on macOS,
/// its code signature, and keeps the old build until the new one has started.
pub fn swap(target: &Target, staged: &Staged) -> Result<(), Error> {
    match target.os {
        "macos" => swap_bundle(target, staged),
        _ => folder::swap(target, staged),
    }
}

#[cfg(target_os = "macos")]
fn swap_bundle(target: &Target, staged: &Staged) -> Result<(), Error> {
    still_staged(staged)?;
    check_code(&staged.path, REQUIREMENT)?;
    exchange(&staged.path, &target.installed)
}

/// The staged folder still holds the build that was staged. A swap made since, by another Skald started
/// from the same bundle, leaves the build it replaced there, which must not be put back.
#[cfg(target_os = "macos")]
fn still_staged(staged: &Staged) -> Result<(), Error> {
    let found = bundle_version(&staged.path).unwrap_or_default();
    if found != staged.version.to_string() {
        return Err(Error::Version {
            offered: staged.version.to_string(),
            found,
        });
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn swap_bundle(_: &Target, _: &Staged) -> Result<(), Error> {
    Err(not_here())
}

/// Deletes what an earlier update left beside the installed build: the build it replaced, and a download
/// or an unpacking cut short. A staged build newer than `running` is kept. Whether a build replaced by an
/// update was found, so the first start of the new one can say that Skald was updated.
pub fn tidy(target: &Target, running: &Version) -> bool {
    if target.os != "macos" {
        return folder::tidy(target, running);
    }
    let _ = fs::remove_dir_all(target.downloads());
    let _ = fs::remove_dir_all(target.unpacked());
    let path = target.staged();
    let found: Option<Version> = bundle_version(&path).and_then(|version| version.parse().ok());
    if found.as_ref().is_some_and(|version| version > running) {
        return false;
    }
    let _ = fs::remove_dir_all(&path);
    let _ = fs::remove_dir(&target.stage);
    found.is_some_and(|version| version < *running)
}

/// Deletes the staged build: the user turned updating off, or the check, after it was downloaded.
pub fn discard(target: &Target) {
    if target.os != "macos" {
        return folder::discard(target);
    }
    let _ = fs::remove_dir_all(target.staged());
    let _ = fs::remove_dir(&target.stage);
}

/// Exchanges two folders on the same volume in one step.
#[cfg(target_os = "macos")]
fn exchange(one: &Path, other: &Path) -> Result<(), Error> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let path = |path: &Path| {
        CString::new(path.as_os_str().as_bytes())
            .map_err(|_| Error::Disk(format!("{} holds a NUL", path.display())))
    };
    let (from, to) = (path(one)?, path(other)?);
    // SAFETY: two NUL-terminated paths that live through the call.
    if unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_SWAP) } != 0 {
        return Err(Error::Disk(format!(
            "{} could not take the place of {}: {}",
            one.display(),
            other.display(),
            std::io::Error::last_os_error()
        )));
    }
    Ok(())
}

/// Whether the bundle at `app` is whole, untouched, and satisfies `requirement`.
#[cfg(target_os = "macos")]
fn check_code(app: &Path, requirement: &str) -> Result<(), Error> {
    use core_foundation::url::CFURL;
    use security_framework::os::macos::code_signing::{Flags, SecRequirement, SecStaticCode};

    let refused = |error: security_framework::base::Error| Error::CodeSignature(error.to_string());
    let url = CFURL::from_path(app, true)
        .ok_or_else(|| Error::CodeSignature(format!("{} is not a path", app.display())))?;
    let code = SecStaticCode::from_path(&url, Flags::NONE).map_err(refused)?;
    let requirement: SecRequirement = requirement.parse().map_err(refused)?;
    code.check_validity(
        Flags::STRICT_VALIDATE | Flags::CHECK_ALL_ARCHITECTURES | Flags::CHECK_NESTED_CODE,
        &requirement,
    )
    .map_err(refused)
}

/// The version a bundle's `Info.plist` gives, which packaging/macos/bundle.sh writes as XML.
fn bundle_version(app: &Path) -> Option<String> {
    let plist = fs::read_to_string(app.join("Contents/Info.plist")).ok()?;
    let after = plist
        .split("<key>CFBundleShortVersionString</key>")
        .nth(1)?;
    let value = after.trim_start().strip_prefix("<string>")?;
    Some(value.split("</string>").next()?.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::tests::Scratch;

    fn v(text: &str) -> Version {
        text.parse().unwrap()
    }

    /// A folder shaped as a bundle of `version`, with `mark` inside to tell it from another.
    fn bundle(path: &Path, version: &str, mark: &str) {
        fs::create_dir_all(path.join("Contents/MacOS")).unwrap();
        fs::write(
            path.join("Contents/Info.plist"),
            format!(
                "<plist version=\"1.0\">\n<dict>\n\t<key>CFBundleShortVersionString</key>\n\t<string>{version}</string>\n</dict>\n</plist>\n"
            ),
        )
        .unwrap();
        fs::write(path.join("Contents/MacOS/skald"), mark).unwrap();
    }

    fn mark(path: &Path) -> String {
        fs::read_to_string(path.join("Contents/MacOS/skald")).unwrap_or_default()
    }

    fn target(scratch: &Scratch, installed: &str) -> Target {
        let target = Target::at(scratch.0.join("Skald.app"), "macos");
        bundle(&target.installed, installed, "installed");
        target
    }

    #[test]
    fn reads_the_version_the_bundle_gives() {
        let scratch = Scratch::new("plist");
        bundle(&scratch.0.join("Skald.app"), "0.1.1", "");
        assert_eq!(
            bundle_version(&scratch.0.join("Skald.app")).as_deref(),
            Some("0.1.1")
        );
        assert_eq!(bundle_version(&scratch.0.join("Other.app")), None);
    }

    #[test]
    fn a_newer_staged_build_is_pending_and_kept_and_an_older_one_is_deleted() {
        let scratch = Scratch::new("pending");
        let target = target(&scratch, "0.1.1");
        bundle(&target.staged(), "0.1.2", "staged");
        assert_eq!(
            pending(&target, &v("0.1.1")).map(|staged| staged.version),
            Some(v("0.1.2"))
        );
        assert!(!tidy(&target, &v("0.1.1")), "kept for the swap");
        assert!(target.staged().exists());

        assert_eq!(
            pending(&target, &v("0.1.2")),
            None,
            "the same version is nothing to install"
        );
        assert!(!tidy(&target, &v("0.1.2")));
        assert!(!target.staged().exists());
        assert!(!target.stage.exists(), "the empty stage goes too");
        assert!(target.installed.exists());
    }

    #[test]
    fn the_first_start_after_a_swap_deletes_the_old_build_and_names_it() {
        let scratch = Scratch::new("tidy");
        let target = target(&scratch, "0.1.2");
        bundle(&target.staged(), "0.1.1", "old");
        fs::create_dir_all(target.downloads()).unwrap();
        fs::write(target.downloads().join("Skald-0.1.3.zip"), "cut short").unwrap();
        assert!(tidy(&target, &v("0.1.2")));
        assert!(!target.stage.exists());
        assert_eq!(mark(&target.installed), "installed");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_swap_exchanges_the_two_bundles_whole() {
        let scratch = Scratch::new("swap");
        let target = target(&scratch, "0.1.1");
        bundle(&target.staged(), "0.1.2", "staged");
        exchange(&target.staged(), &target.installed).unwrap();
        assert_eq!(mark(&target.installed), "staged");
        assert_eq!(
            mark(&target.staged()),
            "installed",
            "the old build is kept beside it"
        );
        assert!(tidy(&target, &v("0.1.2")));
        assert_eq!(mark(&target.installed), "staged");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_build_swapped_out_since_it_was_staged_is_never_put_back() {
        let scratch = Scratch::new("swapped-since");
        let target = target(&scratch, "0.1.1");
        bundle(&target.staged(), "0.1.2", "staged");
        let staged = pending(&target, &v("0.1.1")).unwrap();
        exchange(&target.staged(), &target.installed).unwrap();
        assert!(matches!(
            swap(&target, &staged),
            Err(Error::Version { found, .. }) if found == "0.1.1"
        ));
        assert_eq!(mark(&target.installed), "staged");
        assert_eq!(mark(&target.staged()), "installed");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_swap_into_a_folder_turned_read_only_midway_changes_nothing() {
        use std::os::unix::fs::PermissionsExt;
        let scratch = Scratch::new("read-only-swap");
        let target = target(&scratch, "0.1.1");
        bundle(&target.staged(), "0.1.2", "staged");
        fs::set_permissions(&scratch.0, fs::Permissions::from_mode(0o555)).unwrap();
        let swapped = exchange(&target.staged(), &target.installed);
        fs::set_permissions(&scratch.0, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(matches!(swapped, Err(Error::Disk(_))));
        assert_eq!(mark(&target.installed), "installed");
        assert_eq!(mark(&target.staged()), "staged");
        assert!(
            pending(&target, &v("0.1.1")).is_some(),
            "still there for the next try"
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_swap_across_volumes_is_refused_and_changes_nothing() {
        let scratch = Scratch::new("volumes");
        let target = target(&scratch, "0.1.1");
        // /dev is a volume of its own on every Mac; nothing can be renamed into or out of it.
        let elsewhere = Path::new("/dev/null");
        assert!(matches!(
            exchange(&target.installed, elsewhere),
            Err(Error::Disk(_))
        ));
        assert_eq!(mark(&target.installed), "installed");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_code_signature_check_accepts_apples_own_app_and_refuses_an_unsigned_one() {
        let calculator = Path::new("/System/Applications/Calculator.app");
        check_code(calculator, "anchor apple").unwrap();
        assert!(
            matches!(
                check_code(calculator, REQUIREMENT),
                Err(Error::CodeSignature(_))
            ),
            "Apple's app is not Skald's team's"
        );
        let scratch = Scratch::new("unsigned");
        let target = target(&scratch, "0.1.1");
        assert!(matches!(
            check_code(&target.installed, REQUIREMENT),
            Err(Error::CodeSignature(_))
        ));
        assert!(
            REQUIREMENT
                .parse::<security_framework::os::macos::code_signing::SecRequirement>()
                .is_ok()
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn an_archive_of_an_unsigned_bundle_is_never_staged() {
        let scratch = Scratch::new("unpack");
        let target = target(&scratch, "0.1.1");
        let made = scratch.0.join("made");
        bundle(&made.join("Skald.app"), "0.1.2", "unsigned");
        let zip = scratch.0.join("Skald-0.1.2.zip");
        let status = std::process::Command::new("/usr/bin/ditto")
            .args(["-c", "-k", "--keepParent"])
            .arg(made.join("Skald.app"))
            .arg(&zip)
            .status()
            .unwrap();
        assert!(status.success());
        assert!(matches!(
            unpack(&target, &zip, &v("0.1.2")),
            Err(Error::CodeSignature(_))
        ));
        assert!(!target.staged().exists());

        fs::write(&zip, "not a zip").unwrap();
        assert!(matches!(
            unpack(&target, &zip, &v("0.1.2")),
            Err(Error::Unpack(_))
        ));
        assert!(!target.staged().exists());
        assert_eq!(mark(&target.installed), "installed");
    }
}
