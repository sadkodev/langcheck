//! Tokens produced by a [`Tokenizer`](crate::Tokenizer).

use crate::Span;
use serde::{Deserialize, Serialize};

/// The lexical class of a [`Token`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenKind {
    /// A word (letters, possibly with apostrophes or hyphens).
    Word,
    /// A sequence of digits.
    Number,
    /// A run of whitespace.
    Whitespace,
    /// A punctuation mark.
    Punctuation,
    /// A symbol (currency, math, emoji, ...).
    Symbol,
    /// Anything else.
    Other,
}

/// A single token of the source text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Token {
    /// The token's byte span in the source.
    pub span: Span,
    /// The lexical class.
    pub kind: TokenKind,
    /// The exact source text of the token.
    pub text: String,
}

impl Token {
    /// Creates a new token.
    pub fn new(span: Span, kind: TokenKind, text: impl Into<String>) -> Self {
        Self {
            span,
            kind,
            text: text.into(),
        }
    }

    /// The lowercased form of the token text.
    pub fn lower(&self) -> String {
        self.text.to_lowercase()
    }

    /// Whether the token is a word.
    pub const fn is_word(&self) -> bool {
        matches!(self.kind, TokenKind::Word)
    }
}
