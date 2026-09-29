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
//!
//! # interactive mode (history in memory)
//! lang-check -i
//! ```

use std::collections::BTreeMap;
use std::io::Read;
use std::process::ExitCode;

use anyhow::{bail, Context, Result};
use clap::{Parser, ValueEnum};

use langcheck_lang::PackRegistry;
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

    /// Start an interactive session (read lines until `:quit` / Ctrl-D).
    #[arg(short = 'i', long)]
    interactive: bool,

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

/// The result of checking a piece of text.
struct CheckOutcome {
    language: LanguageId,
    /// Whether the auto-detected language was low-confidence.
    uncertain: bool,
    document: Document,
    diagnostics: Vec<Diagnostic>,
}

/// Confidence below which the auto-detected language is flagged as uncertain.
const UNCERTAIN_THRESHOLD: f64 = 0.35;

/// Long-lived state shared by one-shot and interactive modes.
struct Session {
    packs: PackRegistry,
    rules: RuleSet,
    format: Format,
    spell: bool,
    wordlist: Option<String>,
    lang_override: Option<LanguageId>,
    #[cfg(feature = "nlprule")]
    nlprule: bool,
    #[cfg(feature = "nlprule")]
    assets: Option<String>,
    #[cfg(feature = "hunspell")]
    hunspell_cache: BTreeMap<String, std::sync::Arc<langcheck_spell::HunspellSpellChecker>>,
    #[cfg(feature = "nlprule")]
    nlprule_cache: BTreeMap<String, std::sync::Arc<langcheck_nlprule::NlpruleRule>>,
    /// Warnings already emitted (e.g. missing dictionary), to avoid repeats.
    warned: BTreeMap<String, ()>,
}

impl Session {
    fn new(cli: &Cli, lang_override: Option<LanguageId>) -> Self {
        Self {
            packs: registry(),
            rules: all_rules(),
            format: cli.format,
            spell: cli.spell,
            wordlist: cli.wordlist.clone(),
            lang_override,
            #[cfg(feature = "nlprule")]
            nlprule: cli.nlprule,
            #[cfg(feature = "nlprule")]
            assets: cli.assets.clone(),
            #[cfg(feature = "hunspell")]
            hunspell_cache: BTreeMap::new(),
            #[cfg(feature = "nlprule")]
            nlprule_cache: BTreeMap::new(),
            warned: BTreeMap::new(),
        }
    }

    /// Parses `--lang`; an invalid code is an error.
    fn parse_lang(cli: &Cli) -> Result<Option<LanguageId>> {
        match cli.lang.as_deref() {
            Some(code) => Ok(Some(
                code.parse::<LanguageId>().map_err(anyhow::Error::msg)?,
            )),
            None => Ok(None),
        }
    }

    /// Checks `text`, resolving the language (override or detection).
    fn check_text(&mut self, text: &str) -> Result<CheckOutcome> {
        let mut uncertain = false;
        let language = match self.lang_override {
            Some(language) => language,
            None => match detector().and_then(|detector| detector.detect_with_confidence(text)) {
                Some((language, confidence)) => {
                    uncertain = confidence < UNCERTAIN_THRESHOLD;
                    language
                }
                None => LanguageId::EN,
            },
        };

        let document = match self.packs.get(language) {
            Some(pack) => pack.document(text),
            None => {
                bail!(
                    "no language pack for '{language}'. Supported: {}",
                    supported_languages(&self.packs)
                );
            }
        };

        let mut diagnostics = self.rules.check(&document);

        #[cfg(feature = "nlprule")]
        if self.nlprule {
            if let Some(rule) = self.nlprule_rule(language) {
                let mut set = RuleSet::new();
                set.push_shared(rule);
                diagnostics.extend(set.check(&document));
            }
        }

        if self.spell {
            self.apply_spell(&document, &mut diagnostics)?;
        }

        langcheck_rules::dedup_diagnostics(&mut diagnostics);
        diagnostics.sort_by_key(|d| (d.span.start, d.span.end));
        Ok(CheckOutcome {
            language,
            uncertain,
            document,
            diagnostics,
        })
    }

