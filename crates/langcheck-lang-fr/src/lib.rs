//! French language pack.
//!
//! Spelling/accents come from two sources:
//!
//! - a **data-driven** subset (`rules/rules.toml`) for tokens that are never
//!   valid French words (`tres`, `ete`, `voila`, `ca`);
//! - **Rust rules** for phenomena that need context: élision (`le ami` →
//!   `l'ami`) and contextual accents (`a` → `à` before a determiner/proper noun).
//!
//! Orthography for the remaining forms (and suggestions) comes from the
//! optional Hunspell GEC backend.

#![forbid(unsafe_code)]

mod elision;
mod homophones;
mod tagger;
mod typography;

use langcheck_lang::{embedded_rules, LanguagePack};
use langcore::{LanguageId, RuleSet, Tagger};

use crate::tagger::FrenchTagger;

const RULES_TOML: &str = include_str!("../rules/rules.toml");

/// The French [`LanguagePack`].
pub struct FrenchPack {
    tagger: FrenchTagger,
    rules: RuleSet,
}

impl FrenchPack {
    /// Builds the French pack.
    pub fn new() -> Self {
        let mut rules = embedded_rules(LanguageId::FR, RULES_TOML);
        rules.push(elision::ElisionRule::new());
        rules.push(elision::ContextualAccentRule::a_to_a_grave());
        rules.push(homophones::EtToEst);
        rules.push(homophones::SesToCest);
        rules.push(homophones::SonToSont);
        rules.push(homophones::OuToOu);
        rules.push(typography::FrenchTypographyRule);
        Self {
            tagger: FrenchTagger,
            rules,
        }
    }
}

impl Default for FrenchPack {
    fn default() -> Self {
        Self::new()
    }
}

impl LanguagePack for FrenchPack {
    fn id(&self) -> LanguageId {
        LanguageId::FR
    }

    fn tagger(&self) -> &dyn Tagger {
        &self.tagger
    }

    fn rules(&self) -> &RuleSet {
        &self.rules
    }

    fn lexicon_hint(&self) -> Option<String> {
        Some("lang-fr/lexicon".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn suggestions(pack: &FrenchPack, text: &str) -> Vec<String> {
        pack.rules()
            .check(&pack.document(text))
            .into_iter()
            .filter_map(|d| d.suggestions.into_iter().next().map(|s| s.value))
            .collect()
    }

    #[test]
    fn flags_accent_tokens() {
        let pack = FrenchPack::new();
        assert!(suggestions(&pack, "c'est tres bien").contains(&"très".to_string()));
        assert!(suggestions(&pack, "il est ete la").contains(&"été".to_string()));
        assert!(suggestions(&pack, "voila la maison").contains(&"voilà".to_string()));
    }

    #[test]
    fn flags_elision() {
        let pack = FrenchPack::new();
        assert!(suggestions(&pack, "le ami est la").contains(&"l'ami".to_string()));
        assert!(suggestions(&pack, "je vois le homme").contains(&"l'homme".to_string()));
    }

    #[test]
    fn accepts_correct_elision() {
        let pack = FrenchPack::new();
        let diags = pack.rules().check(&pack.document("l'ami est là"));
        assert!(diags.is_empty(), "unexpected: {diags:?}");
    }

    #[test]
    fn does_not_elide_before_aspirated_h() {
        let pack = FrenchPack::new();
        for text in ["le handicap est dur", "le héros est là", "la hache coupe"] {
            let diags = pack.rules().check(&pack.document(text));
            assert!(
                diags.iter().all(|d| d.rule != "fr/grammar/elision"),
                "élision should not fire for {text:?}: {diags:?}"
            );
        }
    }

    #[test]
    fn elides_before_mute_h() {
        let pack = FrenchPack::new();
        assert!(suggestions(&pack, "le hôtel est grand").contains(&"l'hôtel".to_string()));
    }

    #[test]
    fn flags_contextual_a_grave() {
        let pack = FrenchPack::new();
        assert!(suggestions(&pack, "je vais a Paris").contains(&"à".to_string()));
    }

    #[test]
    fn accepts_verb_a() {
        let pack = FrenchPack::new();
        // `a` as the verb "avoir" followed by a past participle: no accent.
        let diags = pack.rules().check(&pack.document("il a mange"));
        assert!(
            diags.iter().all(|d| d.rule != "fr/spelling/a-à"),
            "unexpected: {diags:?}"
        );
    }

    #[test]
    fn has_expected_rule_language() {
        let pack = FrenchPack::new();
        for rule in pack.rules().rules() {
            assert_eq!(rule.language(), LanguageId::FR);
        }
    }
}
