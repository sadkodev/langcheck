//! Optional extension points: spelling, semantics and language detection.

use crate::{Diagnostic, Document, LanguageId};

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

/// Detects the language of a piece of text.
///
/// The core defines the interface only. The default implementation lives in
/// `langcheck-lang` (backed by a language detector), keeping `langcore` free of
/// model dependencies.
pub trait LanguageDetector: Send + Sync {
    /// Returns the most likely language of `text`, or `None` if undetermined.
    fn detect(&self, text: &str) -> Option<LanguageId>;

    /// Like [`LanguageDetector::detect`], but also returns a confidence in
    /// `[0.0, 1.0]`. The default delegates to [`LanguageDetector::detect`] with
    /// a confidence of `1.0`.
    fn detect_with_confidence(&self, text: &str) -> Option<(LanguageId, f64)> {
        self.detect(text).map(|language| (language, 1.0))
    }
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
