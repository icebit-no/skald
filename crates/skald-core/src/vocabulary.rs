//! Kenningar: the sentence and words sent to the model before each take, and the prompt built from
//! them, in the form the model takes it.
//!
//! The words are kept with the most important last. In the sentence form the prompt opens with the
//! sentence, which shows the inflected forms the words take («merget», «pull-requesten»); a list of bare
//! words does not teach them. The words follow in the order they are kept, joined by commas and closed by
//! a full stop. In the terms form the words and names alone are sent, the most important first, separated
//! by spaces, and the sentence is not. Either way a prompt too long for its limit is shortened by dropping
//! the least important parts: the sentence first, then the words from the front of the list.
//!
//! Counting tokens needs the model's tokenizer, which this crate does not have; the caller passes a
//! [`CountTokens`], and the limit to fit within.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Vocabulary {
    pub sentence: String,
    /// In prompt order: the most important word is last.
    pub words: Vec<String>,
    /// Keys a newer Skald wrote, written back unchanged (see the `config` module).
    #[serde(flatten)]
    unknown: toml::Table,
}

impl Vocabulary {
    /// Adds a word last, where the model weighs it most: words are added when they break in a real
    /// dictation. Returns false for a blank word or one already in the list.
    pub fn add_word(&mut self, word: &str) -> bool {
        let word = word.trim();
        if word.is_empty() || self.words.iter().any(|known| known == word) {
            return false;
        }
        self.words.push(word.to_owned());
        true
    }

    /// Returns whether the word was in the list.
    pub fn remove_word(&mut self, word: &str) -> bool {
        let word = word.trim();
        let before = self.words.len();
        self.words.retain(|known| known != word);
        self.words.len() != before
    }

    /// The whole of Kenningar in the sentence form; [`Prompt::in_form`] turns it into another.
    pub fn prompt(&self) -> Prompt {
        let sentence = Some(self.sentence.trim())
            .filter(|sentence| !sentence.is_empty())
            .map(str::to_owned);
        let words = self
            .words
            .iter()
            .map(|word| word.trim())
            .filter(|word| !word.is_empty())
            .map(str::to_owned);
        Prompt {
            has_sentence: sentence.is_some(),
            parts: sentence.into_iter().chain(words).collect(),
            form: Form::Sentence,
        }
    }
}

/// How a model is given Kenningar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Form {
    /// One text the model reads before its own: the sentence, then the words joined by commas and closed by
    /// a full stop.
    #[default]
    Sentence,
    /// Keyword context: the words and names alone, the most important first, separated by spaces, each word
    /// or name a term of its own, so a name of several words stays whole. The sentence is not sent.
    Terms,
}

/// Counts the tokens a text takes for the model the prompt is meant for.
pub trait CountTokens {
    fn count_tokens(&self, text: &str) -> usize;
}

impl<F: Fn(&str) -> usize> CountTokens for F {
    fn count_tokens(&self, text: &str) -> usize {
        self(text)
    }
}

/// The prompt in the parts it is shortened by: the sentence, when its form sends one, then the words, the
/// most important last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// The sentence first, when there is one, whatever the form.
    parts: Vec<String>,
    has_sentence: bool,
    form: Form,
}

/// A prompt shortened to fit within a number of tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fitted {
    pub text: String,
    pub tokens: usize,
    /// How many of the form's parts were dropped from the front, the sentence counting as one.
    pub dropped: usize,
}

impl Prompt {
    pub fn form(&self) -> Form {
        self.form
    }

    /// The same Kenningar in another form.
    pub fn in_form(&self, form: Form) -> Self {
        Self {
            form,
            ..self.clone()
        }
    }

    /// What the form sends, in the parts it is shortened by, in the order they are kept: the sentence,
    /// when the form sends it, then the words, the most important last.
    pub fn parts(&self) -> &[String] {
        let unsent = usize::from(self.has_sentence && self.form == Form::Terms);
        &self.parts[unsent..]
    }

    /// Whether the parts open with the sentence: there is one, and the form sends it.
    pub fn sends_sentence(&self) -> bool {
        self.has_sentence && self.form == Form::Sentence
    }

    /// Whether the form sends nothing.
    pub fn is_empty(&self) -> bool {
        self.parts().is_empty()
    }

    /// The words and names, without the sentence, whatever the form.
    pub fn words(&self) -> &[String] {
        &self.parts[usize::from(self.has_sentence)..]
    }

