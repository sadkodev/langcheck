//! Word-order rules.
//!
//! Word order is a *syntactic* property expressible with POS + lexicon checks.
//! The flagship rule flags Romance-style adjective placement in English
//! (`the car blue` → `the blue car`), a very common L1-interference error for
//! French/Spanish speakers.

use langcore::{Diagnostic, Document, Engine, LanguageId, LintKind, Pos, Rule, Span, Suggestion};

/// The set of words treated as adjectives by the word-order rules.
///
/// A curated, dependency-free list is enough for a PoC; language packs can
/// replace it with a full lexicon later.
const ENGLISH_ADJECTIVES: &[&str] = &[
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

fn is_adjective(word: &str) -> bool {
    ENGLISH_ADJECTIVES.contains(&word.to_lowercase().as_str())
}

/// A rule that flags `DET NOUN ADJ` and rewrites it as `DET ADJ NOUN`.
pub struct WordOrderRule {
    id: &'static str,
    message: &'static str,
    language: LanguageId,
}

impl WordOrderRule {
    /// The English "adjective before noun" rule.
    pub fn adjective_before_noun() -> Self {
        Self {
            id: "en/word-order/adjective-placement",
            message: "In English, adjectives usually come before the noun they modify.",
            language: LanguageId::En,
        }
    }
}

impl Rule for WordOrderRule {
    fn id(&self) -> &str {
        self.id
    }

    fn language(&self) -> LanguageId {
        self.language
    }

    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let words = document.word_indices();
        let mut diagnostics = Vec::new();

        if words.len() < 3 {
            return diagnostics;
        }

        for window in words.windows(3) {
            let (det_idx, det_tag) = window[0];
            let (noun_idx, noun_tag) = window[1];
            let (adj_idx, _) = window[2];

            if det_tag != Pos::Det || noun_tag != Pos::Noun {
                continue;
            }
            let adjective = document.tokens[adj_idx].text.clone();
            if !is_adjective(&adjective) {
                continue;
            }

            let noun = document.tokens[noun_idx].text.clone();
            let reordered = format!("{adjective} {noun}");
            let span = Span::new(
                document.tokens[noun_idx].span.start,
                document.tokens[adj_idx].span.end,
            );

            // Whole-sentence replacement: keep the determiner, move the adjective.
            let det = document.tokens[det_idx].text.clone();
            let before = &document.source[..span.start];
            let after = &document.source[span.end..];
            let replacement = format!("{before}{reordered}{after}");
            let _ = det;

            diagnostics.push(
                Diagnostic::new(
                    self.id,
                    span,
                    self.message,
                    LintKind::WordOrder,
                    Engine::Rules,
                )
                .with_suggestion(Suggestion::replace(reordered))
                .with_replacement(replacement),
            );
        }

        diagnostics
    }
}
