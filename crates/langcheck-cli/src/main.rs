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

use anyhow::{bail, Context, Result};
use clap::{Parser, ValueEnum};

use langcheck_langs::{all_rules, detector, registry};
use langcheck_spell::{SpellChecker, WordListSpellChecker};
use langcore::{Diagnostic, Document, LanguageId, RuleSet};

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

    /// Enable the optional nlprule (LanguageTool) grammar backend.
    #[cfg(feature = "nlprule")]
    #[arg(long)]
    nlprule: bool,

    /// Directory holding the nlprule `<lang>_{tokenizer,rules}.bin` assets.
    ///
    /// Defaults to `packs/lang-<code>/nlprule` next to the checkout.
    #[cfg(feature = "nlprule")]
    #[arg(long, value_name = "DIR")]
    assets: Option<String>,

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

/// Resolves a `packs/...` path: first relative to the working directory, then
/// relative to the crate at build time (convenient during development).
#[cfg_attr(not(any(feature = "hunspell", feature = "nlprule")), allow(dead_code))]
fn resolve_pack_path(relative: &std::path::Path) -> std::path::PathBuf {
    if relative.is_dir() {
        return relative.to_path_buf();
    }
    let from_manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../")
        .join(relative);
    if from_manifest.is_dir() {
        return from_manifest;
    }
    relative.to_path_buf()
}

/// Locates the default nlprule asset directory.
///
/// Order: `LANGCHECK_ASSETS_DIR` (if set), then `packs/lang-<code>/nlprule`.
#[cfg(feature = "nlprule")]
fn default_assets_dir(language: LanguageId) -> String {
    if let Some(dir) = std::env::var_os("LANGCHECK_ASSETS_DIR") {
        let dir = std::path::PathBuf::from(dir);
        if dir.is_dir() {
            return dir.to_string_lossy().into_owned();
        }
    }
    resolve_pack_path(
        &std::path::Path::new("packs")
            .join(format!("lang-{}", language.code()))
            .join("nlprule"),
    )
    .to_string_lossy()
    .into_owned()
}

