//! Phrase rules: exact, case-insensitive literal replacements.

use langcore::{Diagnostic, Document, Engine, LanguageId, LintKind, Rule, Span, Suggestion};

/// Replaces every exact occurrence of `from` with `to` (case-insensitive).
///
/// This is the lightest possible rule: it requires no POS tagging and is ideal
/// for typography, common misspellings and fixed phrase corrections.
pub struct PhraseRule {
    id: String,
    message: String,
    kind: LintKind,
    from: String,
    to: String,
    language: LanguageId,
}

impl PhraseRule {
    /// Creates a phrase rule. The language is derived from the rule id prefix
    /// (`en/`, `fr/`, `es/`); unknown prefixes default to English.
    pub fn new(
        id: impl Into<String>,
        message: impl Into<String>,
        kind: LintKind,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> Self {
        let id = id.into();
        let language = language_from_id(&id);
        Self {
            id,
            message: message.into(),
            kind,
            from: from.into(),
            to: to.into(),
            language,
        }
    }

    /// Overrides the language.
    pub fn with_language(mut self, language: LanguageId) -> Self {
        self.language = language;
        self
    }
}

pub(crate) fn language_from_id(id: &str) -> LanguageId {
    match id.split('/').next() {
        Some("fr") => LanguageId::Fr,
        Some("es") => LanguageId::Es,
        _ => LanguageId::En,
    }
}

impl Rule for PhraseRule {
    fn id(&self) -> &str {
        &self.id
    }

    fn language(&self) -> LanguageId {
        self.language
    }

    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        if self.from.is_empty() || self.from == self.to {
            return Vec::new();
        }

        let haystack = document.source.to_lowercase();
        let needle = self.from.to_lowercase();
        let mut diagnostics = Vec::new();
        let mut offset = 0usize;

        while let Some(found) = haystack[offset..].find(&needle) {
            let start = offset + found;
            let end = start + needle.len();
            // Guard against matching inside a multi-byte boundary mismatch.
            if document.source.is_char_boundary(start) && document.source.is_char_boundary(end) {
                diagnostics.push(
                    Diagnostic::new(
                        &self.id,
                        Span::new(start, end),
                        &self.message,
                        self.kind,
                        Engine::Rules,
                    )
                    .with_suggestion(Suggestion::replace(self.to.clone())),
                );
            }
            offset = end.max(start + 1);
        }

        diagnostics
    }
}
