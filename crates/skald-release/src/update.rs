//! Downloading, checking and staging a release beside the installed build (D-99). Nothing that arrives is
//! unpacked before `SHA256SUMS.sig` verifies with a key this build trusts and the archive matches the
//! checksum `SHA256SUMS` gives for it, and nothing unpacked is staged before it proves to be Skald, signed
//! by its team, of the version offered.

use std::fmt;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use ring::digest::{Context, SHA256};

use crate::download::{Fetch, url};
use crate::keys::Keys;
use crate::place::Target;
use crate::sums::checksum_of;
use crate::version::Version;

/// `SHA256SUMS` names three archives in some 300 bytes.
const MOST_SUMS: u64 = 64 * 1024;
/// An Ed25519 signature is 64 bytes.
const MOST_SIGNATURE: u64 = 1024;
/// The archives are some 30 to 60 MB.
const MOST_ARCHIVE: u64 = 1024 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// No answer from GitHub, a broken connection or a timeout.
    Connection(String),
    /// GitHub answered a file's request with another status than 200; 404 where the release lacks it.
    Status { file: String, code: u16 },
    /// A file larger than it can be.
    TooLarge(String),
    /// `SHA256SUMS.sig` is not a signature of `SHA256SUMS` by a key this build trusts.
    Signature,
    /// `SHA256SUMS` does not name this system's archive exactly once.
    NotListed(String),
    /// The archive's SHA-256 is not the one `SHA256SUMS` gives.
    Checksum(String),
    /// The archive could not be unpacked, or holds something other than Skald.
    Unpack(String),
    /// What was unpacked is not signed by Skald's team with Skald's identifier.
    CodeSignature(String),
    /// What was unpacked says another version than the one offered.
    Version { offered: String, found: String },
    /// A file could not be read, written, renamed or deleted: a full disk, a folder turned read-only.
    Disk(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Connection(reason) => write!(f, "no answer from GitHub: {reason}"),
            Self::Status { file, code } => write!(f, "GitHub answered HTTP {code} for {file}"),
            Self::TooLarge(file) => write!(f, "{file} is larger than it can be"),
            Self::Signature => {
                f.write_str("SHA256SUMS.sig is not signed with a key this build trusts")
            }
            Self::NotListed(file) => write!(f, "SHA256SUMS does not name {file} once"),
            Self::Checksum(file) => write!(f, "{file} does not match its checksum in SHA256SUMS"),
            Self::Unpack(reason) => write!(f, "the archive could not be unpacked: {reason}"),
            Self::CodeSignature(reason) => {
                write!(f, "the new build's code signature was refused: {reason}")
            }
            Self::Version { offered, found } => {
                write!(f, "the new build says version {found}, not {offered}")
            }
            Self::Disk(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for Error {}

/// A file operation's error, with the path it was on.
pub(crate) fn disk(path: &Path) -> impl Fn(std::io::Error) -> Error + '_ {
    move |error| Error::Disk(format!("{}: {error}", path.display()))
}

/// A build downloaded, checked and staged beside the installed one, waiting for the swap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Staged {
    pub version: Version,
    pub(crate) path: PathBuf,
}

/// Fetches a release's files and stages it. Made once per update; it keeps nothing between updates.
pub struct Updater<F> {
    fetch: F,
    keys: Keys,
}

impl<F: Fetch> Updater<F> {
    pub fn new(fetch: F, keys: Keys) -> Self {
        Self { fetch, keys }
    }

    /// Downloads `version` for `target`, checks it, and stages it beside the installed build, in place of
    /// anything staged before. Blocks until it is done; what it leaves behind on an error is deleted.
    pub fn stage(&self, target: &Target, version: &Version) -> Result<Staged, Error> {
        let staged = self
            .download(target, version)
            .and_then(|archive| crate::stage::unpack(target, &archive, version));
        let _ = fs::remove_dir_all(target.downloads());
        let _ = fs::remove_dir_all(target.unpacked());
        staged
    }