fn main() -> ExitCode {
    let fail_on_issue = std::env::args().any(|arg| arg == "--fail-on-issue");
    match run() {
        Ok(had_issues) => {
            if fail_on_issue && had_issues {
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
    let mut cli = Cli::parse();

    let text = match cli.text.take() {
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
        None => detector()
            .and_then(|detector| detector.detect(&text))
            .unwrap_or(LanguageId::EN),
    };

    let packs = registry();
    let document = match packs.get(language) {
        Some(pack) => pack.document(&text),
        None => {
            bail!(
                "no language pack for '{language}'. Supported: {}",
                supported_languages(&packs)
            );
        }
    };
    let rules: RuleSet = all_rules();
    let mut diagnostics = rules.check(&document);

    #[cfg(feature = "nlprule")]
    if cli.nlprule {
        let dir = cli
            .assets
            .clone()
            .unwrap_or_else(|| default_assets_dir(language));
        match langcheck_nlprule::NlpruleRule::load(language, &dir) {
            Ok(rule) => {
                let mut set = RuleSet::new();
                set.push_boxed(Box::new(rule));
                diagnostics.extend(set.check(&document));
            }
            Err(error) => {
                eprintln!("warning: nlprule disabled: {error}");
            }
        }
    }

    if cli.spell {
        #[allow(unused_mut)]
        let mut used_hunspell = false;

        #[cfg(feature = "hunspell")]
        {
            if cli.wordlist.is_none() {
                let dir = resolve_pack_path(
                    &std::path::Path::new("packs")
                        .join(format!("lang-{}", language.code()))
                        .join("lexicon"),
                );
                if let Ok(Some(checker)) =
                    langcheck_spell::HunspellSpellChecker::load_from_dir(language, &dir)
                {
                    diagnostics.extend(checker.check(&document));
                    used_hunspell = true;
                }
            }
        }

        if !used_hunspell && cli.wordlist.is_none() {
            bail!(
                "no Hunspell dictionary for '{language}' under packs/lang-{}/lexicon. \
                 Run `scripts/fetch-assets.sh` or pass --wordlist FILE.",
                language.code()
            );
        }

        if !used_hunspell {
            let path = cli
                .wordlist
                .as_deref()
                .expect("guarded above: wordlist is Some here");
            let content =
                std::fs::read_to_string(path).with_context(|| format!("cannot read {path}"))?;
            let checker = WordListSpellChecker::from_wordlist_str(language, &content);
            diagnostics.extend(checker.check(&document));
        }
    }

    finish(&cli, &document, language, diagnostics)
}

/// Comma-separated list of registered language codes.
fn supported_languages(packs: &langcheck_lang::PackRegistry) -> String {
    packs
        .packs()
        .iter()
        .map(|pack| pack.id().code().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Sorts, prints and returns whether any issue was found.
fn finish(
    cli: &Cli,
    document: &Document,
    language: LanguageId,
    mut diagnostics: Vec<Diagnostic>,
) -> Result<bool> {
    diagnostics.sort_by_key(|d| (d.span.start, d.span.end));

    match cli.format {
        Format::Text => print_text(document, &diagnostics),
        Format::Json => println!("{}", to_json(language, &diagnostics)),
        Format::Sarif => println!("{}", to_sarif(&document.source, &diagnostics)),
    }

    Ok(!diagnostics.is_empty())
}

fn print_text(document: &Document, diagnostics: &[Diagnostic]) {
    println!("# language: {}", document.language);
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
    let rules = sarif_rules(diagnostics);
    let results: Vec<serde_json::Value> = diagnostics
        .iter()
        .map(|diagnostic| {
            let start = line_column(source, diagnostic.span.start);
            let end = line_column(source, diagnostic.span.end);
            let end_column = if end.0 == start.0 && end.1 == start.1 {
                end.1 + 1
            } else {
                end.1
            };
            let mut region = serde_json::json!({
                "startLine": start.0,
                "startColumn": start.1,
                "endLine": end.0,
                "endColumn": end_column,
            });
            // Byte offsets are allowed alongside the required line/column pair.
            region["byteOffset"] = serde_json::json!(diagnostic.span.start);
            region["byteLength"] = serde_json::json!(diagnostic.span.len());

            serde_json::json!({
                "ruleId": diagnostic.rule,
                "ruleIndex": rules
                    .iter()
                    .position(|r| r["id"] == serde_json::json!(diagnostic.rule))
                    .unwrap_or(0),
                "level": "warning",
                "message": { "text": diagnostic.message },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": "stdin" },
                        "region": region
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
                    "version": env!("CARGO_PKG_VERSION"),
                    "rules": rules
                }
            },
            "artifacts": [{ "location": { "uri": "stdin" }, "contents": { "text": source } }],
            "results": results
        }]
    });
    serde_json::to_string_pretty(&sarif).expect("sarif is serializable")
}

/// Builds the deduplicated SARIF `tool.driver.rules` descriptor list.
fn sarif_rules(diagnostics: &[Diagnostic]) -> Vec<serde_json::Value> {
    let mut seen = std::collections::BTreeSet::new();
    let mut rules = Vec::new();
    for diagnostic in diagnostics {
        if seen.insert(diagnostic.rule.clone()) {
            rules.push(serde_json::json!({
                "id": diagnostic.rule,
                "shortDescription": { "text": diagnostic.message },
            }));
        }
    }
    rules
}

/// Converts a byte offset into a 1-based `(line, column)` pair.
///
/// The column counts Unicode scalar values (SARIF's default), not bytes.
fn line_column(source: &str, byte_offset: usize) -> (usize, usize) {
    let clamped = byte_offset.min(source.len());
    let mut line = 1usize;
    let mut column = 1usize;
    for (index, ch) in source.char_indices() {
        if index >= clamped {
            break;
        }
        if ch == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}
