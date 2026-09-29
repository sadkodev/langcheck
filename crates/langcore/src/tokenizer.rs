//! Tokenization.

use crate::{Span, Token, TokenKind};
use unicode_segmentation::UnicodeSegmentation;

/// Splits source text into [`Token`]s.
///
/// Language packs may provide smarter tokenizers (handling elision, apostrophes,
/// hyphenation, ...). The core ships with [`SimpleTokenizer`].
pub trait Tokenizer {
    /// Tokenizes `text` into a sequence of tokens covering the whole input.
    fn tokenize(&self, text: &str) -> Vec<Token>;
}

/// A Unicode-aware tokenizer with no language-specific rules.
///
/// It classifies tokens by the first character and keeps every byte of the input
/// covered, so spans always reconstruct the original text.
#[derive(Debug, Default, Clone, Copy)]
pub struct SimpleTokenizer;

impl SimpleTokenizer {
    fn classify(ch: char) -> TokenKind {
        if ch.is_alphabetic() {
            TokenKind::Word
        } else if ch.is_numeric() {
            TokenKind::Number
        } else if ch.is_whitespace() {
            TokenKind::Whitespace
        } else if ch.is_ascii_punctuation() {
            TokenKind::Punctuation
        } else if ch.is_alphanumeric() {
            TokenKind::Word
        } else if ch.is_control() {
            TokenKind::Other
        } else {
            TokenKind::Symbol
        }
    }
}

impl Tokenizer for SimpleTokenizer {
    fn tokenize(&self, text: &str) -> Vec<Token> {
        let mut tokens = Vec::new();
        let mut byte_offset = 0usize;

        // Iterate over grapheme-aware word boundaries while tracking byte offsets.
        let mut current: Option<(TokenKind, usize)> = None; // (kind, start)

        for ch in text.chars() {
            let len = ch.len_utf8();
            let kind = Self::classify(ch);

            match current {
                Some((current_kind, _start)) if current_kind == kind => {
                    // Continue the current run of the same kind.
                }
                Some((current_kind, start)) => {
                    let span = Span::new(start, byte_offset);
                    tokens.push(Token::new(span, current_kind, &text[start..byte_offset]));
                    current = Some((kind, byte_offset));
                }
                None => {
                    current = Some((kind, byte_offset));
                }
            }
            byte_offset += len;
        }

        if let Some((kind, start)) = current {
            let span = Span::new(start, byte_offset);
            tokens.push(Token::new(span, kind, &text[start..byte_offset]));
        }

        tokens
    }
}

/// Splits `text` into sentences by terminal punctuation, keeping offsets.
///
/// This is a lightweight segmenter intended to be replaced by a language pack
/// implementation when available.
pub fn split_sentences(text: &str) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut start = 0usize;

    for (offset, grapheme) in text.grapheme_indices(true) {
        let end = offset + grapheme.len();
        if matches!(grapheme, "." | "!" | "?" | "…") {
            spans.push(Span::new(start, end));
            start = end;
        }
    }
    if start < text.len() {
        spans.push(Span::new(start, text.len()));
    }
    if spans.is_empty() {
        spans.push(Span::new(0, text.len()));
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconstructs_input() {
        let text = "the car is blue";
        let tokens = SimpleTokenizer.tokenize(text);
        let rebuilt: String = tokens.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(rebuilt, text);
    }

    #[test]
    fn handles_utf8_and_spans() {
        let text = "le café est là";
        let tokens = SimpleTokenizer.tokenize(text);
        for token in &tokens {
            assert_eq!(token.span.slice(text), Some(token.text.as_str()));
        }
        assert!(tokens.iter().any(|t| t.text == "café"));
    }

    #[test]
    fn splits_sentences() {
        let text = "Hello world. How are you?";
        let spans = split_sentences(text);
        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].slice(text), Some("Hello world."));
    }
}
