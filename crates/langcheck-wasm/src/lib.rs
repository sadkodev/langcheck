//! # langcheck-wasm
//!
//! WebAssembly bindings for langcheck (planned).
//!
//! This crate is a placeholder: it exposes a plain Rust function that mirrors the
//! future wasm interface, so the pipeline can be smoke-tested today. Once
//! `wasm-bindgen` is wired in (see `docs/ROADMAP.md`), the same function will be
//! exported to JavaScript.

#![forbid(unsafe_code)]

use langcheck_rules::all_rules;
use langcore::{detect_language, Document, LanguageId, RuleSet};

/// Checks `text` and returns diagnostics as a JSON string.
///
/// `lang` is an ISO 639-1 code (`"en"`, `"fr"`, `"es"`); pass `None` to
/// auto-detect.
pub fn check_to_json(text: &str, lang: Option<&str>) -> String {
    let language = lang
        .and_then(|code| code.parse::<LanguageId>().ok())
        .unwrap_or_else(|| detect_language(text));

    let document = Document::new(text, language);
    let rules: RuleSet = all_rules();
    let diagnostics = rules.check(&document);

    serde_json::json!({
        "language": language.code(),
        "issues": diagnostics,
    })
    .to_string()
}
