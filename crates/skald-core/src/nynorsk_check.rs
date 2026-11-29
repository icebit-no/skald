//! A check for the tests of the crates that draw the app's words: a text shown in nynorsk holds none of
//! the bokmål words it is most likely to slip into it with (D-66). It is no spell checker; it catches a
//! bokmål string left where its nynorsk pair should be. Words in «» are names, as macOS's own settings
//! («Gjør ingenting») or a word the user wrote, and are left out. Built for tests only, with the feature
//! `test-support`.

/// Words that are bokmål and not nynorsk, each with the nynorsk form beside it.
const BOKMAL_ONLY: &[(&str, &str)] = &[
    ("ikke", "ikkje"),
    ("en", "ein"),
    ("et", "eit"),
    ("én", "éin"),
    ("ett", "eitt"),
    ("fra", "frå"),
    ("hører", "høyrer"),
    ("hørte", "høyrde"),
    ("høre", "høyre"),
    ("sier", "seier"),
    ("lastet", "lasta"),
    ("lastes", "blir lasta"),
    ("laster", "lastar"),
    ("tilganger", "tilgangar"),
    ("tilgangene", "tilgangane"),
    ("innstillinger", "innstillingar"),
    ("innstillingene", "innstillingane"),
    ("tekster", "tekstar"),
    ("filen", "fila"),
    ("modellfilen", "modellfila"),
    ("nedlastingen", "nedlastinga"),
    ("adressen", "adressa"),
    ("størrelsen", "storleiken"),
    ("vindu", "vindauge"),
    ("vinduet", "vindauget"),
    ("noe", "noko"),
    ("hva", "kva"),
    ("bare", "berre"),
    ("ennå", "enno"),
    ("senere", "seinare"),
    ("allerede", "allereie"),
    ("nå", "no"),
    ("selv", "sjølv"),
    ("hele", "heile"),
    ("veien", "vegen"),
    ("nedenfor", "nedanfor"),
    ("hvis", "om"),
    ("koblet", "kopla"),
    ("kobler", "koplar"),
    ("satt", "sett"),
    ("stoppet", "stoppa"),
    ("feilet", "feila"),
    ("slettet", "sletta"),
    ("lyttet", "lytta"),
    ("startet", "starta"),
    ("sperret", "sperra"),
    ("fortsett", "hald fram"),
    ("fortsetter", "held fram"),
    ("gjenkjenner", "kjenner att"),
    ("trenger", "treng"),
    ("bruker", "brukar"),
    ("regner", "reknar"),
    ("stopper", "stoppar"),
    ("kommer", "kjem"),
    ("ligger", "ligg"),
    ("leser", "les"),
    ("svarer", "svarar"),
    ("spørre", "spørje"),
    ("snarveier", "snarvegar"),
    ("tar", "tek"),
    ("fant", "fann"),
    ("fikk", "fekk"),
    ("annet", "anna"),
    ("sendes", "blir sendt"),
    ("brukes", "blir brukt"),
    ("settes", "blir sett"),
    ("tas", "blir teken"),
    ("kontrolleres", "blir kontrollert"),
    ("åpne", "opne"),
    ("åpnes", "opnast"),
    ("hold", "hald"),
    ("slipp", "slepp"),
    ("gjør", "gjer"),
    ("liggende", "liggande"),
    ("utklippstavlen", "utklippstavla"),
    ("tatt", "teke"),
];

/// Panics, naming the word and its nynorsk form, if `text` holds a word that is bokmål only.
#[track_caller]
pub fn assert_nynorsk(text: &str) {
    let mut unquoted = String::new();
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '«' => depth += 1,
            '»' => depth = depth.saturating_sub(1),
            _ if depth == 0 => unquoted.push(c),
            _ => {}
        }
    }
    for word in unquoted.split(|c: char| !c.is_alphanumeric()) {
        let word = word.to_lowercase();
        if let Some((_, nynorsk)) = BOKMAL_ONLY.iter().find(|(bokmal, _)| *bokmal == word) {
            panic!("«{word}» is bokmål, nynorsk is «{nynorsk}», in: {text}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_check_finds_a_bokmal_word_and_passes_nynorsk() {
        assert_nynorsk("Prøva kan starte når modellen er lasta ned og tilgangane er gitt.");
        assert_nynorsk("Slå på Herdr Core under Personvern og sikkerhet › Mikrofon.");
        assert_nynorsk("Vel «Gjør ingenting» der om du brukar 🌐 til Skald.");
        let caught = std::panic::catch_unwind(|| assert_nynorsk("Modellen er ikke lastet ned."));
        assert!(caught.is_err());
    }
}
