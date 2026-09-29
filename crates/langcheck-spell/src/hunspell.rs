//! Hunspell-backed spell checking via [`spellbook`].
//!
//! Loads `.aff`/`.dic` pairs (typically from `packs/<lang>/lexicon/`) at
//! runtime. The dictionary data is never embedded in the binary; it is
//! license-separated under `packs/`.

use std::path::{Path, PathBuf};

use spellbook::Dictionary;

use langcore::{Diagnostic, Document, Engine, LanguageId, LintKind, Span, Suggestion};

use crate::SpellChecker;

/// A Hunspell spell checker.
///
/// `check` uses spellbook's checker defaults; suggestions come from
/// spellbook's default suggester (edit distance + n-gram similarity).
pub struct HunspellSpellChecker {
    language: LanguageId,
    dictionary: Dictionary,
    aff_path: PathBuf,
    dic_path: PathBuf,
}

impl HunspellSpellChecker {
    /// Loads an `.aff`/`.dic` pair from disk.
    pub fn load(
        language: LanguageId,
        aff: impl AsRef<Path>,
        dic: impl AsRef<Path>,
    ) -> Result<Self, HunspellError> {
        let aff = aff.as_ref();
        let dic = dic.as_ref();
        let aff_content = std::fs::read_to_string(aff)
            .map_err(|source| HunspellError::io(language, aff, dic, source))?;
        let dic_content = std::fs::read_to_string(dic)
            .map_err(|source| HunspellError::io(language, aff, dic, source))?;

        let dictionary = Dictionary::new(&aff_content, &dic_content)
            .map_err(|source| HunspellError::parse(language, aff, dic, source))?;

        Ok(Self {
            language,
            dictionary,
            aff_path: aff.to_path_buf(),
            dic_path: dic.to_path_buf(),
        })
    }

    /// Builds a checker directly from `.aff`/`.dic` contents.
    pub fn from_strings(
        language: LanguageId,
        aff: &str,
        dic: &str,
    ) -> Result<Self, spellbook::ParseDictionaryError> {
        let dictionary = Dictionary::new(aff, dic)?;
        Ok(Self {
            language,
            dictionary,
            aff_path: PathBuf::from("<inline>.aff"),
            dic_path: PathBuf::from("<inline>.dic"),
        })
    }

    /// Looks for an `.aff`/`.dic` pair inside `dir` and loads the first match.
    ///
    /// Returns `Ok(None)` when the directory holds no dictionary.
    pub fn load_from_dir(
        language: LanguageId,
        dir: impl AsRef<Path>,
    ) -> Result<Option<Self>, HunspellError> {
        let dir = dir.as_ref();
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(_) => return Ok(None),
        };

        let mut aff = None;
        let mut dic = None;
        for entry in entries.flatten() {
            let path = entry.path();
            match path.extension().and_then(|ext| ext.to_str()) {
                Some("aff") if aff.is_none() => aff = Some(path),
                Some("dic") if dic.is_none() => dic = Some(path),
                _ => {}
            }
        }

        match (aff, dic) {
            (Some(aff), Some(dic)) => Self::load(language, &aff, &dic).map(Some),
            _ => Ok(None),
        }
    }

    /// The language this checker was built for.
    pub fn language(&self) -> LanguageId {
        self.language
    }

    /// The `.aff` path this checker was loaded from.
    pub fn aff_path(&self) -> &Path {
        &self.aff_path
    }

    /// The `.dic` path this checker was loaded from.
    pub fn dic_path(&self) -> &Path {
        &self.dic_path
    }
}

impl SpellChecker for HunspellSpellChecker {
    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        for token in document.tokens.iter().filter(|t| t.is_word()) {
            if !self.is_correct(&token.text) {
                let mut diagnostic = Diagnostic::new(
                    "spell/unknown-word",
                    Span::new(token.span.start, token.span.end),
                    format!("Unknown word: \"{}\"", token.text),
                    LintKind::Spelling,
                    Engine::Spell,
                );
                for suggestion in self.suggest(&token.text) {
                    diagnostic = diagnostic.with_suggestion(Suggestion::replace(suggestion));
                }
                diagnostics.push(diagnostic);
            }
        }
        diagnostics
    }

    fn is_correct(&self, word: &str) -> bool {
        self.dictionary.check(word)
    }

    fn suggest(&self, word: &str) -> Vec<String> {
        let mut out = Vec::new();
        self.dictionary.suggest(word, &mut out);
        out.truncate(5);
        out
    }
}

/// Error loading a Hunspell dictionary.
#[derive(Debug, thiserror::Error)]
#[error("failed to load Hunspell dictionary for {language} ({aff}, {dic}): {message}")]
pub struct HunspellError {
    /// The language whose dictionary failed to load.
    pub language: LanguageId,
    /// The `.aff` path.
    pub aff: PathBuf,
    /// The `.dic` path.
    pub dic: PathBuf,
    /// Human-readable cause (`std::error::Error` when available, otherwise the
    /// `Display` form of spellbook's parse error).
    pub message: String,
}

impl HunspellError {
    fn io(language: LanguageId, aff: &Path, dic: &Path, source: std::io::Error) -> Self {
        Self {
            language,
            aff: aff.to_path_buf(),
            dic: dic.to_path_buf(),
            message: source.to_string(),
        }
    }

    fn parse(
        language: LanguageId,
        aff: &Path,
        dic: &Path,
        source: spellbook::ParseDictionaryError,
    ) -> Self {
        Self {
            language,
            aff: aff.to_path_buf(),
            dic: dic.to_path_buf(),
            message: source.to_string(),
        }
    }
}
