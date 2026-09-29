//! Fixture-driven tests over the shared `tests/fixtures/*.json` corpus.
//!
//! The JSON fixtures name a rule id and an expected suggestion (`null` rule
//! means "no diagnostics"). They live at the repository root so both this crate
//! and the CLI integration tests share one source of truth.

use serde::Deserialize;

use langcheck_langs::{all_rules, detector, registry};
use langcore::{Diagnostic, LanguageId};

fn fixtures_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .canonicalize()
        .expect("fixtures directory exists")
}

#[derive(Deserialize)]
struct RuleFixture {
    language: String,
    cases: Vec<RuleCase>,
}

#[derive(Deserialize)]
struct RuleCase {
    input: String,
    expect_rule: Option<String>,
    expect_suggestion: Option<String>,
}

fn check(language: LanguageId, text: &str) -> Vec<Diagnostic> {
    let packs = registry();
    let document = packs
        .get(language)
        .map(|pack| pack.document(text))
        .unwrap_or_else(|| langcore::Document::new(text, language));
    all_rules().check(&document)
}

fn run_rule_fixture(file: &str) {
    let path = fixtures_dir().join(file);
    let fixture: RuleFixture =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let language: LanguageId = fixture.language.parse().unwrap();

    for case in fixture.cases {
        let diagnostics = check(language, &case.input);
        match case.expect_rule {
            None => assert!(
                diagnostics.is_empty(),
                "{file}: expected no diagnostics for {:?}, got {diagnostics:?}",
                case.input
            ),
            Some(rule) => {
                let found = diagnostics
                    .iter()
                    .find(|d| d.rule == rule)
                    .unwrap_or_else(|| {
                        panic!("{file}: rule {rule} not found for {:?}", case.input)
                    });
                if let Some(suggestion) = case.expect_suggestion {
                    assert!(
                        found.suggestions.iter().any(|s| s.value == suggestion),
                        "{file}: suggestion {suggestion:?} not in {:?}",
                        found.suggestions
                    );
                }
            }
        }
    }
}

#[test]
fn french_rules_fixture() {
    run_rule_fixture("fr_rules.json");
}

#[test]
fn spanish_rules_fixture() {
    run_rule_fixture("es_rules.json");
}

#[test]
fn detector_fixture() {
    #[derive(Deserialize)]
    struct DetectionFixture {
        cases: Vec<DetectionCase>,
    }
    #[derive(Deserialize)]
    struct DetectionCase {
        input: String,
        language: String,
    }

    let path = fixtures_dir().join("language_detection.json");
    let fixture: DetectionFixture =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let detector = detector().expect("detection enabled");
    for case in fixture.cases {
        assert_eq!(
            detector.detect(&case.input).map(|l| l.code().to_string()),
            Some(case.language),
            "wrong language for {:?}",
            case.input
        );
    }
}
