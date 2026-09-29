//! `lingua`-backed language detection.
//!
//! Only the languages configured at build time (`english`, `french`, `spanish`
//! features of `lingua`) are passed to the detector, so no other models are
//! downloaded or embedded.

use langcore::{LanguageDetector, LanguageId};
use lingua::LanguageDetectorBuilder;

/// A [`LanguageDetector`] wrapping `lingua`.
pub struct LinguaDetector {
    detector: lingua::LanguageDetector,
}

impl LinguaDetector {
    /// Builds a detector limited to `languages`.
    ///
    /// Returns `None` if no language could be mapped (e.g. an unknown code).
    pub fn new(languages: &[LanguageId]) -> Option<Self> {
        let mapped: Vec<lingua::Language> =
            languages.iter().filter_map(|id| to_lingua(*id)).collect();
        if mapped.is_empty() {
            return None;
        }
        let detector = LanguageDetectorBuilder::from_languages(&mapped).build();
        Some(Self { detector })
    }
}

impl LanguageDetector for LinguaDetector {
    fn detect(&self, text: &str) -> Option<LanguageId> {
        self.detector.detect_language_of(text).and_then(from_lingua)
    }

    fn detect_with_confidence(&self, text: &str) -> Option<(LanguageId, f64)> {
        let values = self.detector.compute_language_confidence_values(text);
        values
            .into_iter()
            .next()
            .and_then(|(language, confidence)| from_lingua(language).map(|id| (id, confidence)))
    }
}

fn to_lingua(id: LanguageId) -> Option<lingua::Language> {
    Some(match id.code() {
        "en" => lingua::Language::English,
        "fr" => lingua::Language::French,
        "es" => lingua::Language::Spanish,
        _ => return None,
    })
}

fn from_lingua(language: lingua::Language) -> Option<LanguageId> {
    Some(match language {
        lingua::Language::English => LanguageId::EN,
        lingua::Language::French => LanguageId::FR,
        lingua::Language::Spanish => LanguageId::ES,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_known_languages() {
        let detector = LinguaDetector::new(&[LanguageId::EN, LanguageId::FR, LanguageId::ES])
            .expect("detector builds");
        assert_eq!(detector.detect("the car is blue"), Some(LanguageId::EN));
        assert_eq!(
            detector.detect("la voiture est bleue"),
            Some(LanguageId::FR)
        );
        assert_eq!(detector.detect("el coche es azul"), Some(LanguageId::ES));
    }

    #[test]
    fn unknown_language_is_none() {
        assert!(LinguaDetector::new(&["pt".parse().unwrap()]).is_none());
    }
}
