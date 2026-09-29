//! Word-order rules.
//!
//! Word order is a *syntactic* property expressible with POS + lexicon checks.
//! The flagship rule flags Romance-style adjective placement in English
//! (`the car blue` → `the blue car`), a very common L1-interference error for
//! French/Spanish speakers.
//!
//! The rule is **parameterized** by the language and the adjective lexicon, so
//! the generic engine stays free of any hardcoded language data.

use std::collections::HashSet;

use langcore::{Diagnostic, Document, Engine, LanguageId, LintKind, Pos, Rule, Span, Suggestion};

/// A rule that flags `DET NOUN ADJ` and rewrites it as `DET ADJ NOUN`.
pub struct WordOrderRule {
    id: String,
    message: String,
    language: LanguageId,
    adjectives: HashSet<String>,
}

impl WordOrderRule {
    /// Builds an adjective-before-noun rule for `language`.
    ///
    /// `adjectives` is the pack-provided lexicon of adjectives recognized by the
    /// rule (case-insensitive). `message` is the pack-provided explanation.
    pub fn adjective_before_noun(
        language: LanguageId,
        adjectives: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            id: format!("{}/word-order/adjective-placement", language.code()),
            message: format!(
                "In {}, adjectives usually come before the noun they modify.",
                language.name()
            ),
            language,
            adjectives: adjectives
                .into_iter()
                .map(|word| word.into().to_lowercase())
                .collect(),
        }
    }

    /// Overrides the human-readable message.
    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }

    fn is_adjective(&self, word: &str) -> bool {
        self.adjectives.contains(&word.to_lowercase())
    }
}

impl Rule for WordOrderRule {
    fn id(&self) -> &str {
        &self.id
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
            if !self.is_adjective(&adjective) {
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
                    &self.id,
                    span,
                    &self.message,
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
