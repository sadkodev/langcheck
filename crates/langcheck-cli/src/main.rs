//! The `lang-check` command-line interface.
//!
//! ```
//! # deterministic rule engine only (default)
//! lang-check "the car blue"
//!
//! # JSON output
//! lang-check --format json "the car blue"
//!
//! # with spell checking
//! lang-check --spell "teh car"
//! ```

use std::io::Read;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};

use langcheck_rules::all_rules;
use langcheck_spell::{SpellChecker, WordListSpellChecker};
use langcore::{detect_language, Diagnostic, Document, LanguageId, RuleSet};

/// Fast, multi-language grammar & spelling checker.
#[derive(Debug, Parser)]
#[command(name = "lang-check", version, about, long_about = None)]
struct Cli {
    /// Text to check. If omitted, text is read from stdin.
    text: Option<String>,

    /// Language: `en`, `fr`, `es`. Auto-detected when omitted.
    #[arg(short, long)]
    lang: Option<String>,

    /// Output format.
    #[arg(short, long, value_enum, default_value_t = Format::Text)]
    format: Format,

    /// Enable spell checking.
    #[arg(long)]
    spell: bool,

    /// Read the word list to use for spell checking (one word per line).
    #[arg(long, value_name = "FILE")]
    wordlist: Option<String>,

    /// Exit with a non-zero code when any issue is found.
    #[arg(long)]
    fail_on_issue: bool,
}

/// Supported output formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    /// Human-readable lines.
    Text,
    /// Machine-readable JSON.
    Json,
    /// SARIF 2.1.0 (for editors and CI).
    Sarif,
}

fn main() -> ExitCode {
    match run() {
        Ok(had_issues) => {
            let fail = std::env::args().any(|a| a == "--fail-on-issue");
            if fail && had_issues {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<bool> {
    let cli = Cli::parse();

    let text = match cli.text {
        Some(text) => text,
        None => {
            let mut buffer = String::new();
            std::io::stdin()
                .read_to_string(&mut buffer)
                .context("failed to read from stdin")?;
            buffer
        }
    };

    let language = match cli.lang.as_deref() {
        Some(code) => code.parse::<LanguageId>().map_err(anyhow::Error::msg)?,
        None => detect_language(&text),
    };

    let document = Document::new(text, language);
    let rules: RuleSet = all_rules();
    let mut diagnostics = rules.check(&document);

    if cli.spell {
        let checker = match cli.wordlist.as_deref() {
            Some(path) => {
                let content =
                    std::fs::read_to_string(path).with_context(|| format!("cannot read {path}"))?;
                WordListSpellChecker::from_wordlist_str(language, &content)
            }
            None => WordListSpellChecker::builtin(language),
        };
        diagnostics.extend(checker.check(&document));
    }

    diagnostics.sort_by_key(|d| (d.span.start, d.span.end));

    match cli.format {
        Format::Text => print_text(&document, &diagnostics),
        Format::Json => println!("{}", to_json(language, &diagnostics)),
        Format::Sarif => println!("{}", to_sarif(&document.source, &diagnostics)),
    }

    Ok(!diagnostics.is_empty())
}

fn print_text(document: &Document, diagnostics: &[Diagnostic]) {
    if diagnostics.is_empty() {
        println!("No issues found.");
        return;
    }
    for diagnostic in diagnostics {
        let snippet = diagnostic.span.slice(&document.source).unwrap_or_default();
        println!(
            "{:>4}: {:<12} {:<44} [{}]",
            diagnostic.span.start, snippet, diagnostic.message, diagnostic.rule,
        );
        if let Some(suggestion) = diagnostic.suggestions.first() {
            println!("      -> {}", suggestion.value);
        }
    }
    println!("\n{} issue(s) found.", diagnostics.len());
}

fn to_json(language: LanguageId, diagnostics: &[Diagnostic]) -> String {
    let payload = serde_json::json!({
        "language": language.code(),
        "issues": diagnostics,
    });
    serde_json::to_string_pretty(&payload).expect("diagnostics are serializable")
}

fn to_sarif(source: &str, diagnostics: &[Diagnostic]) -> String {
    let results: Vec<serde_json::Value> = diagnostics
        .iter()
        .map(|diagnostic| {
            serde_json::json!({
                "ruleId": diagnostic.rule,
                "level": "warning",
                "message": { "text": diagnostic.message },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": "stdin" },
                        "region": {
                            "byteOffset": diagnostic.span.start,
                            "byteLength": diagnostic.span.len()
                        }
                    }
                }]
            })
        })
        .collect();

    let sarif = serde_json::json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "langcheck",
                    "informationUri": "https://github.com/langcheck/langcheck",
                    "version": env!("CARGO_PKG_VERSION")
                }
            },
            "artifacts": [{ "location": { "uri": "stdin" }, "contents": { "text": source } }],
            "results": results
        }]
    });
    serde_json::to_string_pretty(&sarif).expect("sarif is serializable")
}
