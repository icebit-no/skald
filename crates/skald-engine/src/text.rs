//! A model's text made fit to insert.

/// The text without the control tags a Qwen3-ASR model may write, which transcribe.cpp leaves in its text
/// for this family. Bokfink's vocabulary names its controls `<inaudible>`, `<laughter>`, `<applause>`,
/// `<cough>` and the like, Nordlyd's adds `<notranslate>`, `<nopunct>` and markers such as `<lang_no>`, and
/// Qwen's are `<non_speech>`, `<asr_text>` and `<|im_end|>`; NbAiLab's own script drops all but the
/// markers as it decodes. Every tag of those two shapes goes: `<` and `>` around lower-case letters,
/// digits and underscores, after an optional `/`, or `<|` and `|>` around anything but brackets and bars.
/// The spaces around a tag become one space between two words and none before punctuation, so
/// «Han sa <laughter> nei <inaudible>.» reads «Han sa nei.». Nothing else in the text changes.
pub(crate) fn without_control_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        let (before, from) = rest.split_at(start);
        out.push_str(before);
        let Some(length) = tag_length(from) else {
            out.push('<');
            rest = &from[1..];
            continue;
        };
        let after = &from[length..];
        let trimmed = after.trim_start();
        let spaced = out.ends_with(char::is_whitespace) || trimmed.len() < after.len();
        out.truncate(out.trim_end().len());
        rest = trimmed;
        if spaced && !out.is_empty() && !rest.is_empty() && !starts_with_tag(rest) {
            let closes = rest.starts_with(['.', ',', '!', '?', ';', ':', ')', '»', '…']);
            if !closes {
                out.push(' ');
            }
        }
    }
    out.push_str(rest);
    out.trim().to_owned()
}

/// The length in bytes of the control tag `text` opens with, if it opens with one.
fn tag_length(text: &str) -> Option<usize> {
    if let Some(inner) = text.strip_prefix("<|") {
        let end = inner.find(['<', '>', '|'])?;
        return inner[end..]
            .starts_with("|>")
            .then_some(2 + end + 2)
            .filter(|_| end > 0);
    }
    let inner = text.strip_prefix('<')?;
    let name = inner.strip_prefix('/').unwrap_or(inner);
    let slash = inner.len() - name.len();
    let end = name.find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))?;
    (end > 0 && name[end..].starts_with('>')).then_some(1 + slash + end + 1)
}

fn starts_with_tag(text: &str) -> bool {
    text.starts_with('<') && tag_length(text).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bokfinks_control_tags_never_reach_the_text() {
        for tag in [
            "<inaudible>",
            "<laughter>",
            "<applause>",
            "<cough>",
            "<verbatim>",
            "<reading_optimised>",
            "<summary>",
            "<non_speech>",
            "<asr_text>",
            "<blank8>",
            "<|im_end|>",
            "<|endoftext|>",
            "<|audio_pad|>",
            "<think>",
            "</think>",
        ] {
            assert_eq!(
                without_control_tags(&format!("Det var {tag} fint.")),
                "Det var fint.",
                "{tag}"
            );
        }
    }

    /// Nordlyd's tokenizer adds `<notranslate>`, `<nopunct>` and language markers to Bokfink's tags; the
    /// markers are not special tokens, so NbAiLab's own decoding keeps them in the text
    /// (docs/research/nordlyd.md).
    #[test]
    fn nordlyds_language_markers_and_modes_never_reach_the_text() {
        for tag in [
            "<lang_no>",
            "<lang_nn>",
            "<lang_en>",
            "<notranslate>",
            "<nopunct>",
        ] {
            assert_eq!(
                without_control_tags(&format!("Det var {tag} fint.")),
                "Det var fint.",
                "{tag}"
            );
        }
        assert_eq!(
            without_control_tags("<lang_no> Eg har merga pull-requesten. <lang_en> Thanks."),
            "Eg har merga pull-requesten. Thanks."
        );
    }

    #[test]
    fn a_text_of_tags_alone_is_empty() {
        assert_eq!(without_control_tags("<inaudible>"), "");
        assert_eq!(without_control_tags(" <laughter> <cough> "), "");
        assert_eq!(without_control_tags("<|im_end|>"), "");
    }

    #[test]
    fn no_space_is_left_before_punctuation_or_at_either_end() {
        assert_eq!(
            without_control_tags("Han sa <laughter> nei <inaudible>."),
            "Han sa nei."
        );
        assert_eq!(
            without_control_tags("<laughter> Ja, det <cough> stemmer <applause>!"),
            "Ja, det stemmer!"
        );
        assert_eq!(without_control_tags("Ja <applause>"), "Ja");
        assert_eq!(without_control_tags("Hei<laughter><cough> der"), "Hei der");
        assert_eq!(without_control_tags("Hei<laughter>der"), "Heider");
    }

    #[test]
    fn angle_brackets_that_are_no_control_tag_stay() {
        for text in [
            "3 < 5 og 7 > 2",
            "Vec<String> holder tekst.",
            "<Skald>",
            "a <b c> d",
            "<>",
            "<|>",
            "<||>",
            "<| a < b |>",
            "Bare <",
            "x <y",
        ] {
            assert_eq!(without_control_tags(text), text.trim(), "{text}");
        }
    }

    #[test]
    fn a_text_without_tags_is_left_as_it_is() {
        let text = "Vi merget pull-requesten i går, og alt  gikk fint.";
        assert_eq!(without_control_tags(text), text);
        assert_eq!(without_control_tags("Blåbær og æøå."), "Blåbær og æøå.");
    }
}
