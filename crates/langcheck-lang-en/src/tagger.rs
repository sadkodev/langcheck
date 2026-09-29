//! English POS tagger (heuristic, dependency-free).
//!
//! Moved out of the language-agnostic core: these closed-class lists are
//! English-specific data and belong to the pack.

use langcore::{LanguageId, Pos, Tagger, Token};

const DETERMINERS: &[&str] = &[
    "the", "a", "an", "this", "that", "these", "those", "my", "your", "his", "her", "its", "our",
    "their", "some", "any", "no", "each", "every",
];
const PRONOUNS: &[&str] = &[
    "i", "you", "he", "she", "it", "we", "they", "me", "him", "us", "them",
];
const PREPOSITIONS: &[&str] = &[
    "of", "in", "on", "at", "by", "with", "from", "into", "about", "for", "to",
];
const CONJUNCTIONS: &[&str] = &["and", "or", "but", "nor", "so", "yet", "because"];
const AUXILIARIES: &[&str] = &[
    "is", "are", "was", "were", "be", "been", "being", "am", "have", "has", "had", "do", "does",
    "did",
];

fn is_upper_initial(word: &str) -> bool {
    word.chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false)
}

/// The English heuristic tagger.
#[derive(Debug, Default, Clone, Copy)]
pub struct EnglishTagger;

impl Tagger for EnglishTagger {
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
            } else if lower.ends_with("ly") && lower.len() > 4 {
                Pos::Adv
            } else if lower.ends_with("ing") || lower.ends_with("ed") {
                Pos::Verb
            } else if lower.ends_with("ous")
                || lower.ends_with("ful")
                || lower.ends_with("ive")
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
    fn car_is_a_noun() {
        let tokens = langcore::SimpleTokenizer.tokenize("the car");
        let tags = EnglishTagger.tag(&tokens, LanguageId::EN);
        assert_eq!(tags[2], Pos::Noun);
    }
}
