//! Asking GitHub for Skald's newest release: one GET with three headers, and the tag read from the answer.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use ureq::Agent;
use ureq::http::{Request, header};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::version::Version;

/// GitHub's newest release of Skald. The endpoint leaves out drafts and pre-releases.
pub const LATEST_URL: &str = "https://api.github.com/repos/icebit-no/skald/releases/latest";

/// Each release's page is under this, by its tag.
const RELEASES_PAGE: &str = "https://github.com/icebit-no/skald/releases/tag/";

/// The answer, release notes and assets included, is a few kilobytes; more than this is not GitHub's answer.
const MOST_BYTES: u64 = 1024 * 1024;

const TIMEOUT: Duration = Duration::from_secs(15);

/// A stable release of Skald, as GitHub names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
}

impl Release {
    /// Offered only to an older build: a pre-release build hears of the release of its own number, and a
    /// build of the same version or newer hears of nothing.
    pub fn is_newer_than(&self, build: &Version) -> bool {
        self.version > *build
    }

    /// The release's page on GitHub. Built from the version read, so it points into Skald's repository
    /// whatever the answer held.
    pub fn page(&self) -> String {
        format!("{RELEASES_PAGE}v{}", self.version)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// No answer: no network, a name that does not resolve, a certificate refused, a timeout.
    Connection(String),
    /// GitHub answered with an error, as 403 when its limit per address is reached.
    Status(u16),
    /// An answer that is not a release of Skald this version understands.
    Unreadable(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Connection(reason) => write!(f, "no answer from GitHub: {reason}"),
            Self::Status(code) => write!(f, "GitHub answered HTTP {code}"),
            Self::Unreadable(reason) => write!(f, "GitHub's answer could not be read: {reason}"),
        }
    }
}

impl std::error::Error for Error {}

/// The fields read from the answer; the rest is ignored.
#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

/// Reads GitHub's answer. A draft, a pre-release, or a tag that names a pre-release is refused, since the
/// endpoint gives none of them and only a stable release is offered.
pub fn parse(answer: &str) -> Result<Release, Error> {
    let answer: Answer =
        serde_json::from_str(answer).map_err(|error| Error::Unreadable(error.to_string()))?;
    if answer.draft || answer.prerelease {
        return Err(Error::Unreadable(format!(
            "{} is a draft or a pre-release",
            answer.tag_name
        )));
    }
    let version: Version = answer
        .tag_name
        .parse()
        .map_err(|error: crate::version::NotAVersion| Error::Unreadable(error.to_string()))?;
    if version.is_pre_release() {
        return Err(Error::Unreadable(format!(
            "{} names a pre-release",
            answer.tag_name
        )));
    }
    Ok(Release { version })
}

/// TLS through rustls with ring, the certificates checked by the system's own verifier, as for a model's
/// download, so a certificate the user's system trusts or revokes counts the same here.
pub(crate) fn tls() -> TlsConfig {
    TlsConfig::builder()
        .provider(TlsProvider::Rustls)
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build()
}

/// Asks GitHub for the newest release. Made once per check; it keeps nothing between checks.
#[derive(Debug)]
pub struct Checker {
    agent: Agent,
    user_agent: String,
}

impl Checker {
    /// `version` is this build's, sent as `User-Agent: Skald/<version>`, which GitHub requires. A proxy set
    /// in the environment is used. No cookies are kept or sent.
    pub fn new(version: &str) -> Self {
        let agent = Agent::config_builder()
            .tls_config(tls())
            .https_only(true)
            .http_status_as_error(false)
            .timeout_global(Some(TIMEOUT))
            .build()
            .new_agent();
        Self {
            agent,
            user_agent: format!("Skald/{version}"),
        }
    }

