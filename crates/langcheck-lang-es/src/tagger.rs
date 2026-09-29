//! Spanish POS tagger (heuristic, dependency-free).

use langcore::{LanguageId, Pos, Tagger, Token};

const DETERMINERS: &[&str] = &[
    "el", "la", "los", "las", "un", "una", "unos", "unas", "este", "esta", "ese", "esa",
];
const PRONOUNS: &[&str] = &[
    "yo", "tú", "él", "ella", "nosotros", "ellos", "ellas", "usted", "ustedes",
];
const PREPOSITIONS: &[&str] = &[
    "de", "en", "a", "por", "para", "con", "sin", "sobre", "entre",
];
const CONJUNCTIONS: &[&str] = &["y", "o", "pero", "porque", "aunque", "ni"];
const AUXILIARIES: &[&str] = &[
    "es", "son", "era", "fue", "ha", "han", "he", "será", "está", "están",
];

fn is_upper_initial(word: &str) -> bool {
    word.chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false)
}

/// The Spanish heuristic tagger.
#[derive(Debug, Default, Clone, Copy)]
pub struct SpanishTagger;

impl Tagger for SpanishTagger {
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
            } else if lower.ends_with("mente") && lower.len() > 6 {
                Pos::Adv
            } else if lower.ends_with("ar") || lower.ends_with("er") || lower.ends_with("ir") {
                Pos::Verb
            } else if lower.ends_with("oso")
                || lower.ends_with("osa")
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
    fn coche_is_a_noun() {
        let tokens = langcore::SimpleTokenizer.tokenize("el coche");
        let tags = SpanishTagger.tag(&tokens, LanguageId::ES);
        assert_eq!(tags[2], Pos::Noun);
    }
}
