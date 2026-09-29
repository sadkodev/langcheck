//! POS-pattern rules: match sequences of Universal POS tags.

use langcore::{Diagnostic, Document, Engine, LanguageId, LintKind, Pos, Rule, Span, Suggestion};

/// A pattern over word tokens expressed as a sequence of [`Pos`] tags.
///
/// A rule matches when the (word-only) tag sequence contains the pattern as a
/// contiguous subsequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PosPattern {
    /// The POS tags that must appear contiguously.
    pub tags: Vec<Pos>,
}

impl PosPattern {
    /// Creates a pattern from a list of tags.
    pub fn new(tags: impl Into<Vec<Pos>>) -> Self {
        Self { tags: tags.into() }
    }

    /// Length of the pattern in tokens.
    pub fn len(&self) -> usize {
        self.tags.len()
    }

    /// Whether the pattern is empty.
    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }
}

/// A function that rewrites the matched word texts into a replacement.
pub type Rewrite = Box<dyn Fn(&[String]) -> Option<String> + Send + Sync>;

/// A rule that flags occurrences of a [`PosPattern`] and rewrites them.
pub struct PosPatternRule {
    id: String,
    message: String,
    kind: LintKind,
    pattern: PosPattern,
    language: LanguageId,
    /// Given the matched word texts, produce a replacement suggestion.
    rewrite: Rewrite,
}

impl PosPatternRule {
    /// Creates a POS-pattern rule.
    pub fn new(
        id: impl Into<String>,
        message: impl Into<String>,
        kind: LintKind,
        pattern: PosPattern,
        rewrite: impl Fn(&[String]) -> Option<String> + Send + Sync + 'static,
    ) -> Self {
        let id = id.into();
        let language = super::phrase::language_from_id(&id);
        Self {
            id,
            message: message.into(),
            kind,
            pattern,
            language,
            rewrite: Box::new(rewrite),
        }
    }
}

impl Rule for PosPatternRule {
    fn id(&self) -> &str {
        &self.id
    }

    fn language(&self) -> LanguageId {
        self.language
    }

    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        if self.pattern.is_empty() {
            return Vec::new();
        }

        let words = document.word_indices();
        let mut diagnostics = Vec::new();

        if words.len() < self.pattern.len() {
            return diagnostics;
        }

        for window_start in 0..=(words.len() - self.pattern.len()) {
            let window = &words[window_start..window_start + self.pattern.len()];
            let matches = window
                .iter()
                .zip(self.pattern.tags.iter())
                .all(|((_, tag), expected)| tag == expected);

            if !matches {
                continue;
            }

            // Spans cover from the first to the last matched word.
            let first = window.first().map(|(i, _)| *i).unwrap_or(0);
            let last = window.last().map(|(i, _)| *i).unwrap_or(0);
            let span = Span::new(
                document.tokens[first].span.start,
                document.tokens[last].span.end,
            );

            let texts: Vec<String> = window
                .iter()
                .map(|(i, _)| document.tokens[*i].text.clone())
                .collect();

            if let Some(replacement) = (self.rewrite)(&texts) {
                diagnostics.push(
                    Diagnostic::new(&self.id, span, &self.message, self.kind, Engine::Rules)
                        .with_suggestion(Suggestion::replace(replacement)),
                );
            }
        }

        diagnostics
    }
}
