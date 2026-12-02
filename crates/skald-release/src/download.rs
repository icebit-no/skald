//! Fetching a release's files from GitHub for Skald to update itself (D-99): over HTTPS only, redirects to
//! GitHub's storage included, each file with a most it may hold.

use std::io::{Read, Write};
use std::time::Duration;

use ureq::Agent;
use ureq::http::{Request, header};

use crate::latest::tls;
use crate::update::Error;
use crate::version::Version;

/// Each release's files are under this, by its tag.
const DOWNLOADS: &str = "https://github.com/icebit-no/skald/releases/download/";

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const READ_TIMEOUT: Duration = Duration::from_secs(30);

/// The address of one of a release's files. Built from the version, so it points into Skald's releases
/// whatever GitHub's answer held.
pub fn url(version: &Version, file: &str) -> String {
    format!("{DOWNLOADS}v{version}/{file}")
}

/// The updater's only way to the network, so a test hands it files of its own.
pub trait Fetch {
    /// Writes what `url` serves into `into`. More than `most` bytes is [`Error::TooLarge`], and a write that
    /// fails is [`Error::Disk`].
    fn fetch(&self, url: &str, most: u64, into: &mut dyn Write) -> Result<(), Error>;
}

/// Fetches from GitHub. A proxy set in the environment is used; no cookie is kept or sent.
#[derive(Debug)]
pub struct Downloader {
    agent: Agent,
    user_agent: String,
}

impl Downloader {
    /// `version` is this build's, sent as `User-Agent: Skald/<version>`, as with the release check.
    pub fn new(version: &str) -> Self {
        let agent = Agent::config_builder()
            .tls_config(tls())
            .https_only(true)
            .http_status_as_error(false)
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_per_read(Some(READ_TIMEOUT))
            .build()
            .new_agent();
        Self {
            agent,
            user_agent: format!("Skald/{version}"),
        }
    }
}

impl Fetch for Downloader {
    fn fetch(&self, url: &str, most: u64, into: &mut dyn Write) -> Result<(), Error> {
        let request = Request::get(url)
            .header(header::USER_AGENT, &self.user_agent)
            .body(())
            .map_err(|error| Error::Connection(error.to_string()))?;
        let mut response = self
            .agent
            .run(request)
            .map_err(|error| Error::Connection(error.to_string()))?;
        let status = response.status().as_u16();
        let file = url.rsplit('/').next().unwrap_or(url).to_string();
        if status != 200 {
            return Err(Error::Status { file, code: status });
        }
        let mut body = response.body_mut().as_reader();
        copy(&mut body, into, most, &file)
    }
}

/// Copies at most `most` bytes, telling a failed read from a failed write.
pub(crate) fn copy(
    from: &mut dyn Read,
    into: &mut dyn Write,
    most: u64,
    file: &str,
) -> Result<(), Error> {
    let mut buffer = vec![0; 64 * 1024];
    let mut copied: u64 = 0;
    loop {
        let read = match from.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(Error::Connection(error.to_string())),
        };
        copied += read as u64;
        if copied > most {
            return Err(Error::TooLarge(file.to_string()));
        }
        into.write_all(&buffer[..read])
            .map_err(|error| Error::Disk(format!("{file}: {error}")))?;
    }
    into.flush()
        .map_err(|error| Error::Disk(format!("{file}: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_file_is_under_its_tag_in_skalds_repository() {
        let version: Version = "0.1.1".parse().unwrap();
        assert_eq!(
            url(&version, "SHA256SUMS.sig"),
            "https://github.com/icebit-no/skald/releases/download/v0.1.1/SHA256SUMS.sig"
        );
    }

    /// A writer that fails as a full disk does, after `room` bytes.
    struct Full {
        room: usize,
    }

    impl Write for Full {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if bytes.len() > self.room {
                return Err(std::io::Error::from(std::io::ErrorKind::StorageFull));
            }
            self.room -= bytes.len();
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn copies_up_to_the_most_and_tells_a_full_disk_from_the_network() {
        let mut into = Vec::new();
        copy(&mut &b"twelve bytes"[..], &mut into, 12, "f").unwrap();
        assert_eq!(into, b"twelve bytes");
        assert!(matches!(
            copy(&mut &b"thirteen byte"[..], &mut Vec::new(), 12, "f"),
            Err(Error::TooLarge(_))
        ));
        assert!(matches!(
            copy(&mut &[0u8; 100][..], &mut Full { room: 10 }, 1000, "f"),
            Err(Error::Disk(_))
        ));

        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::from(std::io::ErrorKind::ConnectionReset))
            }
        }
        assert!(matches!(
            copy(&mut Broken, &mut Vec::new(), 10, "f"),
            Err(Error::Connection(_))
        ));
    }
}