    /// The request, whole: the HTTP client adds only the `Host` header.
    fn request(&self) -> Request<()> {
        Request::get(LATEST_URL)
            .header(header::USER_AGENT, &self.user_agent)
            // GitHub's media type and the version of its API the answer is read in, as its documentation
            // asks every client to send.
            .header(header::ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .body(())
            .expect("a fixed address and fixed header names make a valid request")
    }

    /// Blocks until GitHub answers or the request times out.
    pub fn latest(&self) -> Result<Release, Error> {
        let mut response = self
            .agent
            .run(self.request())
            .map_err(|error| Error::Connection(error.to_string()))?;
        let status = response.status().as_u16();
        if status != 200 {
            return Err(Error::Status(status));
        }
        let body = response
            .body_mut()
            .with_config()
            .limit(MOST_BYTES)
            .read_to_string()
            .map_err(|error| Error::Connection(error.to_string()))?;
        parse(&body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> Version {
        text.parse().unwrap()
    }

    /// The fields GitHub's answer has around the three read, shortened.
    fn answer(tag: &str, draft: bool, prerelease: bool) -> String {
        format!(
            r#"{{
                "url": "https://api.github.com/repos/icebit-no/skald/releases/1",
                "html_url": "https://github.com/icebit-no/skald/releases/tag/{tag}",
                "id": 1,
                "tag_name": "{tag}",
                "target_commitish": "main",
                "name": "Skald {tag}",
                "draft": {draft},
                "prerelease": {prerelease},
                "created_at": "2026-12-01T10:00:00Z",
                "published_at": "2026-12-01T10:05:00Z",
                "assets": [{{"name": "Skald-0.1.1.zip", "size": 52000000}}],
                "body": "Rettar ein feil."
            }}"#
        )
    }

    #[test]
    fn reads_the_newest_release_from_githubs_answer() {
        let release = parse(&answer("v0.1.1", false, false)).unwrap();
        assert_eq!(release.version, v("0.1.1"));
        assert_eq!(
            release.page(),
            "https://github.com/icebit-no/skald/releases/tag/v0.1.1"
        );
    }

    #[test]
    fn refuses_a_draft_a_pre_release_and_what_is_not_a_release() {
        for refused in [
            answer("v0.1.1", true, false),
            answer("v0.1.1", false, true),
            answer("v0.2.0-rc.1", false, false),
            answer("nightly", false, false),
            r#"{"message": "Not Found", "status": "404"}"#.to_owned(),
            "<html>".to_owned(),
            String::new(),
        ] {
            assert!(
                matches!(parse(&refused), Err(Error::Unreadable(_))),
                "{refused}"
            );
        }
    }

    #[test]
    fn the_page_is_skalds_own_whatever_the_answer_links() {
        let mut text = answer("v0.1.1", false, false);
        text = text.replace(
            "https://github.com/icebit-no/skald/releases/tag/v0.1.1",
            "https://example.com/",
        );
        assert_eq!(
            parse(&text).unwrap().page(),
            "https://github.com/icebit-no/skald/releases/tag/v0.1.1"
        );
    }

    #[test]
    fn a_release_is_offered_only_to_an_older_build() {
        let release = Release {
            version: v("0.1.0"),
        };
        assert!(
            release.is_newer_than(&v("0.1.0-rc.2")),
            "rc.2 hears of 0.1.0"
        );
        assert!(release.is_newer_than(&v("0.0.9")));
        assert!(!release.is_newer_than(&v("0.1.0")), "the same version");
        assert!(
            !release.is_newer_than(&v("0.1.1-rc.1")),
            "a newer pre-release"
        );
        assert!(!release.is_newer_than(&v("0.2.0")));
    }

    #[test]
    fn sends_the_user_agent_and_the_headers_githubs_api_asks_for_and_nothing_else() {
        let request = Checker::new("0.1.0").request();
        assert_eq!(request.method(), "GET");
        assert_eq!(request.uri(), LATEST_URL);
        let headers: Vec<(String, &str)> = request
            .headers()
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_str().unwrap()))
            .collect();
        assert_eq!(
            headers,
            [
                ("user-agent".to_owned(), "Skald/0.1.0"),
                ("accept".to_owned(), "application/vnd.github+json"),
                ("x-github-api-version".to_owned(), "2022-11-28"),
            ]
        );
    }
}
