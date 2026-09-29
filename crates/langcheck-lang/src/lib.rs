//! # langcheck-lang
//!
//! The glue between the language-agnostic core and the per-language packs.
//!
//! It defines:
//!
//! - [`LanguagePack`] — what a language must provide (id, tagger, rules,
//!   detection profile, lexicon hints).
//! - [`PackRegistry`] — an ordered collection of packs, keyed by [`LanguageId`].
//! - [`LinguaDetector`] — a [`langcore::LanguageDetector`] backed by `lingua`.
//!
//! Rules are **data-driven**: a pack embeds its `rules.toml` with
//! `include_str!` and assembles it through [`langcheck_rules::data`], so packs
//! stay declarative and the engine stays language-agnostic.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use langcore::{Document, LanguageDetector, LanguageId, RuleSet, Tagger, Tokenizer};

mod detect;

pub use detect::LinguaDetector;

/// A language implementation: tagger, rules, detection profile and lexical hints.
///
/// Packs are registered in a [`PackRegistry`]. The core never depends on a
/// concrete pack, only on this trait.
pub trait LanguagePack: Send + Sync {
    /// The language this pack implements.
    fn id(&self) -> LanguageId;

    /// The tokenizer used to build documents for this language.
    ///
    /// Defaults to the core [`langcore::SimpleTokenizer`].
    fn tokenizer(&self) -> &dyn Tokenizer {
        &langcore::SimpleTokenizer
    }

    /// The tagger used to assign POS tags for this language.
    fn tagger(&self) -> &dyn Tagger;

    /// The deterministic rules of this pack.
    fn rules(&self) -> &RuleSet;

    /// Builds a [`Document`] using the pack's tokenizer and tagger.
    fn document(&self, source: &str) -> Document {
        Document::with_tokenizer(source, self.id(), self.tokenizer(), self.tagger())
    }

    /// Optional path (relative to `packs/`) where the Hunspell dictionary lives.
    fn lexicon_hint(&self) -> Option<String> {
        None
    }
}

/// An ordered collection of [`LanguagePack`]s, indexed by [`LanguageId`].
#[derive(Default)]
pub struct PackRegistry {
    packs: Vec<Box<dyn LanguagePack>>,
}

impl PackRegistry {
    /// An empty registry.
    pub fn new() -> Self {
        Self { packs: Vec::new() }
    }

    /// Registers a pack. Replaces any previously registered pack for the same id.
    pub fn register(&mut self, pack: impl LanguagePack + 'static) {
        let id = pack.id();
        self.packs.retain(|existing| existing.id() != id);
        self.packs.push(Box::new(pack));
    }

    /// The pack for `id`, if registered.
    pub fn get(&self, id: LanguageId) -> Option<&dyn LanguagePack> {
        self.packs
            .iter()
            .find(|pack| pack.id() == id)
            .map(|pack| pack.as_ref())
    }

    /// Whether `id` is registered.
    pub fn contains(&self, id: LanguageId) -> bool {
        self.get(id).is_some()
    }

    /// All registered packs.
    pub fn packs(&self) -> &[Box<dyn LanguagePack>] {
        &self.packs
    }

    /// The union of all packs' rules, as a single [`RuleSet`].
    ///
    /// Each rule keeps its own language, so the set only applies matching rules.
    pub fn rules(&self) -> RuleSet {
        let mut set = RuleSet::new();
        for pack in &self.packs {
            pack.rules().extend_into(&mut set);
        }
        set
    }

    /// A map from language code to its lexicon hint (for the CLI/spell layer).
    pub fn lexicon_hints(&self) -> BTreeMap<String, String> {
        let mut map = BTreeMap::new();
        for pack in &self.packs {
            if let Some(hint) = pack.lexicon_hint() {
                map.insert(pack.id().code().to_string(), hint);
            }
        }
        map
    }
}

/// Builds a [`RuleSet`] from a pack's embedded TOML rules.
///
/// Panics only on malformed pack data, which is a programming error caught by
/// the pack's own tests.
pub fn embedded_rules(language: LanguageId, toml: &str) -> RuleSet {
    langcheck_rules::data::rules_from_toml(language, toml).expect("embedded rule TOML must parse")
}

/// Returns a detector that uses the provided languages, if the `detect` feature
/// is enabled.
pub fn detector(languages: &[LanguageId]) -> Option<LinguaDetector> {
    #[cfg(feature = "detect")]
    let detector = LinguaDetector::new(languages);
    #[cfg(not(feature = "detect"))]
    let detector = {
        let _ = languages;
        None
    };
    detector
}

/// A [`LanguageDetector`] that never detects anything.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopDetector;

impl LanguageDetector for NoopDetector {
    fn detect(&self, _text: &str) -> Option<LanguageId> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use langcore::{Engine, LintKind, Rule, Span};

    struct DemoPack {
        rules: RuleSet,
    }

    impl LanguagePack for DemoPack {
        fn id(&self) -> LanguageId {
            LanguageId::FR
        }
        fn tagger(&self) -> &dyn Tagger {
            &langcore::NoopTagger
        }
        fn rules(&self) -> &RuleSet {
            &self.rules
        }
    }

    #[derive(Clone)]
    struct TestRule;

    impl Rule for TestRule {
        fn id(&self) -> &str {
            "fr/test/rule"
        }
        fn language(&self) -> LanguageId {
            LanguageId::FR
        }
        fn check(&self, _document: &Document) -> Vec<langcore::Diagnostic> {
            vec![langcore::Diagnostic::new(
                self.id(),
                Span::new(0, 1),
                "test",
                LintKind::Style,
                Engine::Rules,
            )]
        }
    }

    #[test]
    fn registry_rules_only_match_own_language() {
        let mut rules = RuleSet::new();
        rules.push(TestRule);
        let mut registry = PackRegistry::new();
        registry.register(DemoPack { rules });

        let all = registry.rules();
        assert_eq!(all.check(&Document::new("x", LanguageId::FR)).len(), 1);
        assert!(all.check(&Document::new("x", LanguageId::EN)).is_empty());
    }
}
