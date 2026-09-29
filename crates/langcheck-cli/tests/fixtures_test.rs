//! Integration tests driven by JSON fixtures in `tests/fixtures/`.

use langcheck_langs::{all_rules, detector, registry};
use langcore::{Document, LanguageId};
use serde::Deserialize;

fn check(language: LanguageId, text: &str) -> Vec<langcore::Diagnostic> {
    let packs = registry();
    let document = packs
        .get(language)
        .map(|pack| pack.document(text))
        .unwrap_or_else(|| Document::new(text, language));
    all_rules().check(&document)
}

fn fixtures_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .canonicalize()
        .expect("fixtures directory exists")
}

#[derive(Deserialize)]
struct WordOrderFixture {
    language: String,
    cases: Vec<WordOrderCase>,
}

#[derive(Deserialize)]
struct WordOrderCase {
    input: String,
    expect_rule: Option<String>,
    expect_suggestion: Option<String>,
    expect_replacement: Option<String>,
}

#[test]
fn word_order_fixtures() {
    let path = fixtures_dir().join("en_word_order.json");
    let fixture: WordOrderFixture =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(fixture.language, "en");

    for case in fixture.cases {
        let diagnostics = check(LanguageId::EN, &case.input);

        match case.expect_rule {
            None => assert!(
                diagnostics.is_empty(),
                "expected no diagnostics for {:?}, got {:?}",
                case.input,
                diagnostics
            ),
            Some(rule) => {
                let found = diagnostics
                    .iter()
                    .find(|d| d.rule == rule)
                    .unwrap_or_else(|| panic!("rule {rule} not found for {:?}", case.input));
                if let Some(suggestion) = case.expect_suggestion {
                    assert!(
                        found.suggestions.iter().any(|s| s.value == suggestion),
                        "suggestion {suggestion:?} not in {:?}",
                        found.suggestions
                    );
                }
                if let Some(replacement) = case.expect_replacement {
                    assert_eq!(found.replacement.as_deref(), Some(replacement.as_str()));
                }
            }
        }
    }
}

#[derive(Deserialize)]
struct DetectionFixture {
    cases: Vec<DetectionCase>,
}

#[derive(Deserialize)]
struct DetectionCase {
    input: String,
    language: String,
}

#[test]
fn language_detection_fixtures() {
    let path = fixtures_dir().join("language_detection.json");
    let fixture: DetectionFixture =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();

    let detector = detector().expect("detection feature is enabled");
    for case in fixture.cases {
        let detected = detector.detect(&case.input);
        assert_eq!(
            detected.map(|language| language.code().to_string()),
            Some(case.language.clone()),
            "wrong language for {:?}",
            case.input
        );
    }
}

#[derive(Deserialize)]
struct InterferenceFixture {
    cases: Vec<InterferenceCase>,
}

#[derive(Deserialize)]
struct InterferenceCase {
    target_language: String,
    #[allow(dead_code)]
    transfer_from: String,
    input: String,
    expect_rule: Option<String>,
    expect_suggestion: Option<String>,
    expect_replacement: Option<String>,
}

#[test]
fn l1_interference_fixtures() {
    let path = fixtures_dir().join("l1_interference.json");
    let fixture: InterferenceFixture =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();

    for case in fixture.cases {
        let language: LanguageId = case
            .target_language
            .parse()
            .expect("fixture declares a supported language");
        let diagnostics = check(language, &case.input);

        match case.expect_rule {
            None => assert!(
                diagnostics.is_empty(),
                "expected no diagnostics for {:?}, got {:?}",
                case.input,
                diagnostics
            ),
            Some(rule) => {
                let found = diagnostics
                    .iter()
                    .find(|d| d.rule == rule)
                    .unwrap_or_else(|| panic!("rule {rule} not found for {:?}", case.input));
                if let Some(suggestion) = case.expect_suggestion {
                    assert!(
                        found.suggestions.iter().any(|s| s.value == suggestion),
                        "suggestion {suggestion:?} not in {:?}",
                        found.suggestions
                    );
                }
                if let Some(replacement) = case.expect_replacement {
                    assert_eq!(found.replacement.as_deref(), Some(replacement.as_str()));
                }
            }
        }
    }
}
