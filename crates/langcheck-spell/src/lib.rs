//! # langcheck-spell
//!
//! Spell checking for langcheck.
//!
//! The public surface is driven by the [`langcore::SpellChecker`] trait. The
//! current implementation is a **placeholder** backed by a static word list, so
//! the pipeline is usable end-to-end. A Hunspell backend (via `spellbook`) is
//! planned; see `docs/ROADMAP.md` (M1).

#![forbid(unsafe_code)]

use langcore::{Diagnostic, Document, Engine, LanguageId, LintKind, Span, Suggestion};
use std::collections::HashSet;

#[cfg(feature = "hunspell")]
mod hunspell;

#[cfg(feature = "hunspell")]
pub use hunspell::{HunspellError, HunspellSpellChecker};

pub use langcore::SpellChecker;

/// A word-list based spell checker.
///
/// Words are compared case-insensitively. Suggestions are produced with a
/// bounded Levenshtein-distance search over the loaded vocabulary.
pub struct WordListSpellChecker {
    language: LanguageId,
    words: HashSet<String>,
}

impl WordListSpellChecker {
    /// Creates a checker from an iterator of known words.
    pub fn from_words(language: LanguageId, words: impl IntoIterator<Item = String>) -> Self {
        Self {
            language,
            words: words.into_iter().map(|w| w.to_lowercase()).collect(),
        }
    }

    /// Loads a newline-separated word list from a string.
    pub fn from_wordlist_str(language: LanguageId, content: &str) -> Self {
        let words = content
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| {
                // Hunspell `.dic` files start with a count and may carry affix flags.
                line.split('/').next().unwrap_or(line).trim().to_string()
            });
        Self::from_words(language, words)
    }
}

impl SpellChecker for WordListSpellChecker {
    fn is_correct(&self, word: &str) -> bool {
        self.words.contains(&word.to_lowercase())
    }

    fn suggest(&self, word: &str) -> Vec<String> {
        let target = word.to_lowercase();
        let max_distance = if target.len() <= 4 { 1 } else { 2 };

        let mut candidates: Vec<(usize, &String)> = self
            .words
            .iter()
            .filter_map(|candidate| {
                let distance = levenshtein(&target, candidate);
                (distance <= max_distance).then_some((distance, candidate))
            })
            .collect();
        candidates.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
        candidates
            .into_iter()
            .take(5)
            .map(|(_, word)| word.clone())
            .collect()
    }

    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        for token in document.tokens.iter().filter(|t| t.is_word()) {
            if !self.is_correct(&token.text) {
                let mut diagnostic = Diagnostic::new(
                    "spell/unknown-word",
                    Span::new(token.span.start, token.span.end),
                    format!("Unknown word: \"{}\"", token.text),
                    LintKind::Spelling,
                    Engine::Spell,
                );
                for suggestion in self.suggest(&token.text) {
                    diagnostic = diagnostic.with_suggestion(Suggestion::replace(suggestion));
                }
                diagnostics.push(diagnostic);
            }
        }
        diagnostics
    }
}

impl WordListSpellChecker {
    /// The language this checker was built for.
    pub fn language(&self) -> LanguageId {
        self.language
    }
}

/// Bounded Levenshtein distance (early-exit at `max`).
fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();

    for (i, ca) in a.iter().enumerate() {
        let mut current = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            let value = (previous[j + 1] + 1)
                .min(current[j] + 1)
                .min(previous[j] + cost);
            current.push(value);
        }
        previous = current;
    }
    previous[b.len()]
}

#[cfg(test)]
const BUILTIN_FR: &[&str] = &[
    "le", "la", "les", "un", "une", "des", "est", "sont", "voiture", "bleue", "bleu", "maison",
    "chien", "chat", "homme", "femme", "enfant", "et", "ou", "mais", "bonjour", "monde", "mot",
    "texte", "couleur", "grand", "petit", "rapide", "lent", "café", "thé",
];

#[cfg(test)]
mod tests {
    use super::*;
    use langcore::{Document, LanguageId};

    #[test]
    fn flags_typo_and_suggests() {
        let checker = WordListSpellChecker::from_words(
            LanguageId::EN,
            ["hello", "world"].iter().map(|s| s.to_string()),
        );
        let doc = Document::new("helo world", LanguageId::EN);
        let diags = checker.check(&doc);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].suggestions[0].value, "hello");
    }

    #[test]
    fn accepts_known_words() {
        let checker = WordListSpellChecker::from_words(
            LanguageId::FR,
            BUILTIN_FR.iter().map(|s| s.to_string()),
        );
        let doc = Document::new("le café", LanguageId::FR);
        assert!(checker.check(&doc).is_empty());
    }

    #[cfg(feature = "hunspell")]
    #[test]
    fn hunspell_checks_and_suggests() {
        let aff = "SET UTF-8\nTRY esianrtolcdugmphbyfvkwzESIANRTOLCDUGMPHBYFVKWZ'\n";
        let dic = "3\nhello\nworld\ncat\n";
        let checker = HunspellSpellChecker::from_strings(LanguageId::EN, aff, dic).unwrap();
        assert!(checker.is_correct("hello"));
        assert!(!checker.is_correct("helo"));

        let doc = Document::new("helo world", LanguageId::EN);
        let diags = checker.check(&doc);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].suggestions.iter().any(|s| s.value == "hello"));
    }

    #[cfg(feature = "hunspell")]
    #[test]
    fn hunspell_missing_dir_is_none() {
        let result =
            HunspellSpellChecker::load_from_dir(LanguageId::EN, "/nonexistent/dictionary/dir");
        assert!(matches!(result, Ok(None)));
    }
}
