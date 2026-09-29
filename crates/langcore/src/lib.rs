//! # langcore
//!
//! Language-agnostic core for [langcheck](https://github.com/langcheck/langcheck).
//!
//! This crate contains **no language-specific logic**. It defines the shared
//! vocabulary used by every other crate:
//!
//! - [`LanguageId`] — an *open* identifier for supported languages.
//! - [`Span`] — byte ranges into the source text.
//! - [`Token`], [`TokenKind`] and the [`Tokenizer`] trait.
//! - [`Pos`] (Universal POS tags) and the [`Tagger`] trait.
//! - [`Document`] — tokenized source text.
//! - [`Diagnostic`], [`Suggestion`], [`LintKind`], [`Engine`] — the output contract.
//! - [`Rule`] — a stateless deterministic check.
//! - [`SpellChecker`], [`SemanticChecker`] and [`LanguageDetector`] — extension points.
//!
//! Languages are implemented as *packs* (`langcheck-lang-<lang>` crates plus
//! `packs/<lang>` data); see the workspace `AGENTS.md` and `docs/ARCHITECTURE.md`.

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
pub use ext::{LanguageDetector, SemanticChecker, SpellChecker};
pub use id::LanguageId;
pub use pos::Pos;
pub use rule::{Rule, RuleSet};
pub use span::Span;
pub use tagger::{NoopTagger, Tagger};
pub use token::{Token, TokenKind};
pub use tokenizer::{split_sentences, SimpleTokenizer, Tokenizer};
