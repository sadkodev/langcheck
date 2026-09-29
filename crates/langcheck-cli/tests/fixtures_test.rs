//! Integration tests driven by JSON fixtures in `tests/fixtures/`.

use langcheck_rules::all_rules;
use langcore::{detect_language, Document, LanguageId, RuleSet};
use serde::Deserialize;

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

    let rules: RuleSet = all_rules();
    for case in fixture.cases {
        let document = Document::new(&case.input, LanguageId::En);
        let diagnostics = rules.check(&document);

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

    for case in fixture.cases {
        assert_eq!(
            detect_language(&case.input).code(),
            case.language,
            "wrong language for {:?}",
            case.input
        );
    }
}
