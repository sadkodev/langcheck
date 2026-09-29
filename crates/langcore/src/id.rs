//! Supported languages.
//!
//! [`LanguageId`] is an **open** identifier: it wraps a short ISO 639-1/639-3
//! code, so adding a language never requires editing the core. Known languages
//! are exposed as associated constants ([`LanguageId::EN`], [`LanguageId::FR`],
//! [`LanguageId::ES`]).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// Maximum length (in bytes) of a language code stored inline.
const MAX_CODE_LEN: usize = 8;

/// A language identifier, wrapping a short ASCII code (e.g. `"en"`, `"fra"`).
///
/// The value is `Copy` and allocation-free: the code is stored in a fixed-size
/// buffer. This keeps the common path cheap while remaining open to new
/// languages without core changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LanguageId {
    bytes: [u8; MAX_CODE_LEN],
    len: u8,
}

impl LanguageId {
    /// English (`"en"`).
    pub const EN: LanguageId = LanguageId::from_code("en");
    /// French (`"fr"`).
    pub const FR: LanguageId = LanguageId::from_code("fr");
    /// Spanish (`"es"`).
    pub const ES: LanguageId = LanguageId::from_code("es");

    /// Builds an id from a short ASCII code, panicking on codes longer than
    /// eight bytes. Intended for `const` definitions.
    pub const fn from_code(code: &str) -> LanguageId {
        let bytes = code.as_bytes();
        assert!(
            bytes.len() <= MAX_CODE_LEN,
            "language code is longer than 8 bytes"
        );
        let mut buffer = [0u8; MAX_CODE_LEN];
        let mut index = 0;
        while index < bytes.len() {
            buffer[index] = bytes[index];
            index += 1;
        }
        LanguageId {
            bytes: buffer,
            len: bytes.len() as u8,
        }
    }

    /// The ISO code as a string slice.
    pub fn code(&self) -> &str {
        // Safe: the buffer only ever contains ASCII written from a `&str`.
        std::str::from_utf8(&self.bytes[..self.len as usize]).unwrap_or("")
    }

    /// A human-readable English name for the known languages, falling back to
    /// the code itself for unknown ones.
    pub fn name(&self) -> &str {
        match self.code() {
            "en" => "English",
            "fr" => "French",
            "es" => "Spanish",
            other => other,
        }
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
        let normalized = s.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "en" | "eng" | "english" => Ok(LanguageId::EN),
            "fr" | "fra" | "fre" | "french" | "francais" | "français" => Ok(LanguageId::FR),
            "es" | "spa" | "spanish" | "espanol" | "español" => Ok(LanguageId::ES),
            other => {
                if other.is_empty() || other.len() > MAX_CODE_LEN {
                    Err(format!("unsupported language: {other}"))
                } else if other.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
                    Ok(LanguageId::from_code(other))
                } else {
                    Err(format!("unsupported language: {other}"))
                }
            }
        }
    }
}

impl Serialize for LanguageId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for LanguageId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = String::deserialize(deserializer)?;
        code.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_languages() {
        assert_eq!(LanguageId::EN.code(), "en");
        assert_eq!(LanguageId::FR.name(), "French");
        assert_eq!("es".parse::<LanguageId>().unwrap(), LanguageId::ES);
    }

    #[test]
    fn open_to_unknown_codes() {
        let pt = "pt".parse::<LanguageId>().unwrap();
        assert_eq!(pt.code(), "pt");
        assert_eq!(pt.name(), "pt");
        assert!("not a code".parse::<LanguageId>().is_err());
        assert!("toolongcode".parse::<LanguageId>().is_err());
    }

    #[test]
    fn serializes_as_code() {
        let json = serde_json::to_string(&LanguageId::FR).unwrap();
        assert_eq!(json, "\"fr\"");
        let back: LanguageId = serde_json::from_str(&json).unwrap();
        assert_eq!(back, LanguageId::FR);
    }
}