    /// The parts left once `dropped` are dropped from the front, in the order the form sends them: as
    /// they are kept for the sentence form, the most important first for the terms form.
    pub fn kept(&self, dropped: usize) -> Vec<&str> {
        let kept = self.parts().get(dropped..).unwrap_or_default().iter();
        match self.form {
            Form::Sentence => kept.map(String::as_str).collect(),
            Form::Terms => kept.rev().map(String::as_str).collect(),
        }
    }

    pub fn text(&self) -> String {
        self.text_from(0)
    }

    /// The tokens the whole prompt takes, for the meter.
    pub fn tokens(&self, counter: &impl CountTokens) -> usize {
        counter.count_tokens(&self.text())
    }

    /// Drops whole parts from the front until the rest fits within `max_tokens`, which keeps every word
    /// whole where the model would cut through the first one it keeps.
    pub fn fit(&self, max_tokens: usize, counter: &impl CountTokens) -> Fitted {
        for dropped in 0..self.parts().len() {
            let text = self.text_from(dropped);
            let tokens = counter.count_tokens(&text);
            if tokens <= max_tokens {
                return Fitted {
                    text,
                    tokens,
                    dropped,
                };
            }
        }
        Fitted {
            text: String::new(),
            tokens: 0,
            dropped: self.parts().len(),
        }
    }

