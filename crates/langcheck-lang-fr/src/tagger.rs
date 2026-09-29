//! French POS tagger (heuristic, dependency-free).

use langcore::{LanguageId, Pos, Tagger, Token};

const DETERMINERS: &[&str] = &[
    "le", "la", "les", "un", "une", "des", "ce", "cet", "cette", "ces", "mon", "ton", "son",
    "notre", "votre", "leur", "du",
];
const PRONOUNS: &[&str] = &[
    "je", "tu", "il", "elle", "nous", "vous", "ils", "elles", "on", "ceci", "cela",
];
const PREPOSITIONS: &[&str] = &[
    "de", "du", "des", "à", "au", "aux", "en", "dans", "sur", "par", "avec", "pour",
];
const CONJUNCTIONS: &[&str] = &["et", "ou", "mais", "car", "donc", "or", "ni"];
const AUXILIARIES: &[&str] = &[
    "est", "sont", "était", "été", "avoir", "a", "ont", "sera", "suis", "es", "sommes", "êtes",
];

fn is_upper_initial(word: &str) -> bool {
    word.chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false)
}

/// The French heuristic tagger.
#[derive(Debug, Default, Clone, Copy)]
pub struct FrenchTagger;

impl Tagger for FrenchTagger {
    fn tag(&self, tokens: &[Token], _language: LanguageId) -> Vec<Pos> {
        let mut tags = Vec::with_capacity(tokens.len());
        for (index, token) in tokens.iter().enumerate() {
            if !token.is_word() {
                tags.push(Pos::X);
                continue;
            }
            let lower = token.lower();
            let pos = if AUXILIARIES.contains(&lower.as_str()) {
                Pos::Aux
            } else if DETERMINERS.contains(&lower.as_str()) {
                Pos::Det
            } else if PRONOUNS.contains(&lower.as_str()) {
                Pos::Pron
            } else if CONJUNCTIONS.contains(&lower.as_str()) {
                Pos::Cconj
            } else if PREPOSITIONS.contains(&lower.as_str()) {
                Pos::Adp
            } else if is_upper_initial(&token.text)
                && index > 0
                && !matches!(tags.last(), Some(Pos::Det))
            {
                Pos::Propn
            } else if lower.ends_with("ment") && lower.len() > 5 {
                Pos::Adv
            } else if lower.ends_with("er")
                || lower.ends_with("ir")
                || lower.ends_with("é")
                || lower.ends_with("ée")
            {
                Pos::Verb
            } else if lower.ends_with("eux")
                || lower.ends_with("euse")
                || lower.ends_with("able")
                || lower.ends_with("ible")
            {
                Pos::Adj
            } else {
                Pos::Noun
            };
            tags.push(pos);
        }
        tags
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use langcore::Tokenizer;

    #[test]
    fn car_is_a_conjunction() {
        let tokens = langcore::SimpleTokenizer.tokenize("car il est là");
        let tags = FrenchTagger.tag(&tokens, LanguageId::FR);
        assert_eq!(tags[0], Pos::Cconj);
    }

    #[test]
    fn paris_is_proper_noun() {
        let tokens = langcore::SimpleTokenizer.tokenize("je vais Paris");
        let tags = FrenchTagger.tag(&tokens, LanguageId::FR);
        assert_eq!(tags[4], Pos::Propn);
    }
}
