//! Reading a release's `SHA256SUMS`, as `sha256sum` writes it: a checksum in hex, a space, a space or `*`,
//! and the file's name.

/// The SHA-256 `sums` gives for exactly `file`. `None` where no line names it, or more than one does.
pub fn checksum_of(sums: &str, file: &str) -> Option<[u8; 32]> {
    let mut found = None;
    for line in sums.lines() {
        let Some((hex, rest)) = line.split_once(' ') else {
            continue;
        };
        let name = rest.strip_prefix([' ', '*']).unwrap_or(rest);
        if name != file {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some(from_hex(hex)?);
    }
    found
}

fn from_hex(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 || !hex.is_ascii() {
        return None;
    }
    let mut bytes = [0; 32];
    for (byte, pair) in bytes.iter_mut().zip(hex.as_bytes().chunks(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZIP: &str = "aa00000000000000000000000000000000000000000000000000000000000001";
    const WINDOWS: &str = "bb00000000000000000000000000000000000000000000000000000000000002";

    fn sums() -> String {
        format!(
            "{ZIP}  Skald-0.1.1.zip\n{WINDOWS}  skald-0.1.1-windows-x86_64.zip\n\
             cc00000000000000000000000000000000000000000000000000000000000003  skald-0.1.1-linux-x86_64.tar.gz\n"
        )
    }

    #[test]
    fn finds_the_line_for_exactly_its_own_archive() {
        let zip = checksum_of(&sums(), "Skald-0.1.1.zip").unwrap();
        assert_eq!(zip[0], 0xaa);
        assert_eq!(zip[31], 0x01);
        assert_eq!(
            checksum_of(&sums(), "skald-0.1.1-windows-x86_64.zip").unwrap()[0],
            0xbb
        );
        assert_eq!(
            checksum_of(&sums(), "Skald-0.1.0.zip"),
            None,
            "another version"
        );
        assert_eq!(checksum_of(&sums(), "Skald-0.1.1"), None, "part of a name");
        assert_eq!(
            checksum_of(&sums(), "skald-0.1.1.zip"),
            None,
            "another case"
        );
    }

    #[test]
    fn reads_the_binary_mark_and_refuses_a_name_given_twice_or_a_bad_checksum() {
        assert!(checksum_of(&format!("{ZIP} *Skald-0.1.1.zip\n"), "Skald-0.1.1.zip").is_some());
        assert_eq!(
            checksum_of(
                &format!("{ZIP}  Skald-0.1.1.zip\n{WINDOWS}  Skald-0.1.1.zip\n"),
                "Skald-0.1.1.zip"
            ),
            None
        );
        assert_eq!(
            checksum_of(
                &format!("{}  Skald-0.1.1.zip\n", &ZIP[1..]),
                "Skald-0.1.1.zip"
            ),
            None
        );
        assert_eq!(
            checksum_of(
                &format!("{}g  Skald-0.1.1.zip\n", &ZIP[1..]),
                "Skald-0.1.1.zip"
            ),
            None
        );
        assert_eq!(checksum_of("", "Skald-0.1.1.zip"), None);
    }
}
