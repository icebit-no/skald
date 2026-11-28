//! The words the pill shows, shortened to fit.

use std::time::Duration;

/// The elapsed time of a take as minutes and seconds, «0:07».
pub fn elapsed(time: Duration) -> String {
    let seconds = time.as_secs();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

const ELLIPSIS: &str = "…";

/// A name cut to fit in `room`, ending in «…» when it is cut.
pub fn cut(name: &str, room: f32, mut width: impl FnMut(&str) -> f32) -> String {
    if width(name) <= room {
        return name.to_owned();
    }
    let mut ends: Vec<usize> = name.char_indices().map(|(i, _)| i).skip(1).collect();
    while let Some(end) = ends.pop() {
        let shortened = format!("{}{ELLIPSIS}", name[..end].trim_end());
        if width(&shortened) <= room {
            return shortened;
        }
    }
    ELLIPSIS.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every character is one unit wide.
    fn chars(text: &str) -> f32 {
        text.chars().count() as f32
    }

    #[test]
    fn the_time_is_minutes_and_seconds() {
        assert_eq!(elapsed(Duration::ZERO), "0:00");
        assert_eq!(elapsed(Duration::from_millis(7_900)), "0:07");
        assert_eq!(elapsed(Duration::from_secs(65)), "1:05");
        assert_eq!(elapsed(Duration::from_secs(120)), "2:00");
    }

    #[test]
    fn a_name_is_cut_where_it_runs_out_of_room() {
        assert_eq!(cut("Shure MV7", 20.0, chars), "Shure MV7");
        assert_eq!(cut("Jabra Evolve2 65 Flex", 8.0, chars), "Jabra E…");
        assert_eq!(cut("Jabra Evolve2 65 Flex", 7.0, chars), "Jabra…");
        assert_eq!(cut("Å", 0.0, chars), "…");
    }
}
