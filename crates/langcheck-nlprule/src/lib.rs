//! # langcheck-nlprule
//!
//! Optional [nlprule](https://github.com/bminixhofer/nlprule) integration for
//! langcheck, behind the `nlprule` feature.
//!
//! nlprule performs rule-based grammatical error correction using resources
//! derived from LanguageTool. The compiled `*.bin` assets are **LGPL-2.1**;
//! they are loaded at runtime from the language pack (`packs/<lang>/nlprule/`)
//! and are never embedded in, or copied into, the permissive crates.
//!
//! The integration exposes nlprule as a normal [`langcore::Rule`] so it can be
//! pushed into a [`langcore::RuleSet`] together with the hand-written rules:
//!
//! ```no_run
//! # #[cfg(feature = "nlprule")] {
//! use langcore::{Document, LanguageId, RuleSet};
//! use langcheck_nlprule::NlpruleRule;
//!
//! let rule = NlpruleRule::load(LanguageId::EN, "packs/lang-en/nlprule").unwrap();
//! let mut set = RuleSet::new();
//! set.push(rule);
//! let diags = set.check(&Document::new("She was not been here since Monday.", LanguageId::EN));
//! # let _ = diags;
//! # }
//! ```
//!
//! When the assets are missing or the feature is off, nothing is loaded and the
//! checker degrades to a no-op; the pipeline keeps working offline.

#![forbid(unsafe_code)]

use langcore::{Diagnostic, Engine, LanguageId, LintKind, Span, Suggestion};

#[cfg(feature = "nlprule")]
mod backend;

#[cfg(feature = "nlprule")]
pub use backend::NlpruleRule;

/// Whether the nlprule backend is compiled in.
pub const fn is_available() -> bool {
    cfg!(feature = "nlprule")
}

/// Whether nlprule ships rules for `lang`.
///
/// Upstream supports English and Spanish; other languages (e.g. French) have no
/// binaries, so callers should skip loading instead of reporting an error.
pub fn supports(lang: LanguageId) -> bool {
    matches!(lang.code(), "en" | "es")
}

/// Canonical asset file name for a language (`en_tokenizer.bin`, ...).
pub fn tokenizer_file(lang: LanguageId) -> String {
    format!("{}_tokenizer.bin", lang.code())
}

/// Canonical rules file name for a language (`en_rules.bin`, ...).
pub fn rules_file(lang: LanguageId) -> String {
    format!("{}_rules.bin", lang.code())
}

/// Maps an nlprule suggestion source (e.g. `GRAMMAR/WAS_BEEN/1`) to a
/// [`LintKind`]. The source is a `/`-separated rule id whose first component
/// names the category.
#[cfg_attr(not(feature = "nlprule"), allow(dead_code))]
fn kind_from_source(source: &str) -> LintKind {
    let category = source
        .split(['/', '.'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match category.as_str() {
        "typos" | "spelling" | "confused_words" => LintKind::Spelling,
        "punctuation" => LintKind::Punctuation,
        "word_order" | "wordorder" => LintKind::WordOrder,
        "style" | "redundancy" | "collocations" => LintKind::Style,
        _ => LintKind::Grammar,
    }
}

/// Builds a [`Diagnostic`] from an nlprule suggestion.
///
/// Kept free of nlprule types so it can be unit-tested without the feature.
#[allow(clippy::too_many_arguments)]
#[cfg_attr(not(feature = "nlprule"), allow(dead_code))]
fn diagnostic_from_parts(
    language: LanguageId,
    source: &str,
    message: &str,
    span: Span,
    replacements: &[String],
) -> Diagnostic {
    let mut diagnostic = Diagnostic::new(
        format!(
            "{}/nlprule/{}",
            language.code(),
            source.to_ascii_lowercase()
        ),
        span,
        message,
        kind_from_source(source),
        Engine::Rules,
    );
    for replacement in replacements {
        diagnostic = diagnostic.with_suggestion(Suggestion::replace(replacement.clone()));
    }
    diagnostic
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_kind_by_category() {
        assert_eq!(kind_from_source("GRAMMAR/WAS_BEEN/1"), LintKind::Grammar);
        assert_eq!(kind_from_source("TYPOS/foo"), LintKind::Spelling);
        assert_eq!(kind_from_source("PUNCTUATION/bar"), LintKind::Punctuation);
        assert_eq!(kind_from_source("WORD_ORDER/x"), LintKind::WordOrder);
        assert_eq!(kind_from_source("STYLE/x"), LintKind::Style);
    }

    #[test]
    fn builds_namespaced_diagnostic() {
        let diagnostic = diagnostic_from_parts(
            LanguageId::EN,
            "GRAMMAR/WAS_BEEN/1",
            "Did you mean was not?",
            Span::new(4, 16),
            &["was not".to_string()],
        );
        assert_eq!(diagnostic.rule, "en/nlprule/grammar/was_been/1");
        assert_eq!(diagnostic.span, Span::new(4, 16));
        assert_eq!(diagnostic.suggestions[0].value, "was not");
    }
}
