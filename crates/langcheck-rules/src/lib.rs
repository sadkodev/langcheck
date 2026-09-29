//! # langcheck-rules
//!
//! The deterministic (L2–L3) rule engine for langcheck.
//!
//! It contains **language-agnostic** building blocks ([`PhraseRule`],
//! [`PosPatternRule`]) plus the concrete rule packs registered per language.
//! Concrete rules know about a language; the engine does not.
//!
//! ```
//! use langcore::{Document, LanguageId, RuleSet};
//! use langcheck_rules::english_rules;
//!
//! let doc = Document::new("the car is blue", LanguageId::En);
//! let diags = english_rules().check(&doc);
//! assert!(diags.is_empty());
//!
//! let doc = Document::new("the car blue", LanguageId::En);
//! let diags = english_rules().check(&doc);
//! assert_eq!(diags.len(), 1);
//! ```

#![forbid(unsafe_code)]

mod phrase;
mod pos_pattern;
mod word_order;

pub use phrase::PhraseRule;
pub use pos_pattern::{PosPattern, PosPatternRule};
pub use word_order::WordOrderRule;

use langcore::RuleSet;

/// The set of built-in English rules.
pub fn english_rules() -> RuleSet {
    let mut set = RuleSet::new();

    // Word order: `DET NOUN ADJ` should be `DET ADJ NOUN`.
    set.push(WordOrderRule::adjective_before_noun());

    // Typography: double spaces.
    set.push(PhraseRule::new(
        "en/typography/double-space",
        "Remove the duplicate space.",
        langcore::LintKind::Punctuation,
        "  ",
        " ",
    ));

    set
}

/// The set of built-in French rules (initial, intentionally small).
pub fn french_rules() -> RuleSet {
    let mut set = RuleSet::new();
    set.push(PhraseRule::new(
        "fr/typography/double-space",
        "Supprimez l'espace en trop.",
        langcore::LintKind::Punctuation,
        "  ",
        " ",
    ));
    set
}

/// The set of built-in Spanish rules (initial, intentionally small).
pub fn spanish_rules() -> RuleSet {
    let mut set = RuleSet::new();
    set.push(PhraseRule::new(
        "es/typography/double-space",
        "Elimina el espacio duplicado.",
        langcore::LintKind::Punctuation,
        "  ",
        " ",
    ));
    set
}

/// Registers the built-in rules for every supported language.
pub fn all_rules() -> RuleSet {
    let mut set = RuleSet::new();

    for rule in english_rules().into_vec() {
        set.push_boxed(rule);
    }
    for rule in french_rules().into_vec() {
        set.push_boxed(rule);
    }
    for rule in spanish_rules().into_vec() {
        set.push_boxed(rule);
    }

    set
}

#[cfg(test)]
mod tests {
    use super::*;
    use langcore::{Document, LanguageId};

    fn first_suggestion(text: &str) -> Option<String> {
        let doc = Document::new(text, LanguageId::En);
        let diags = english_rules().check(&doc);
        diags
            .into_iter()
            .find(|d| !d.suggestions.is_empty())
            .map(|d| d.suggestions[0].value.clone())
    }

    #[test]
    fn flags_reversed_adjective() {
        assert_eq!(first_suggestion("the car blue"), Some("blue car".into()));
    }

    #[test]
    fn accepts_correct_order() {
        let doc = Document::new("the blue car", LanguageId::En);
        assert!(english_rules().check(&doc).is_empty());
    }

    #[test]
    fn flags_double_space() {
        let doc = Document::new("hello  world", LanguageId::En);
        let diags = english_rules().check(&doc);
        assert!(diags.iter().any(|d| d.rule == "en/typography/double-space"));
    }
}
