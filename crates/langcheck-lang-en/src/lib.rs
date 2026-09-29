//! English language pack.

#![forbid(unsafe_code)]

mod homophones;
mod tagger;

use langcheck_lang::{embedded_rules, LanguagePack};
use langcore::{LanguageId, RuleSet, Tagger};

use crate::tagger::EnglishTagger;

/// Pack rules: `en/typography/double-space` plus the English word-order rule.
const RULES_TOML: &str = include_str!("../rules/rules.toml");

/// The English adjective lexicon used by the word-order rule.
const ADJECTIVES: &[&str] = &[
    "blue",
    "red",
    "green",
    "yellow",
    "black",
    "white",
    "grey",
    "gray",
    "brown",
    "orange",
    "pink",
    "purple",
    "big",
    "small",
    "large",
    "little",
    "huge",
    "tiny",
    "tall",
    "short",
    "long",
    "old",
    "new",
    "young",
    "good",
    "bad",
    "happy",
    "sad",
    "angry",
    "bright",
    "dark",
    "light",
    "heavy",
    "fast",
    "slow",
    "hot",
    "cold",
    "warm",
    "cool",
    "easy",
    "hard",
    "rich",
    "poor",
    "clean",
    "dirty",
    "nice",
    "pretty",
    "beautiful",
    "ugly",
    "strong",
    "weak",
    "smart",
    "funny",
    "quiet",
    "loud",
    "sweet",
    "sour",
    "fresh",
];

/// The English [`LanguagePack`].
pub struct EnglishPack {
    tagger: EnglishTagger,
    rules: RuleSet,
}

impl EnglishPack {
    /// Builds the English pack.
    pub fn new() -> Self {
        let mut rules = embedded_rules(LanguageId::EN, RULES_TOML);
        rules.push(langcheck_rules::WordOrderRule::adjective_before_noun(
            LanguageId::EN,
            ADJECTIVES.iter().copied(),
        ));
        rules.push(homophones::EnglishHomophones);
        Self {
            tagger: EnglishTagger,
            rules,
        }
    }
}

impl Default for EnglishPack {
    fn default() -> Self {
        Self::new()
    }
}

impl LanguagePack for EnglishPack {
    fn id(&self) -> LanguageId {
        LanguageId::EN
    }

    fn tagger(&self) -> &dyn Tagger {
        &self.tagger
    }

    fn rules(&self) -> &RuleSet {
        &self.rules
    }

    fn lexicon_hint(&self) -> Option<String> {
        Some("lang-en/lexicon".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_reversed_adjective() {
        let pack = EnglishPack::new();
        let doc = pack.document("the car blue");
        let diags = pack.rules().check(&doc);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].suggestions[0].value, "blue car");
    }

    #[test]
    fn accepts_correct_order() {
        let pack = EnglishPack::new();
        let doc = pack.document("the blue car");
        assert!(pack.rules().check(&doc).is_empty());
    }

    #[test]
    fn flags_double_space() {
        let pack = EnglishPack::new();
        let doc = pack.document("hello  world");
        let diags = pack.rules().check(&doc);
        assert!(diags.iter().any(|d| d.rule == "en/typography/double-space"));
    }

    #[test]
    fn tagger_is_language_specific() {
        let pack = EnglishPack::new();
        let doc = pack.document("the car");
        assert_eq!(doc.tag_at(2), Some(langcore::Pos::Noun));
    }

    #[test]
    fn has_expected_rule_language() {
        let pack = EnglishPack::new();
        for rule in pack.rules().rules() {
            assert_eq!(rule.language(), LanguageId::EN);
        }
    }
}
