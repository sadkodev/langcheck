//! The [`Tagger`] trait.
//!
//! The core defines the interface only; concrete, language-aware taggers live in
//! the language packs (`langcheck-lang-<lang>`). This keeps `langcore` free of
//! any language-specific data.

use crate::{LanguageId, Pos, Token};

/// Assigns a [`Pos`] tag to each token of a sentence.
///
/// Implementations live in language packs. The document constructor in
/// [`crate::Document`] defaults to a neutral, all-[`Pos::X`] tagging so the core
/// works without any language data.
pub trait Tagger {
    /// Tags a slice of tokens for `language`, returning tags aligned 1:1 by index.
    ///
    /// Non-word tokens receive [`Pos::X`].
    fn tag(&self, tokens: &[Token], language: LanguageId) -> Vec<Pos>;
}

/// A tagger that labels every token [`Pos::X`].
///
/// This is the neutral default used when no language pack provides a tagger.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopTagger;

impl Tagger for NoopTagger {
    fn tag(&self, tokens: &[Token], _language: LanguageId) -> Vec<Pos> {
        vec![Pos::X; tokens.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tokenizer;

    #[test]
    fn noop_tagger_labels_everything_unknown() {
        let tokens = crate::SimpleTokenizer.tokenize("the car");
        let tags = NoopTagger.tag(&tokens, LanguageId::EN);
        assert_eq!(tags, vec![Pos::X, Pos::X, Pos::X]);
    }
}