    /// Runs the configured spell checker, caching Hunspell dictionaries.
    fn apply_spell(
        &mut self,
        document: &Document,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<()> {
        if let Some(path) = self.wordlist.clone() {
            let content =
                std::fs::read_to_string(&path).with_context(|| format!("cannot read {path}"))?;
            let checker = WordListSpellChecker::from_wordlist_str(document.language, &content);
            diagnostics.extend(checker.check(document));
            return Ok(());
        }

        #[cfg(feature = "hunspell")]
        {
            if let Some(checker) = self.hunspell_checker(document.language) {
                diagnostics.extend(checker.check(document));
                return Ok(());
            }

            let key = format!("spell:{}", document.language.code());
            if self.warned.insert(key, ()).is_none() {
                eprintln!(
                    "warning: no Hunspell dictionary for '{}' under packs/lang-{}/lexicon; \
                     run `scripts/fetch-assets.sh`. Continuing without spell checking.",
                    document.language,
                    document.language.code()
                );
            }
            Ok(())
        }

        #[cfg(not(feature = "hunspell"))]
        {
            let _ = document;
            let key = "spell:feature".to_string();
            if self.warned.insert(key, ()).is_none() {
                eprintln!(
                    "warning: spell checking requires the `hunspell` feature; \
                     rebuild with `--features hunspell`. Continuing without spell checking."
                );
            }
            Ok(())
        }
    }

    /// Returns the cached Hunspell checker for `language`, if available.
    #[cfg(feature = "hunspell")]
    fn hunspell_checker(
        &mut self,
        language: LanguageId,
    ) -> Option<std::sync::Arc<langcheck_spell::HunspellSpellChecker>> {
        let key = language.code().to_string();
        if let Some(checker) = self.hunspell_cache.get(&key) {
            return Some(checker.clone());
        }
        let dir = resolve_pack_path(
            &std::path::Path::new("packs")
                .join(format!("lang-{}", language.code()))
                .join("lexicon"),
        );
        match langcheck_spell::HunspellSpellChecker::load_from_dir(language, &dir) {
            Ok(Some(checker)) => {
                let checker = std::sync::Arc::new(checker);
                self.hunspell_cache.insert(key, checker.clone());
                Some(checker)
            }
            Ok(None) => None,
            Err(error) => {
                eprintln!("warning: {error}");
                None
            }
        }
    }

    /// Returns the cached nlprule rule for `language`, if available.
    #[cfg(feature = "nlprule")]
    fn nlprule_rule(
        &mut self,
        language: LanguageId,
    ) -> Option<std::sync::Arc<langcheck_nlprule::NlpruleRule>> {
        let key = language.code().to_string();
        if let Some(rule) = self.nlprule_cache.get(&key) {
            return Some(rule.clone());
        }
        // nlprule ships no rules for some languages (e.g. French): skip quietly.
        if !langcheck_nlprule::supports(language) {
            return None;
        }
        let dir = self
            .assets
            .clone()
            .unwrap_or_else(|| default_assets_dir(language));
        match langcheck_nlprule::NlpruleRule::load(language, &dir) {
            Ok(rule) => {
                let rule = std::sync::Arc::new(rule);
                self.nlprule_cache.insert(key, rule.clone());
                Some(rule)
            }
            Err(error) => {
                if self.warned.insert(format!("nlprule:{key}"), ()).is_none() {
                    eprintln!(
                        "warning: nlprule unavailable for '{}': {error}. \
                         Continuing without it.",
                        language
                    );
                }
                None
            }
        }
    }

    /// Renders an outcome according to the configured format.
    fn render(&self, outcome: &CheckOutcome) {
        match self.format {
            Format::Text => print_text(outcome),
            Format::Json => println!(
                "{}",
                to_json(outcome.language, outcome.uncertain, &outcome.diagnostics)
            ),
            Format::Sarif => println!(
                "{}",
                to_sarif(&outcome.document.source, &outcome.diagnostics)
            ),
        }
    }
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
    let lang = Session::parse_lang(&cli)?;
    let interactive = cli.interactive;

    if interactive {
        if cli.text.is_some() {
            eprintln!("warning: ignoring positional text in interactive mode");
        }
        cli.text = None;
        let mut session = Session::new(&cli, lang);
        run_repl(&mut session)?;
        return Ok(false);
    }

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

    let mut session = Session::new(&cli, lang);
    let outcome = session.check_text(&text)?;
    session.render(&outcome);
    Ok(!outcome.diagnostics.is_empty())
}

/// The interactive read-eval-print loop.
fn run_repl(session: &mut Session) -> Result<()> {
    use rustyline::error::ReadlineError;

    let mut editor =
        rustyline::DefaultEditor::new().context("failed to start interactive editor")?;
    let languages = supported_languages(&session.packs);
    println!("lang-check interactive — languages: {languages}; type :help for commands.");
    println!("{}", backend_status(session));

    loop {
        match editor.readline("lang-check> ") {
            Ok(line) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let _ = editor.add_history_entry(trimmed);

                if let Some(command) = trimmed.strip_prefix(':') {
                    if handle_command(session, command) {
                        break;
                    }
                    continue;
                }

                match session.check_text(trimmed) {
                    Ok(outcome) => session.render(&outcome),
                    Err(error) => eprintln!("error: {error:#}"),
                }
            }
            Err(ReadlineError::Interrupted) => continue,
            Err(ReadlineError::Eof) => break,
            Err(error) => {
                eprintln!("input error: {error}");
                break;
            }
        }
    }
    Ok(())
}