    /// The release's three files, with the signature and the archive's checksum checked; the archive's path.
    fn download(&self, target: &Target, version: &Version) -> Result<PathBuf, Error> {
        let downloads = target.downloads();
        let _ = fs::remove_dir_all(&downloads);
        fs::create_dir_all(&downloads).map_err(disk(&downloads))?;

        let mut sums = Vec::new();
        self.fetch
            .fetch(&url(version, "SHA256SUMS"), MOST_SUMS, &mut sums)?;
        let mut signature = Vec::new();
        self.fetch.fetch(
            &url(version, "SHA256SUMS.sig"),
            MOST_SIGNATURE,
            &mut signature,
        )?;
        if !self.keys.verify(&sums, &signature) {
            return Err(Error::Signature);
        }

        let name = target.archive(version);
        let expected = std::str::from_utf8(&sums)
            .ok()
            .and_then(|sums| checksum_of(sums, &name))
            .ok_or_else(|| Error::NotListed(name.clone()))?;
        let path = downloads.join(&name);
        let file = File::create(&path).map_err(disk(&path))?;
        let mut hashing = Hashing {
            file,
            digest: Context::new(&SHA256),
        };
        self.fetch
            .fetch(&url(version, &name), MOST_ARCHIVE, &mut hashing)?;
        hashing.file.sync_all().map_err(disk(&path))?;
        if hashing.digest.finish().as_ref() != expected {
            return Err(Error::Checksum(name));
        }
        Ok(path)
    }
}

/// A file that hashes what is written to it.
struct Hashing {
    file: File,
    digest: Context,
}

