//! Spanish language pack.
//!
//! Orthography (including most accents) comes from the optional Hunspell
//! backend. The data-driven subset here covers high-frequency missing accents
//! for tokens that are never valid Spanish words (`dia`, `aqui`, `asi`).
//!
//! Contextual accents (`el/él`, `mas/más`, `tu/tú`) are intentionally deferred:
//! they need POS context and are tracked in `docs/ROADMAP.md`.

#![forbid(unsafe_code)]

mod tagger;

use langcheck_lang::{embedded_rules, LanguagePack};
use langcore::{LanguageId, RuleSet, Tagger};

use crate::tagger::SpanishTagger;

const RULES_TOML: &str = include_str!("../rules/rules.toml");

/// The Spanish [`LanguagePack`].
pub struct SpanishPack {
    tagger: SpanishTagger,
    rules: RuleSet,
}

impl SpanishPack {
    /// Builds the Spanish pack.
    pub fn new() -> Self {
        Self {
            tagger: SpanishTagger,
            rules: embedded_rules(LanguageId::ES, RULES_TOML),
        }
    }
}

impl Default for SpanishPack {
    fn default() -> Self {
        Self::new()
    }
}

impl LanguagePack for SpanishPack {
    fn id(&self) -> LanguageId {
        LanguageId::ES
    }

    fn tagger(&self) -> &dyn Tagger {
        &self.tagger
    }

    fn rules(&self) -> &RuleSet {
        &self.rules
    }

    fn lexicon_hint(&self) -> Option<String> {
        Some("lang-es/lexicon".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_missing_accents() {
        let pack = SpanishPack::new();
        let doc = pack.document("el dia esta aqui");
        let values: Vec<String> = pack
            .rules()
            .check(&doc)
            .into_iter()
            .filter_map(|d| d.suggestions.into_iter().next().map(|s| s.value))
            .collect();
        assert!(values.contains(&"día".to_string()));
        assert!(values.contains(&"aquí".to_string()));
    }

    #[test]
    fn flags_double_space() {
        let pack = SpanishPack::new();
        let doc = pack.document("hola  mundo");
        assert!(pack
            .rules()
            .check(&doc)
            .iter()
            .any(|d| d.rule == "es/typography/double-space"));
    }

    #[test]
    fn accepts_correct_accents() {
        let pack = SpanishPack::new();
        let doc = pack.document("el día está aquí");
        assert!(pack.rules().check(&doc).is_empty());
    }

    #[test]
    fn has_expected_rule_language() {
        let pack = SpanishPack::new();
        for rule in pack.rules().rules() {
            assert_eq!(rule.language(), LanguageId::ES);
        }
    }
}
