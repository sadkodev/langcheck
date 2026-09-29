//! Validates the CLI's JSON and SARIF output against the vendored schemas.

use std::process::Command;

use serde_json::Value;

fn schemas_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../schemas")
        .canonicalize()
        .expect("schemas directory exists")
}

fn run(args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_lang-check"))
        .args(args)
        .output()
        .expect("lang-check runs");
    assert!(
        output.status.success(),
        "lang-check failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("output is valid JSON")
}

#[test]
fn json_matches_diagnostic_schema() {
    let schema: Value = serde_json::from_str(
        &std::fs::read_to_string(schemas_dir().join("diagnostic.schema.json")).unwrap(),
    )
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();

    let instance = run(&["--format", "json", "the car blue"]);
    let errors: Vec<String> = validator
        .iter_errors(&instance)
        .map(|error| error.to_string())
        .collect();
    assert!(errors.is_empty(), "diagnostic schema errors: {errors:?}");
}

#[test]
fn sarif_matches_sarif_schema() {
    let schema: Value = serde_json::from_str(
        &std::fs::read_to_string(schemas_dir().join("sarif-2.1.0.json")).unwrap(),
    )
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();

    let instance = run(&["--format", "sarif", "the car blue"]);
    let errors: Vec<String> = validator
        .iter_errors(&instance)
        .map(|error| error.to_string())
        .collect();
    assert!(errors.is_empty(), "SARIF schema errors: {errors:?}");

    // Spot-check the region we added.
    let result = &instance["runs"][0]["results"][0];
    let region = &result["locations"][0]["physicalLocation"]["region"];
    assert_eq!(region["startLine"], 1);
    assert_eq!(region["startColumn"], 5);
}
