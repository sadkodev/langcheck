//! The output contract: diagnostics, suggestions, kinds and engines.

use crate::Span;
use serde::{Deserialize, Serialize};

/// The engine that produced a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    /// Deterministic rule engine.
    Rules,
    /// Spell checker.
    Spell,
    /// Optional semantic / AI layer.
    Ai,
}

/// A coarse category for a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum LintKind {
    /// Spelling.
    Spelling,
    /// Punctuation and typography.
    Punctuation,
    /// Grammar (agreement, morphology, ...).
    Grammar,
    /// Word order / misordering.
    WordOrder,
    /// Style and usage.
    Style,
    /// Semantics (reserved for the AI layer).
    Semantics,
}

/// A proposed replacement for the text covered by a [`Diagnostic`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Suggestion {
    /// The replacement text. Empty means "delete".
    pub value: String,
    /// A short, human-readable label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

impl Suggestion {
    /// A plain replacement.
    pub fn replace(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: None,
        }
    }

    /// A labelled replacement.
    pub fn labelled(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: Some(label.into()),
        }
    }
}

/// A single problem found in the text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    /// Stable rule identifier, e.g. `en/word-order/adjective-placement`.
    pub rule: String,
    /// Where the problem is.
    pub span: Span,
    /// A human-readable explanation.
    pub message: String,
    /// Category.
    pub kind: LintKind,
    /// Which engine produced it.
    pub engine: Engine,
    /// Possible fixes, best first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suggestions: Vec<Suggestion>,
    /// Optional overall replacement for the whole text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
}

impl Diagnostic {
    /// Creates a diagnostic with the given core fields and no suggestions.
    pub fn new(
        rule: impl Into<String>,
        span: Span,
        message: impl Into<String>,
        kind: LintKind,
        engine: Engine,
    ) -> Self {
        Self {
            rule: rule.into(),
            span,
            message: message.into(),
            kind,
            engine,
            suggestions: Vec::new(),
            replacement: None,
        }
    }

    /// Adds a suggestion (chainable).
    pub fn with_suggestion(mut self, suggestion: Suggestion) -> Self {
        self.suggestions.push(suggestion);
        self
    }

    /// Sets the whole-text replacement (chainable).
    pub fn with_replacement(mut self, replacement: impl Into<String>) -> Self {
        self.replacement = Some(replacement.into());
        self
    }
}
