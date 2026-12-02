//! Whether a newer Skald is out (D-98): GitHub's newest release, compared with this build by semver, when a
//! check is due, and how this Skald was installed, which decides how it is updated. Nothing is downloaded or
//! installed.
//!
//! A check is one request, `GET https://api.github.com/repos/icebit-no/skald/releases/latest`, with
//! `User-Agent: Skald/<version>` and the two headers GitHub's API asks for. It carries no identifier, no
//! setting and no cookie; GitHub sees the request and the address it comes from. Nothing else is contacted.

mod install;
mod latest;
mod schedule;
mod version;

pub use install::Install;
pub use latest::{Checker, Error, LATEST_URL, Release, parse};
pub use schedule::{EVERY, FIRST_AFTER, Schedule};
pub use version::{NotAVersion, Version};