    fn text_from(&self, first: usize) -> String {
        if self.form == Form::Terms {
            return self.kept(first).join(" ");
        }
        let parts = self.parts().get(first..).unwrap_or_default();
        let mut text = String::new();
        let mut last_is_word = false;
        for (index, part) in parts.iter().enumerate() {
            let is_word = !(self.sends_sentence() && first + index == 0);
            if !text.is_empty() {
                text.push_str(if last_is_word { ", " } else { " " });
            }
            text.push_str(part);
            last_is_word = is_word;
        }
        if last_is_word && !text.ends_with(['.', '!', '?']) {
            text.push('.');
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vocabulary(sentence: &str, words: &[&str]) -> Vocabulary {
        Vocabulary {
            sentence: sentence.to_owned(),
            words: words.iter().map(|word| word.to_string()).collect(),
            ..Vocabulary::default()
        }
    }

    /// One token per word or punctuation mark, close enough to a real tokenizer to test the trimming.
    fn count(text: &str) -> usize {
        text.split_whitespace()
            .map(|word| 1 + word.chars().filter(|c| c.is_ascii_punctuation()).count())
            .sum()
    }

    #[test]
    fn opens_with_the_sentence_and_ends_with_the_most_important_word() {
        let prompt =
            vocabulary("Vi merget pull-requesten i går.", &["Skald", "PostgreSQL"]).prompt();
        assert_eq!(
            prompt.text(),
            "Vi merget pull-requesten i går. Skald, PostgreSQL."
        );
        assert_eq!(
            prompt.parts(),
            ["Vi merget pull-requesten i går.", "Skald", "PostgreSQL"]
        );
    }

    #[test]
    fn words_alone_and_a_sentence_alone() {
        assert_eq!(
            vocabulary("", &["Skald", "PostgreSQL"]).prompt().text(),
            "Skald, PostgreSQL."
        );
        assert_eq!(
            vocabulary("Vi merget pull-requesten", &[]).prompt().text(),
            "Vi merget pull-requesten"
        );
        assert!(vocabulary("  ", &[" ", ""]).prompt().is_empty());
        assert_eq!(vocabulary("", &[]).prompt().text(), "");
    }

    #[test]
    fn a_word_ending_a_sentence_gets_no_second_full_stop() {
        assert_eq!(
            vocabulary("", &["Skald", "osv."]).prompt().text(),
            "Skald, osv."
        );
    }

    #[test]
    fn blank_words_and_spaces_around_them_are_left_out() {
        let prompt = vocabulary("  Vi merget den.  ", &[" Skald ", "", "  "]).prompt();
        assert_eq!(prompt.text(), "Vi merget den. Skald.");
        assert_eq!(prompt.parts().len(), 2);
    }

    #[test]
    fn fit_keeps_the_whole_prompt_when_it_fits() {
        let prompt = vocabulary("Vi merget pull-requesten.", &["Skald", "PostgreSQL"]).prompt();
        let fitted = prompt.fit(223, &count);
        assert_eq!(fitted.text, prompt.text());
        assert_eq!(fitted.tokens, count(&prompt.text()));
        assert_eq!(fitted.dropped, 0);
    }

    #[test]
    fn fit_drops_the_sentence_first_then_the_first_words() {
        let prompt = vocabulary(
            "Vi merget pull-requesten i går.",
            &["Skald", "Ærfugl", "PostgreSQL"],
        )
        .prompt();
        // "Skald, Ærfugl, PostgreSQL." counts six: three words and three marks.
        let fitted = prompt.fit(6, &count);
        assert_eq!(fitted.text, "Skald, Ærfugl, PostgreSQL.");
        assert_eq!(fitted.dropped, 1);

        let fitted = prompt.fit(3, &count);
        assert_eq!(fitted.text, "PostgreSQL.");
        assert_eq!(fitted.tokens, 2);
        assert_eq!(fitted.dropped, 3);
    }

    #[test]
    fn fit_gives_nothing_when_not_even_the_last_word_fits() {
        let prompt = vocabulary("", &["PostgreSQL"]).prompt();
        let fitted = prompt.fit(1, &count);
        assert_eq!(fitted.text, "");
        assert_eq!(fitted.tokens, 0);
        assert_eq!(fitted.dropped, 1);
    }

    #[test]
    fn counts_with_the_callers_tokenizer() {
        struct Chars;
        impl CountTokens for Chars {
            fn count_tokens(&self, text: &str) -> usize {
                text.chars().count()
            }
        }
        let prompt = vocabulary("", &["blåbær", "ø"]).prompt();
        assert_eq!(prompt.tokens(&Chars), "blåbær, ø.".chars().count());
    }

    #[test]
    fn the_terms_form_sends_the_words_alone_separated_by_spaces() {
        let prompt = vocabulary(
            "Vi merget pull-requesten i går.",
            &["Skald", "Nord-Østersjøen", "Ola Nordmann", "osv."],
        )
        .prompt()
        .in_form(Form::Terms);
        assert_eq!(prompt.form(), Form::Terms);
        assert_eq!(prompt.text(), "osv. Ola Nordmann Nord-Østersjøen Skald");
        assert_eq!(
            prompt.kept(0),
            ["osv.", "Ola Nordmann", "Nord-Østersjøen", "Skald"],
            "the most important first, and a name of several words is one term"
        );
        assert_eq!(
            prompt.parts(),
            ["Skald", "Nord-Østersjøen", "Ola Nordmann", "osv."]
        );
        assert_eq!(prompt.words(), prompt.parts());
        assert!(!prompt.sends_sentence());
    }

    #[test]
    fn the_sentence_form_keeps_its_parts_in_order() {
        let prompt = vocabulary("Vi merget den.", &["Skald", "PostgreSQL"]).prompt();
        assert_eq!(prompt.kept(0), ["Vi merget den.", "Skald", "PostgreSQL"]);
        assert_eq!(prompt.kept(1), ["Skald", "PostgreSQL"]);
        assert_eq!(prompt.words(), ["Skald", "PostgreSQL"]);
    }

    #[test]
    fn a_sentence_alone_sends_nothing_as_terms() {
        let prompt = vocabulary("Vi merget pull-requesten.", &[]).prompt();
        assert!(prompt.sends_sentence());
        let terms = prompt.in_form(Form::Terms);
        assert!(terms.is_empty());
        assert_eq!(terms.text(), "");
        assert_eq!(terms.fit(223, &count).dropped, 0);
        assert_eq!(terms.in_form(Form::Sentence), prompt, "nothing is lost");
    }

    #[test]
    fn terms_are_fitted_from_the_front_like_the_sentence_form() {
        let prompt = vocabulary("Vi merget den.", &["Skald", "Ærfugl", "PostgreSQL"])
            .prompt()
            .in_form(Form::Terms);
        assert_eq!(prompt.fit(3, &count).text, "PostgreSQL Ærfugl Skald");
        let fitted = prompt.fit(2, &count);
        assert_eq!(fitted.text, "PostgreSQL Ærfugl");
        assert_eq!((fitted.tokens, fitted.dropped), (2, 1));
        assert_eq!(prompt.kept(fitted.dropped), ["PostgreSQL", "Ærfugl"]);
        assert_eq!(prompt.fit(0, &count).dropped, 3);
        assert!(prompt.kept(3).is_empty());
    }

    #[test]
    fn adds_new_words_last_and_never_twice() {
        let mut vocabulary = vocabulary("", &["Skald"]);
        assert!(vocabulary.add_word(" merget "));
        assert!(!vocabulary.add_word("merget"));
        assert!(!vocabulary.add_word("  "));
        assert_eq!(vocabulary.words, ["Skald", "merget"]);

        assert!(vocabulary.remove_word("Skald"));
        assert!(!vocabulary.remove_word("Skald"));
        assert_eq!(vocabulary.words, ["merget"]);
    }
}
