//! Optional extension points: spelling and semantics.

use crate::{Diagnostic, Document};

/// A spell checker for a single language.
///
/// Implemented by `langcheck-spell`; kept behind a trait so the core stays free
/// of dictionary formats and dependencies.
pub trait SpellChecker: Send + Sync {
    /// Checks the word tokens of `document` and returns spelling diagnostics.
    fn check(&self, document: &Document) -> Vec<Diagnostic>;

    /// Whether `word` is considered correctly spelled.
    fn is_correct(&self, word: &str) -> bool;

    /// Suggested corrections for a misspelled `word`, best first.
    fn suggest(&self, word: &str) -> Vec<String>;
}

/// The optional semantic layer (L4).
///
/// Implementations may use an on-device model. The semantic checker is **never**
/// run over the whole text by the pipeline: only over spans selected by earlier
/// layers. See `docs/ARCHITECTURE.md`.
pub trait SemanticChecker: Send + Sync {
    /// Checks a single span of text for semantic / fluency problems.
    fn check_span(&self, span_text: &str) -> Vec<Diagnostic>;
}
