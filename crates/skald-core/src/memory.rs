//! How much memory Skald takes where the speech model computes, for the menu and the settings window (D-111).
//! The engine asks the system; this holds the answer and the words for its numbers, the same in both.

/// Whether the speech model lies in memory.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ModelInMemory {
    /// On its way in, at start, in place of another, or again.
    #[default]
    Loading,
    Loaded,
    /// Out of memory until the next take, because the user freed it or it went unused.
    Freed,
}

/// Whose memory the model lies in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// A graphics card's own.
    Card,
    /// The machine's, which the processor and a GPU without memory of its own share, as on a Mac.
    Machine,
}

/// The memory the model computes in, in bytes, as it was when asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Memory {
    pub place: Place,
    pub total: u64,
    /// What Skald takes, its windows and the engine's own room included.
    pub skald: u64,
    /// What everything else takes.
    pub others: u64,
}

impl Memory {
    /// The parts held to the whole: Skald's first, since it is what the user can do something about. `None`
    /// where the whole is not known.
    pub fn new(place: Place, total: u64, skald: u64, others: u64) -> Option<Self> {
        let skald = skald.min(total);
        (total > 0).then(|| Self {
            place,
            total,
            skald,
            others: others.min(total - skald),
        })
    }

    pub fn free(&self) -> u64 {
        self.total - self.skald - self.others
    }

    /// What Skald takes of the whole, in whole percent.
    pub fn percent(&self) -> u32 {
        (self.skald as f64 / self.total as f64 * 100.0).round() as u32
    }

    /// Every number of it reads the same as `other`'s, so nothing that shows it need be drawn again.
    pub fn reads_as(&self, other: &Self) -> bool {
        let read = |memory: &Self| {
            (
                memory.place,
                memory.of_total(),
                memory.percent(),
                gigabytes(memory.others),
                gigabytes(memory.free()),
            )
        };
        read(self) == read(other)
    }

    /// «3,2 av 16 GB», the same in nynorsk.
    pub fn of_total(&self) -> String {
        // A card sold with 16 GB has a little less to give; a Mac has what it says.
        let total = self.total as f64 / GB;
        let total = if total >= 2.0 {
            format!("{total:.0} GB")
        } else {
            gigabytes(self.total)
        };
        format!("{} av {total}", number(self.skald))
    }
}

/// As Task Manager and Activity Monitor count: 1024³ bytes.
const GB: f64 = (1u64 << 30) as f64;

/// «3,2 GB», and «under 0,1 GB» for what would read as none.
pub fn gigabytes(bytes: u64) -> String {
    format!("{} GB", number(bytes))
}

fn number(bytes: u64) -> String {
    let gigabytes = bytes as f64 / GB;
    if bytes > 0 && gigabytes < 0.05 {
        return "under 0,1".to_owned();
    }
    format!("{gigabytes:.1}").replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1 << 20;

    fn card(total: u64, skald: u64, others: u64) -> Memory {
        Memory::new(Place::Card, total * MB, skald * MB, others * MB).unwrap()
    }

    #[test]
    fn the_parts_never_pass_the_whole() {
        let memory = card(16_303, 3_271, 1_494);
        assert_eq!(memory.free(), (16_303 - 3_271 - 1_494) * MB);
        let crowded = card(16_000, 3_000, 20_000);
        assert_eq!((crowded.others, crowded.free()), (13_000 * MB, 0));
        let beyond = card(2_000, 3_000, 1_000);
        assert_eq!(
            (beyond.skald, beyond.others, beyond.free()),
            (2_000 * MB, 0, 0)
        );
        assert_eq!(Memory::new(Place::Card, 0, 0, 0), None, "nothing is known");
    }

    #[test]
    fn a_card_is_named_by_the_size_it_is_sold_with() {
        let memory = card(16_303, 3_271, 1_494);
        assert_eq!(memory.of_total(), "3,2 av 16 GB");
        assert_eq!(memory.percent(), 20);
        assert_eq!(card(8_188, 1_345, 0).of_total(), "1,3 av 8 GB");
        assert_eq!(card(49_152, 400, 0).of_total(), "0,4 av 48 GB");
        assert_eq!(card(1_024, 20, 0).of_total(), "under 0,1 av 1,0 GB");
    }

    #[test]
    fn a_change_too_small_to_read_is_none() {
        let memory = card(16_303, 3_271, 1_494);
        assert!(memory.reads_as(&card(16_303, 3_271, 1_498)));
        assert!(!memory.reads_as(&card(16_303, 3_271, 1_700)));
        assert!(!memory.reads_as(&card(16_303, 40, 1_494)));
    }

    #[test]
    fn sizes_have_a_decimal_comma_and_a_little_is_not_none() {
        assert_eq!(gigabytes(11_500 * MB), "11,2 GB");
        assert_eq!(gigabytes(30 * MB), "under 0,1 GB");
        assert_eq!(gigabytes(0), "0,0 GB");
    }
}
