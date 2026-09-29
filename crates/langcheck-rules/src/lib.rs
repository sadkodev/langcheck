//! # langcheck-rules
//!
//! The deterministic (L2–L3) rule engine for langcheck.
//!
//! It contains **language-agnostic** building blocks plus a data-driven DSL. It
//! contains **no language-specific data**: concrete rules live in the language
//! packs (`langcheck-lang-<lang>`), optionally expressed as TOML and assembled
//! with [`data::rules_from_toml`].
//!
//! Building blocks:
//!
//! - [`PhraseRule`] — literal, case-insensitive replacement.
//! - [`PosPatternRule`] — POS-sequence rewrite.
//! - [`WordOrderRule`] — parameterized adjective-placement rule.
//! - [`data`] — TOML DSL for `phrase` / `token` / `pattern` rules.
//!
//! ```
//! use langcore::{LanguageId, Rule};
//! use langcheck_rules::WordOrderRule;
//!
//! let rule = WordOrderRule::adjective_before_noun(LanguageId::EN, ["blue", "big"]);
//! assert_eq!(rule.id(), "en/word-order/adjective-placement");
//! ```

#![forbid(unsafe_code)]

pub mod data;
pub mod dedup;

mod phrase;
mod pos_pattern;
mod word_order;

pub use dedup::dedup_diagnostics;
pub use phrase::PhraseRule;
pub use pos_pattern::{PosPattern, PosPatternRule, Rewrite};
pub use word_order::WordOrderRule;
