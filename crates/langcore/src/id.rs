//! Supported languages.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// A language supported (or planned) by langcheck.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LanguageId {
    /// English.
    En,
    /// French.
    Fr,
    /// Spanish.
    Es,
}

impl LanguageId {
    /// The ISO 639-1 code (`"en"`, `"fr"`, `"es"`).
    pub const fn code(self) -> &'static str {
        match self {
            LanguageId::En => "en",
            LanguageId::Fr => "fr",
            LanguageId::Es => "es",
        }
    }

    /// The English name of the language.
    pub const fn name(self) -> &'static str {
        match self {
            LanguageId::En => "English",
            LanguageId::Fr => "French",
            LanguageId::Es => "Spanish",
        }
    }

    /// All languages currently known to the core.
    pub const fn all() -> &'static [LanguageId] {
        &[LanguageId::En, LanguageId::Fr, LanguageId::Es]
    }
}

impl fmt::Display for LanguageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for LanguageId {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "en" | "eng" | "english" => Ok(LanguageId::En),
            "fr" | "fra" | "fre" | "french" | "francais" | "français" => Ok(LanguageId::Fr),
            "es" | "spa" | "spanish" | "espanol" | "español" => Ok(LanguageId::Es),
            other => Err(format!("unsupported language: {other}")),
        }
    }
}
