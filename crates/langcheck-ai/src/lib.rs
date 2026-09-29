//! # langcheck-ai
//!
//! The optional semantic layer (L4) of langcheck.
//!
//! **Design contract:** this layer is never run over the whole document. The
//! pipeline sends only spans that the deterministic layers (L0–L3) could not
//! resolve, or that the user explicitly requested. Keeping the AI layer separate
//! guarantees:
//!
//! - determinism and speed for the common case,
//! - offline/private operation when AI is disabled,
//! - an explicit, opt-in boundary for any model dependency.
//!
//! The current implementation is a stub implementing
//! [`langcore::SemanticChecker`] that reports nothing. A local ONNX model (via
//! `ort`) or a remote API can be plugged behind the `onnx` feature.

#![forbid(unsafe_code)]

use langcore::{Diagnostic, SemanticChecker};

/// Configuration for the semantic layer.
#[derive(Debug, Clone, Default)]
pub struct SemanticConfig {
    /// Maximum number of characters to send in a single semantic pass.
    pub max_chars: Option<usize>,
    /// Whether the layer is enabled at all.
    pub enabled: bool,
}

/// A no-op semantic checker used when AI is disabled.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopSemanticChecker;

impl SemanticChecker for NoopSemanticChecker {
    fn check_span(&self, _span_text: &str) -> Vec<Diagnostic> {
        Vec::new()
    }
}

/// Whether semantic checking is compiled in.
pub const fn is_available() -> bool {
    cfg!(feature = "onnx")
}
