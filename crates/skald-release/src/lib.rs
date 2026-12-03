//! Whether a newer Skald is out (D-98): GitHub's newest release, compared with this build by semver, when a
//! check is due, and how this Skald was installed, which decides how it is updated. Where no package manager
//! installed it, Skald downloads the release, checks it and stages it beside itself, and swaps it in (D-99).
//!
//! A check is one request, `GET https://api.github.com/repos/icebit-no/skald/releases/latest`, with
//! `User-Agent: Skald/<version>` and the two headers GitHub's API asks for. It carries no identifier, no
//! setting and no cookie; GitHub sees the request and the address it comes from. An update fetches three
//! files of that release from `https://github.com/icebit-no/skald/releases/download/v<version>/` the same
//! way. Nothing else is contacted.

mod download;
mod folder;
mod idle;
mod install;
mod keys;
mod latest;
mod place;
mod schedule;
mod stage;
mod sums;
mod update;
mod version;

pub use download::{Downloader, Fetch};
pub use idle::{Moment, NO_INPUT_FOR, NO_TAKE_FOR, quiet};
pub use install::Install;
pub use keys::Keys;
pub use latest::{Checker, Error, LATEST_URL, Release, parse};
pub use place::{Fixed, RELEASED, Target};
pub use schedule::{EVERY, FIRST_AFTER, Schedule};
pub use stage::{discard, pending, swap, tidy};
pub use update::{Error as UpdateError, Staged, Updater};
pub use version::{NotAVersion, Version};
