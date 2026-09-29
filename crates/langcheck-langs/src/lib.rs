//! # langcheck-langs
//!
//! Aggregates all built-in language packs into a single [`PackRegistry`], and
//! exposes the default [`langcore::LanguageDetector`] built from them.
//!
//! This is the crate the CLI and library consumers should depend on: adding a
//! language means registering its pack here, with no core change.

#![forbid(unsafe_code)]

use langcheck_lang::PackRegistry;
use langcheck_lang_en::EnglishPack;
use langcheck_lang_es::SpanishPack;
use langcheck_lang_fr::FrenchPack;
use langcore::{LanguageDetector, LanguageId, RuleSet};

/// Builds a registry with every built-in pack.
pub fn registry() -> PackRegistry {
    let mut registry = PackRegistry::new();
    registry.register(EnglishPack::new());
    registry.register(FrenchPack::new());
    registry.register(SpanishPack::new());
    registry
}

/// The languages of every built-in pack, in registry order.
pub fn languages() -> Vec<LanguageId> {
    registry().packs().iter().map(|pack| pack.id()).collect()
}

/// The union of all built-in packs' rules.
pub fn all_rules() -> RuleSet {
    registry().rules()
}

/// The default language detector over the built-in languages (when the `detect`
/// feature is enabled).
pub fn detector() -> Option<Box<dyn LanguageDetector>> {
    langcheck_lang::detector(&languages())
        .map(|detector| Box::new(detector) as Box<dyn LanguageDetector>)
}

/// The English pack.
pub fn english() -> EnglishPack {
    EnglishPack::new()
}

/// The French pack.
pub fn french() -> FrenchPack {
    FrenchPack::new()
}

/// The Spanish pack.
pub fn spanish() -> SpanishPack {
    SpanishPack::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_all_languages() {
        let registry = registry();
        for id in [LanguageId::EN, LanguageId::FR, LanguageId::ES] {
            assert!(registry.contains(id), "missing pack for {id}");
        }
    }

    #[test]
    fn all_rules_span_every_language() {
        let rules = all_rules();
        let mut seen = std::collections::BTreeSet::new();
        for rule in rules.rules() {
            seen.insert(rule.language().code().to_string());
        }
        assert!(seen.contains("en") && seen.contains("fr") && seen.contains("es"));
    }
}
