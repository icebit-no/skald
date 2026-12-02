//! A version as semver orders it: `MAJOR.MINOR.PATCH`, a pre-release after `-`, build metadata after `+`.

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

/// Ordered by semver's precedence: a pre-release comes before the release of the same number, so 0.1.0-rc.2
/// is older than 0.1.0, and build metadata is ignored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    /// Empty for a release.
    pre: Vec<Identifier>,
}

/// One dot-separated part of a pre-release. A number comes before a word, numbers by value and words by
/// their ASCII text; the derived order follows the declaration, so `Number` stays first.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Identifier {
    Number(u64),
    Word(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotAVersion(pub String);

impl fmt::Display for NotAVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "«{}» is not a version", self.0)
    }
}

impl std::error::Error for NotAVersion {}

impl Version {
    /// Whether it is a pre-release, as `0.1.0-rc.2` is.
    pub fn is_pre_release(&self) -> bool {
        !self.pre.is_empty()
    }
}

impl FromStr for Version {
    type Err = NotAVersion;

    /// Takes a tag's leading `v`, as in `v0.1.0`.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let wrong = || NotAVersion(text.to_owned());
        let bare = text.strip_prefix('v').unwrap_or(text);
        let (rest, build) = match bare.split_once('+') {
            Some((rest, build)) => (rest, Some(build)),
            None => (bare, None),
        };
        if let Some(build) = build
            && !build.split('.').all(is_identifier)
        {
            return Err(wrong());
        }
        let (core, pre) = match rest.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (rest, None),
        };
        let numbers: Vec<u64> = core
            .split('.')
            .map(number)
            .collect::<Option<_>>()
            .ok_or_else(wrong)?;
        let [major, minor, patch] = numbers[..] else {
            return Err(wrong());
        };
        let pre = match pre {
            None => Vec::new(),
            Some(pre) => pre
                .split('.')
                .map(|part| {
                    if !is_identifier(part) {
                        None
                    } else if part.bytes().all(|b| b.is_ascii_digit()) {
                        number(part).map(Identifier::Number)
                    } else {
                        Some(Identifier::Word(part.to_owned()))
                    }
                })
                .collect::<Option<_>>()
                .ok_or_else(wrong)?,
        };
        Ok(Self {
            major,
            minor,
            patch,
            pre,
        })
    }
}

/// Digits without a leading zero, or `0` alone.
fn number(text: &str) -> Option<u64> {
    let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    (digits && !leading_zero)
        .then(|| text.parse().ok())
        .flatten()
}

fn is_identifier(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                // Part by part; where one runs out first, it is the older.
                (false, false) => self.pre.cmp(&other.pre),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `0.1.0-rc.2`, without a `v` and without build metadata.
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        for (index, part) in self.pre.iter().enumerate() {
            f.write_str(if index == 0 { "-" } else { "." })?;
            match part {
                Identifier::Number(number) => write!(f, "{number}")?,
                Identifier::Word(word) => f.write_str(word)?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> Version {
        text.parse().unwrap()
    }

    #[test]
    fn semver_orders_the_example_in_its_specification() {
        let ordered = [
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
            "1.0.1",
            "1.1.0",
            "2.0.0",
            "10.0.0",
        ];
        for pair in ordered.windows(2) {
            assert!(v(pair[0]) < v(pair[1]), "{} < {}", pair[0], pair[1]);
        }
    }

    #[test]
    fn a_pre_release_is_older_than_its_release_and_newer_than_the_one_before() {
        assert!(v("0.1.0-rc.2") < v("0.1.0"));
        assert!(v("0.1.0-rc.1") < v("0.1.0-rc.2"));
        assert!(v("0.1.0-rc.2") < v("0.1.1"));
        assert!(v("0.0.9") < v("0.1.0-rc.1"));
        assert!(v("0.1.0-rc.2").is_pre_release());
        assert!(!v("0.1.0").is_pre_release());
    }

    #[test]
    fn numbers_compare_by_value_and_a_tags_v_and_build_metadata_are_ignored() {
        assert!(v("0.9.0") < v("0.10.0"));
        assert!(v("0.1.0-rc.9") < v("0.1.0-rc.10"));
        assert_eq!(v("v0.1.0"), v("0.1.0"));
        assert_eq!(v("0.1.0+build.5").cmp(&v("0.1.0")), Ordering::Equal);
    }

    #[test]
    fn reads_back_as_written_without_its_v() {
        for text in ["0.1.0", "0.1.0-rc.2", "1.0.0-alpha.beta.1"] {
            assert_eq!(v(text).to_string(), text);
        }
        assert_eq!(v("v2.3.4-rc.1+abc").to_string(), "2.3.4-rc.1");
    }

    #[test]
    fn refuses_what_is_not_a_version() {
        for text in [
            "",
            "v",
            "1",
            "1.2",
            "1.2.3.4",
            "01.2.3",
            "1.2.3-",
            "1.2.3-rc..1",
            "1.2.3-rc.01",
            "1.2.3-rc_1",
            "1.2.3+",
            "latest",
            "1.2.x",
            " 1.2.3",
        ] {
            assert!(text.parse::<Version>().is_err(), "{text:?}");
        }
    }
}
