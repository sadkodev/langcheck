//! A tokenized document: tokens plus optional POS tags.

use crate::{
    BasicTagger, LanguageId, Pos, SimpleTokenizer, Span, Tagger, Token, TokenKind, Tokenizer,
};

/// A tokenized view over a piece of text.
#[derive(Debug, Clone)]
pub struct Document {
    /// The original, unmodified source text.
    pub source: String,
    /// The detected or requested language.
    pub language: LanguageId,
    /// Tokens covering the whole source.
    pub tokens: Vec<Token>,
    /// POS tags aligned 1:1 with `tokens`.
    pub tags: Vec<Pos>,
}

impl Document {
    /// Builds a document using the [`SimpleTokenizer`] and [`BasicTagger`].
    pub fn new(source: impl Into<String>, language: LanguageId) -> Self {
        let source = source.into();
        let tokens = SimpleTokenizer.tokenize(&source);
        let tags = BasicTagger.tag(&tokens, language);
        Self {
            source,
            language,
            tokens,
            tags,
        }
    }

    /// The word tokens, paired with their POS tags.
    pub fn words(&self) -> impl Iterator<Item = (&Token, Pos)> {
        self.tokens
            .iter()
            .zip(self.tags.iter().copied())
            .filter(|(token, _)| token.is_word())
    }

    /// Indexes (`token index`, `tag`) of the word tokens only.
    pub fn word_indices(&self) -> Vec<(usize, Pos)> {
        self.tokens
            .iter()
            .enumerate()
            .filter(|(_, token)| token.is_word())
            .map(|(index, _)| (index, self.tags[index]))
            .collect()
    }

    /// Returns the tokens whose span lies within `span`.
    pub fn tokens_in(&self, span: Span) -> impl Iterator<Item = (usize, &Token)> {
        self.tokens
            .iter()
            .enumerate()
            .filter(move |(_, token)| span.start <= token.span.start && token.span.end <= span.end)
    }

    /// The source slice for a span.
    pub fn slice(&self, span: Span) -> Option<&str> {
        span.slice(&self.source)
    }

    // --- Small accessors used by rules -------------------------------------

    /// Token at `index`, if any.
    pub fn token(&self, index: usize) -> Option<&Token> {
        self.tokens.get(index)
    }

    /// POS tag at `index`, if any.
    pub fn tag_at(&self, index: usize) -> Option<Pos> {
        self.tags.get(index).copied()
    }

    /// Whether the token at `index` is a word token.
    pub fn is_word_at(&self, index: usize) -> bool {
        self.tokens
            .get(index)
            .map(|t| t.kind == TokenKind::Word)
            .unwrap_or(false)
    }

    /// The lowercased text of the token at `index`.
    pub fn lower_at(&self, index: usize) -> Option<String> {
        self.tokens.get(index).map(|t| t.lower())
    }
}