/// Handles a `:command`. Returns `true` when the REPL should exit.
fn handle_command(session: &mut Session, command: &str) -> bool {
    let mut parts = command.split_whitespace();
    let name = parts.next().unwrap_or_default();
    let argument = parts.next();

    match name {
        "quit" | "q" | "exit" => return true,
        "help" | "h" => print_help(),
        "lang" | "l" => match argument {
            Some("auto") => {
                session.lang_override = None;
                println!("language: auto-detect");
            }
            Some(code) => match code.parse::<LanguageId>() {
                Ok(language) if session.packs.contains(language) => {
                    session.lang_override = Some(language);
                    println!("language set to {} (auto-detect off)", language.code());
                }
                Ok(_) => println!("no pack for '{}'", code),
                Err(error) => println!("{error}"),
            },
            None => match session.lang_override {
                Some(language) => println!("language: {}", language.code()),
                None => println!("language: auto-detect"),
            },
        },
        "spell" | "s" => set_spell(session, argument),
        "nlprule" | "n" => set_nlprule(session, argument),
        "status" => println!("{}", backend_status(session)),
        other => println!("unknown command: :{other} (try :help)"),
    }
    false
}

#[cfg(feature = "nlprule")]
fn set_nlprule(session: &mut Session, argument: Option<&str>) {
    match argument {
        Some("on") => {
            session.nlprule = true;
            println!("nlprule: on");
        }
        Some("off") => {
            session.nlprule = false;
            println!("nlprule: off");
        }
        _ => println!("nlprule: {}", on_off(session.nlprule)),
    }
}

#[cfg(not(feature = "nlprule"))]
fn set_nlprule(_session: &mut Session, _argument: Option<&str>) {
    println!("nlprule is not compiled in (build with --features nlprule)");
}

/// Toggles spell checking, warning when the backend is not compiled in.
fn set_spell(session: &mut Session, argument: Option<&str>) {
    match argument {
        Some("on") => {
            session.spell = true;
            if !cfg!(feature = "hunspell") && session.wordlist.is_none() {
                println!(
                    "spell checking: on (note: this build lacks the `hunspell` feature; \
                     rebuild with --features hunspell)"
                );
            } else {
                println!("spell checking: on");
            }
        }
        Some("off") => {
            session.spell = false;
            println!("spell checking: off");
        }
        _ => println!("spell checking: {}", on_off(session.spell)),
    }
}

/// One-line summary of the active backends and compiled-in features.
fn backend_status(session: &Session) -> String {
    let spell = if session.spell {
        if session.wordlist.is_some() {
            "on (wordlist)"
        } else if cfg!(feature = "hunspell") {
            "on"
        } else {
            "on (unavailable: no hunspell feature)"
        }
    } else {
        "off"
    };

    #[cfg(feature = "nlprule")]
    let nlprule = if session.nlprule {
        "on (en, es)"
    } else {
        "off"
    };
    #[cfg(not(feature = "nlprule"))]
    let nlprule = "off (not compiled)";

    format!(
        "backends: rules=on spell={spell} nlprule={nlprule}\n\
         features: hunspell={} nlprule={} (nlprule covers en, es; fr unsupported)",
        cfg!(feature = "hunspell"),
        cfg!(feature = "nlprule"),
    )
}

fn print_help() {
    println!(
        "commands:\n\
         \x20 :help              show this help\n\
         \x20 :status            show active backends and features\n\
         \x20 :lang <code>       fix the language (en, fr, es, ...)\n\
         \x20 :lang auto         detect the language per line\n\
         \x20 :spell on|off      toggle spell checking\n\
         \x20 :nlprule on|off    toggle nlprule (if compiled in)\n\
         \x20 :quit              exit (also Ctrl-D)\n\
         Any other line is checked and its diagnostics printed."
    );
}

fn on_off(enabled: bool) -> &'static str {
    if enabled {
        "on"
    } else {
        "off"
    }
}

/// Comma-separated list of registered language codes.
fn supported_languages(packs: &PackRegistry) -> String {
    packs
        .packs()
        .iter()
        .map(|pack| pack.id().code().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn print_text(outcome: &CheckOutcome) {
    let document = &outcome.document;
    let diagnostics = &outcome.diagnostics;
    if outcome.uncertain {
        println!(
            "# language: {} (uncertain; use --lang to override)",
            document.language
        );
    } else {
        println!("# language: {}", document.language);
    }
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
            println!("      -> {}", display_suggestion(&suggestion.value));
        }
    }
    println!("\n{} issue(s) found.", diagnostics.len());
}

/// Renders a suggestion, making whitespace-only values visible.
fn display_suggestion(value: &str) -> String {
    if value.is_empty() {
        return "(delete)".to_string();
    }
    if value.chars().all(char::is_whitespace) {
        return format!("\"{value}\"");
    }
    value.to_string()
}

fn to_json(language: LanguageId, uncertain: bool, diagnostics: &[Diagnostic]) -> String {
    let payload = serde_json::json!({
        "language": language.code(),
        "uncertain": uncertain,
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