impl Write for Hashing {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let written = self.file.write(bytes)?;
        self.digest.update(&bytes[..written]);
        Ok(written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::keys::tests::{listed, pair};
    use ring::signature::Ed25519KeyPair;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A folder of its own for a test, deleted when the test ends.
    pub(crate) struct Scratch(pub(crate) PathBuf);

    impl Scratch {
        pub(crate) fn new(name: &str) -> Self {
            static COUNT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "skald-release-{name}-{}-{}",
                std::process::id(),
                COUNT.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            make_writable(&self.0);
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(unix)]
    pub(crate) fn make_writable(path: &Path) {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(entries) = fs::read_dir(path) {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
            for entry in entries.flatten() {
                if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                    make_writable(&entry.path());
                }
            }
        }
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
    }

    #[cfg(not(unix))]
    pub(crate) fn make_writable(_: &Path) {}

    /// A release as files by address, as GitHub would serve them.
    pub(crate) struct Served(pub(crate) HashMap<String, Vec<u8>>);

    impl Fetch for Served {
        fn fetch(&self, url: &str, most: u64, into: &mut dyn Write) -> Result<(), Error> {
            let file = url.rsplit('/').next().unwrap().to_string();
            let bytes = self.0.get(url).ok_or(Error::Status {
                file: file.clone(),
                code: 404,
            })?;
            crate::download::copy(&mut bytes.as_slice(), into, most, &file)
        }
    }

    pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
        ring::digest::digest(&SHA256, bytes)
            .as_ref()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    /// `archive` released as `version` for macOS, signed by `signer`.
    pub(crate) fn release(version: &str, archive: &[u8], signer: &Ed25519KeyPair) -> Served {
        let v: Version = version.parse().unwrap();
        let name = format!("Skald-{version}.zip");
        let sums = format!(
            "{}  {name}\n{}  skald-{version}-windows-x86_64.zip\n",
            sha256_hex(archive),
            sha256_hex(b"windows")
        );
        let signature = signer.sign(sums.as_bytes()).as_ref().to_vec();
        Served(HashMap::from([
            (url(&v, "SHA256SUMS"), sums.into_bytes()),
            (url(&v, "SHA256SUMS.sig"), signature),
            (url(&v, &name), archive.to_vec()),
        ]))
    }

    fn target(scratch: &Scratch) -> Target {
        let installed = scratch.0.join("Skald.app");
        fs::create_dir_all(&installed).unwrap();
        Target::at(installed, "macos")
    }

    fn v(text: &str) -> Version {
        text.parse().unwrap()
    }

    #[test]
    fn downloads_a_release_signed_with_a_trusted_key_and_matching_its_checksum() {
        let scratch = Scratch::new("download");
        let target = target(&scratch);
        let signer = pair(1);
        let updater = Updater::new(release("0.1.1", b"the zip", &signer), listed(&[&signer]));
        let archive = updater.download(&target, &v("0.1.1")).unwrap();
        assert_eq!(archive, target.downloads().join("Skald-0.1.1.zip"));
        assert_eq!(fs::read(archive).unwrap(), b"the zip");
    }

    #[test]
    fn refuses_a_release_whose_signature_or_checksum_is_wrong() {
        let scratch = Scratch::new("refuse");
        let target = target(&scratch);
        let (signer, stranger) = (pair(1), pair(2));
        let version = v("0.1.1");

        let updater = Updater::new(release("0.1.1", b"zip", &stranger), listed(&[&signer]));
        assert_eq!(updater.download(&target, &version), Err(Error::Signature));

        let mut served = release("0.1.1", b"zip", &signer);
        served.0.remove(&url(&version, "SHA256SUMS.sig"));
        let updater = Updater::new(served, listed(&[&signer]));
        assert!(
            matches!(
                updater.download(&target, &version),
                Err(Error::Status { code: 404, .. })
            ),
            "a release without a signature"
        );

        let mut served = release("0.1.1", b"zip", &signer);
        served
            .0
            .insert(url(&version, "Skald-0.1.1.zip"), b"another zip".to_vec());
        let updater = Updater::new(served, listed(&[&signer]));
        assert_eq!(
            updater.download(&target, &version),
            Err(Error::Checksum("Skald-0.1.1.zip".into()))
        );

        // A signed SHA256SUMS of an older release, served under the newer one's tag.
        let older = release("0.1.0", b"old zip", &signer);
        let mut served = release("0.1.1", b"zip", &signer);
        for file in ["SHA256SUMS", "SHA256SUMS.sig"] {
            let bytes = older.0[&url(&v("0.1.0"), file)].clone();
            served.0.insert(url(&version, file), bytes);
        }
        let updater = Updater::new(served, listed(&[&signer]));
        assert_eq!(
            updater.download(&target, &version),
            Err(Error::NotListed("Skald-0.1.1.zip".into()))
        );
    }

    #[test]
    fn a_failed_stage_leaves_nothing_behind() {
        let scratch = Scratch::new("leftovers");
        let target = target(&scratch);
        let signer = pair(1);
        let mut served = release("0.1.1", b"zip", &signer);
        served
            .0
            .insert(url(&v("0.1.1"), "Skald-0.1.1.zip"), b"tampered".to_vec());
        let updater = Updater::new(served, listed(&[&signer]));
        assert!(updater.stage(&target, &v("0.1.1")).is_err());
        assert!(!target.downloads().exists());
        assert!(!target.unpacked().exists());
        assert!(!target.staged().exists());
        assert!(target.installed().exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_written_stops_the_download() {
        use std::os::unix::fs::PermissionsExt;
        let scratch = Scratch::new("read-only");
        let target = target(&scratch);
        fs::create_dir_all(&target.stage).unwrap();
        fs::set_permissions(&target.stage, fs::Permissions::from_mode(0o555)).unwrap();
        let signer = pair(1);
        let updater = Updater::new(release("0.1.1", b"zip", &signer), listed(&[&signer]));
        assert!(matches!(
            updater.stage(&target, &v("0.1.1")),
            Err(Error::Disk(_))
        ));
        assert!(target.installed().exists());
    }
}
