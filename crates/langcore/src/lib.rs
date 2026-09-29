//! # langcore
//!
//! Language-agnostic core for [langcheck](https://github.com/langcheck/langcheck).
//!
//! This crate contains **no language-specific logic**. It defines the shared
//! vocabulary used by every other crate:
//!
//! - [`LanguageId`] — supported languages.
//! - [`Span`] — byte ranges into the source text.
//! - [`Token`], [`TokenKind`] and the [`Tokenizer`] trait.
//! - [`Pos`] (Universal POS tags) and the [`Tagger`] trait.
//! - [`Document`] — tokenized source text.
//! - [`Diagnostic`], [`Suggestion`], [`LintKind`], [`Engine`] — the output contract.
//! - [`Rule`] — a stateless deterministic check.
//! - [`SpellChecker`] and [`SemanticChecker`] — optional extension points.
//!
//! Languages are implemented as *packs* that build on these traits; see the
//! workspace `AGENTS.md` and `docs/ARCHITECTURE.md`.

#![forbid(unsafe_code)]

mod diagnostic;
mod document;
mod ext;
mod id;
mod pos;
mod rule;
mod span;
mod tagger;
mod token;
mod tokenizer;

pub use diagnostic::{Diagnostic, Engine, LintKind, Suggestion};
pub use document::Document;
pub use ext::{SemanticChecker, SpellChecker};
pub use id::LanguageId;
pub use pos::Pos;
pub use rule::{Rule, RuleSet};
pub use span::Span;
pub use tagger::{BasicTagger, Tagger};
pub use token::{Token, TokenKind};
pub use tokenizer::{split_sentences, SimpleTokenizer, Tokenizer};

/// Detects the most likely language of `text`.
///
/// This is a deliberately small, dependency-free heuristic based on a handful of
/// high-frequency function words. It returns [`LanguageId::En`] when no signal is
/// found.
pub fn detect_language(text: &str) -> LanguageId {
    const EN: &[&str] = &[
        "the", "and", "is", "are", "of", "to", "in", "you", "that", "it",
    ];
    const FR: &[&str] = &[
        "le", "la", "les", "est", "et", "des", "une", "un", "que", "qui", "pour", "dans",
    ];
    const ES: &[&str] = &[
        "el", "la", "los", "las", "es", "y", "de", "una", "un", "que", "por", "para",
    ];

    let mut best = (LanguageId::En, 0usize);
    for (lang, words) in [
        (LanguageId::En, EN),
        (LanguageId::Fr, FR),
        (LanguageId::Es, ES),
    ] {
        let mut score = 0usize;
        for token in text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
        {
            let lower = token.to_lowercase();
            if words.contains(&lower.as_str()) {
                score += 1;
            }
        }
        if score > best.1 {
            best = (lang, score);
        }
    }
    best.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_english() {
        assert_eq!(detect_language("the car is blue"), LanguageId::En);
    }

    #[test]
    fn detects_french() {
        assert_eq!(detect_language("la voiture est bleue"), LanguageId::Fr);
    }

    #[test]
    fn detects_spanish() {
        assert_eq!(detect_language("el coche es azul"), LanguageId::Es);
    }
}
