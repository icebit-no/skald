//! The public keys a release's `SHA256SUMS.sig` is checked against (D-99), built in from `update-keys.txt`,
//! which packaging/update/sign.sh signs a release for.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ring::signature::{ED25519, UnparsedPublicKey};

/// One raw 32-byte Ed25519 public key in base64 a line; `#` starts a comment line.
const LISTED: &str = include_str!("../update-keys.txt");

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Keys(Vec<[u8; 32]>);

impl Keys {
    /// The keys this build was made with.
    pub fn built_in() -> Self {
        Self::parse(LISTED).unwrap_or_default()
    }

    /// Reads keys in `update-keys.txt`'s form; the line that is not a key is the error.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut keys = Vec::new();
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let key = STANDARD
                .decode(line)
                .ok()
                .and_then(|bytes| <[u8; 32]>::try_from(bytes).ok())
                .ok_or_else(|| line.to_string())?;
            keys.push(key);
        }
        Ok(Self(keys))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether `signature` is an Ed25519 signature over `message` by one of the keys.
    pub fn verify(&self, message: &[u8], signature: &[u8]) -> bool {
        self.0.iter().any(|key| {
            UnparsedPublicKey::new(&ED25519, key)
                .verify(message, signature)
                .is_ok()
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    /// A key pair from a fixed seed, so a test signs as the release would.
    pub(crate) fn pair(seed: u8) -> Ed25519KeyPair {
        Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap()
    }

    pub(crate) fn listed(pairs: &[&Ed25519KeyPair]) -> Keys {
        let text: String = pairs
            .iter()
            .map(|pair| format!("{}\n", STANDARD.encode(pair.public_key().as_ref())))
            .collect();
        Keys::parse(&format!("# a comment\n\n{text}")).unwrap()
    }

    #[test]
    fn the_committed_file_reads_as_keys() {
        assert_eq!(
            Keys::parse(LISTED).map(|_| ()),
            Ok(()),
            "update-keys.txt holds a line that is not a key"
        );
    }

    #[test]
    fn a_signature_by_a_listed_key_verifies_and_nothing_else_does() {
        let release = pair(1);
        let other = pair(2);
        let keys = listed(&[&release]);
        let sums = b"0123  Skald-0.1.1.zip\n";
        let signature = release.sign(sums);
        assert!(keys.verify(sums, signature.as_ref()));
        assert!(
            !keys.verify(b"0123  Skald-0.1.2.zip\n", signature.as_ref()),
            "another file"
        );
        assert!(
            !keys.verify(sums, other.sign(sums).as_ref()),
            "a key not listed"
        );
        assert!(
            !keys.verify(sums, &[0; 64]),
            "64 bytes that are no signature"
        );
        assert!(!keys.verify(sums, b""), "no signature");
        assert!(
            !Keys::default().verify(sums, signature.as_ref()),
            "no key at all"
        );
    }

    #[test]
    fn a_second_key_verifies_beside_the_first() {
        let (old, new) = (pair(1), pair(2));
        let keys = listed(&[&old, &new]);
        assert!(keys.verify(b"sums", new.sign(b"sums").as_ref()));
        assert!(keys.verify(b"sums", old.sign(b"sums").as_ref()));
    }

    #[test]
    fn a_line_that_is_not_a_key_is_refused() {
        for line in [
            "not base64!",
            "AAAA",
            "QShIPQUsmZxL51HJKb7JrKFKAAK34bPeOQs/hmsYIIkA",
        ] {
            assert_eq!(Keys::parse(line), Err(line.to_string()));
        }
        assert!(Keys::parse("# only comments\n\n").unwrap().is_empty());
    }
}
