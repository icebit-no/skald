//! Numbers and times in the words the window shows them in, the same as `skald` prints them in bokmål, and
//! in nynorsk where the interface is (D-66).

use skald_core::config::Language;

/// A size in gigabytes or megabytes with a decimal comma: «3,1 GB», «850 MB».
pub(crate) fn size(bytes: u64) -> String {
    const MB: f64 = 1_000_000.0;
    const GB: f64 = 1_000_000_000.0;
    let bytes = bytes as f64;
    if bytes >= GB {
        format!("{:.1} GB", bytes / GB).replace('.', ",")
    } else {
        format!("{:.0} MB", bytes / MB)
    }
}

/// How much of a file has arrived: «1,2 av 3,1 GB».
pub(crate) fn part_of(received: u64, total: u64) -> String {
    let total_text = size(total);
    let unit = total_text.rsplit(' ').next().unwrap_or("");
    let received_text = size(received);
    match received_text.strip_suffix(&format!(" {unit}")) {
        Some(number) => format!("{number} av {total_text}"),
        None => format!("{received_text} av {total_text}"),
    }
}

/// «brukt 12 ganger», «brukt 12 gonger» in nynorsk.
pub(crate) fn times_applied(count: u32, say: Language) -> String {
    match count {
        0 => say.pick("ikke brukt ennå", "ikkje brukt enno").to_owned(),
        1 => say.pick("brukt 1 gang", "brukt 1 gong").to_owned(),
        n => say.pick(format!("brukt {n} ganger"), format!("brukt {n} gonger")),
    }
}

/// How long ago a take ended; `None` when the time is unknown.
pub(crate) fn ago(unix_ms: i64, now_ms: i64, say: Language) -> Option<String> {
    if unix_ms <= 0 {
        return None;
    }
    let minutes = (now_ms - unix_ms).max(0) / 60_000;
    let (hours, days) = (minutes / 60, minutes / (60 * 24));
    Some(match (days, hours, minutes) {
        (0, 0, 0) => say.pick("nå nettopp", "akkurat no").to_owned(),
        (0, 0, 1) => say
            .pick("for 1 minutt siden", "for 1 minutt sidan")
            .to_owned(),
        (0, 0, n) => say.pick(
            format!("for {n} minutter siden"),
            format!("for {n} minutt sidan"),
        ),
        (0, 1, _) => say.pick("for 1 time siden", "for 1 time sidan").to_owned(),
        (0, n, _) => say.pick(
            format!("for {n} timer siden"),
            format!("for {n} timar sidan"),
        ),
        (1, _, _) => say.pick("for 1 dag siden", "for 1 dag sidan").to_owned(),
        (n, _, _) => say.pick(
            format!("for {n} dager siden"),
            format!("for {n} dagar sidan"),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_have_a_decimal_comma() {
        assert_eq!(size(3_095_033_483), "3,1 GB");
        assert_eq!(size(850_000_000), "850 MB");
        assert_eq!(part_of(1_200_000_000, 3_095_033_483), "1,2 av 3,1 GB");
        assert_eq!(part_of(40_000_000, 3_095_033_483), "40 MB av 3,1 GB");
    }

    #[test]
    fn counts_and_times_read_as_the_command_line_prints_them() {
        let say = Language::Bokmal;
        assert_eq!(times_applied(0, say), "ikke brukt ennå");
        assert_eq!(times_applied(1, say), "brukt 1 gang");
        assert_eq!(times_applied(12, say), "brukt 12 ganger");
        let now = 1_795_800_000_000;
        assert_eq!(ago(now - 5_000, now, say).as_deref(), Some("nå nettopp"));
        assert_eq!(
            ago(now - 3 * 60_000, now, say).as_deref(),
            Some("for 3 minutter siden")
        );
        assert_eq!(
            ago(now - 26 * 3_600_000, now, say).as_deref(),
            Some("for 1 dag siden")
        );
        assert_eq!(ago(0, now, say), None);
    }

    #[test]
    fn counts_and_times_in_nynorsk() {
        let say = Language::Nynorsk;
        assert_eq!(times_applied(0, say), "ikkje brukt enno");
        assert_eq!(times_applied(1, say), "brukt 1 gong");
        assert_eq!(times_applied(12, say), "brukt 12 gonger");
        let now = 1_795_800_000_000;
        let ago = |ms| ago(now - ms, now, say);
        assert_eq!(ago(5_000).as_deref(), Some("akkurat no"));
        assert_eq!(ago(60_000).as_deref(), Some("for 1 minutt sidan"));
        assert_eq!(ago(3 * 60_000).as_deref(), Some("for 3 minutt sidan"));
        assert_eq!(ago(5 * 3_600_000).as_deref(), Some("for 5 timar sidan"));
        assert_eq!(ago(3 * 86_400_000).as_deref(), Some("for 3 dagar sidan"));
    }
}
