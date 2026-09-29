//! The [`Tagger`] trait and a dependency-free [`BasicTagger`].

use crate::{LanguageId, Pos, Token};

/// Assigns a [`Pos`] tag to each token of a sentence.
///
/// Implementations live in language packs. The core ships with [`BasicTagger`],
/// a heuristic fallback used by the CLI and tests.
pub trait Tagger {
    /// Tags a slice of tokens for `language`, returning tags aligned 1:1 by index.
    ///
    /// Non-word tokens receive [`Pos::X`].
    fn tag(&self, tokens: &[Token], language: LanguageId) -> Vec<Pos>;
}

/// A minimal, heuristic tagger based on **per-language** closed-class lists.
///
/// It recognizes determiners, pronouns, prepositions, conjunctions and
/// auxiliaries, and guesses nouns/verbs/adjectives from suffix heuristics.
/// Keeping the lists per language avoids cross-language collisions such as the
/// French conjunction *car* being read as an English noun.
#[derive(Debug, Default, Clone, Copy)]
pub struct BasicTagger;

struct WordLists {
    determiners: &'static [&'static str],
    pronouns: &'static [&'static str],
    prepositions: &'static [&'static str],
    conjunctions: &'static [&'static str],
    auxiliaries: &'static [&'static str],
}

const EN: WordLists = WordLists {
    determiners: &[
        "the", "a", "an", "this", "that", "these", "those", "my", "your", "his", "her", "its",
        "our", "their", "some", "any", "no", "each", "every",
    ],
    pronouns: &[
        "i", "you", "he", "she", "it", "we", "they", "me", "him", "us", "them",
    ],
    prepositions: &[
        "of", "in", "on", "at", "by", "with", "from", "into", "about", "for", "to",
    ],
    conjunctions: &["and", "or", "but", "nor", "so", "yet", "because"],
    auxiliaries: &[
        "is", "are", "was", "were", "be", "been", "being", "am", "have", "has", "had", "do",
        "does", "did",
    ],
};

const FR: WordLists = WordLists {
    determiners: &[
        "le", "la", "les", "un", "une", "des", "ce", "cet", "cette", "ces", "mon", "ton", "son",
        "notre", "votre", "leur", "du",
    ],
    pronouns: &[
        "je", "tu", "il", "elle", "nous", "vous", "ils", "elles", "on", "ceci", "cela",
    ],
    prepositions: &[
        "de", "du", "des", "à", "au", "aux", "en", "dans", "sur", "par", "avec", "pour",
    ],
    conjunctions: &["et", "ou", "mais", "car", "donc", "or", "ni"],
    auxiliaries: &["est", "sont", "était", "été", "avoir", "a", "ont", "sera"],
};

const ES: WordLists = WordLists {
    determiners: &[
        "el", "la", "los", "las", "un", "una", "unos", "unas", "este", "esta", "ese", "esa",
    ],
    pronouns: &[
        "yo", "tú", "él", "ella", "nosotros", "ellos", "ellas", "usted", "ustedes",
    ],
    prepositions: &[
        "de", "en", "a", "por", "para", "con", "sin", "sobre", "entre",
    ],
    conjunctions: &["y", "o", "pero", "porque", "aunque", "ni"],
    auxiliaries: &["es", "son", "era", "fue", "ha", "han", "he", "será"],
};

fn lists_for(language: LanguageId) -> &'static WordLists {
    match language {
        LanguageId::Fr => &FR,
        LanguageId::Es => &ES,
        LanguageId::En => &EN,
    }
}

fn is_upper_initial(word: &str) -> bool {
    word.chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false)
}

impl Tagger for BasicTagger {
    fn tag(&self, tokens: &[Token], language: LanguageId) -> Vec<Pos> {
        let lists = lists_for(language);
        let mut tags = Vec::with_capacity(tokens.len());

        for (index, token) in tokens.iter().enumerate() {
            if !token.is_word() {
                tags.push(Pos::X);
                continue;
            }
            let lower = token.lower();
            let pos = if lists.auxiliaries.contains(&lower.as_str()) {
                Pos::Aux
            } else if lists.determiners.contains(&lower.as_str()) {
                Pos::Det
            } else if lists.pronouns.contains(&lower.as_str()) {
                Pos::Pron
            } else if lists.conjunctions.contains(&lower.as_str()) {
                Pos::Cconj
            } else if lists.prepositions.contains(&lower.as_str()) {
                Pos::Adp
            } else if is_upper_initial(&token.text)
                && index > 0
                && !matches!(tags.last(), Some(Pos::Det))
            {
                Pos::Propn
            } else if lower.ends_with("ly") && lower.len() > 4 {
                Pos::Adv
            } else if lower.ends_with("ing") || lower.ends_with("ed") || lower.ends_with("ir") {
                Pos::Verb
            } else if lower.ends_with("ous")
                || lower.ends_with("ful")
                || lower.ends_with("ive")
                || lower.ends_with("able")
                || lower.ends_with("ible")
                || lower.ends_with("eux")
                || lower.ends_with("euse")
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
    use crate::Tokenizer;

    #[test]
    fn english_car_is_a_noun() {
        let tokens = crate::SimpleTokenizer.tokenize("the car");
        let tags = BasicTagger.tag(&tokens, LanguageId::En);
        assert_eq!(tags[2], Pos::Noun, "car should be a noun in English");
    }

    #[test]
    fn french_car_is_a_conjunction() {
        let tokens = crate::SimpleTokenizer.tokenize("car il est là");
        let tags = BasicTagger.tag(&tokens, LanguageId::Fr);
        assert_eq!(tags[0], Pos::Cconj);
    }
}
