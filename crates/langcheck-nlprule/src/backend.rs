//! The nlprule-backed [`Rule`] implementation.

use std::path::Path;

use nlprule::{Rules, Tokenizer};

use langcore::{Diagnostic, Document, LanguageId, Rule, Span};

use crate::{diagnostic_from_parts, rules_file, tokenizer_file};

/// An nlprule grammar checker for a single language.
///
/// Loading is fallible: the caller decides whether missing assets are fatal or
/// simply mean "nlprule is unavailable". The rule ignores langcheck's own
/// tokenization and runs nlprule directly on [`Document::source`].
pub struct NlpruleRule {
    id: String,
    language: LanguageId,
    tokenizer: Tokenizer,
    rules: Rules,
}

impl NlpruleRule {
    /// Loads `lang`'s tokenizer and rules from `dir`.
    ///
    /// `dir` is typically `packs/lang-<code>/nlprule`.
    pub fn load(language: LanguageId, dir: impl AsRef<Path>) -> Result<Self, LoadError> {
        let dir = dir.as_ref();
        let tokenizer_path = dir.join(tokenizer_file(language));
        let rules_path = dir.join(rules_file(language));

        let tokenizer = Tokenizer::new(&tokenizer_path)
            .map_err(|source| LoadError::new(language, tokenizer_path, source))?;
        let rules = Rules::new(&rules_path)
            .map_err(|source| LoadError::new(language, rules_path, source))?;

        Ok(Self {
            id: format!("{}/nlprule", language.code()),
            language,
            tokenizer,
            rules,
        })
    }

    /// Convenience: load, returning `None` when the assets are absent.
    ///
    /// Any I/O error other than "file not found" is also treated as
    /// unavailable, so a broken optional asset never aborts the pipeline.
    pub fn load_if_present(language: LanguageId, dir: impl AsRef<Path>) -> Option<Self> {
        Self::load(language, dir).ok()
    }
}

impl Rule for NlpruleRule {
    fn id(&self) -> &str {
        &self.id
    }

    fn language(&self) -> LanguageId {
        self.language
    }

    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        if document.source.is_empty() {
            return Vec::new();
        }

        self.rules
            .suggest(&document.source, &self.tokenizer)
            .into_iter()
            .map(|suggestion| {
                let byte = suggestion.span().byte();
                diagnostic_from_parts(
                    self.language,
                    suggestion.source(),
                    suggestion.message(),
                    Span::new(byte.start, byte.end),
                    suggestion.replacements(),
                )
            })
            .collect()
    }
}

/// Error returned when an nlprule asset can not be loaded.
#[derive(Debug, thiserror::Error)]
#[error("failed to load nlprule asset for {language}: {path}")]
pub struct LoadError {
    /// The language whose asset failed.
    pub language: LanguageId,
    /// The path that could not be loaded.
    pub path: std::path::PathBuf,
    /// The underlying nlprule error.
    #[source]
    pub source: nlprule::Error,
}

impl LoadError {
    fn new(language: LanguageId, path: std::path::PathBuf, source: nlprule::Error) -> Self {
        Self {
            language,
            path,
            source,
        }
    }
}
