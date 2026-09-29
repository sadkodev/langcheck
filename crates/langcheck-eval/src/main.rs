//! `lang-check-eval` — measures how well the engine detects known errors.
//!
//! It reads a JSONL corpus (one case per line) and reports precision/recall/F1
//! per language. A detection is a *true positive* when the engine flags the
//! exact expected span with the expected replacement; per-layer TP attribution
//! shows whether the deterministic rules or the spell checker caught it.
//!
//! ```text
//! {"lang":"fr","text":"c'est tres bien","expect":[{"start":6,"end":10,"to":"très"}]}
//! {"lang":"fr","text":"c'est très bien","expect":[]}
//! ```
//!
//! Usage:
//!
//! ```bash
//! cargo run -p langcheck-eval -- --corpus tests/corpus
//! ```

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

use langcheck_langs::{all_rules, registry};
use langcore::{Diagnostic, Engine, LanguageId, RuleSet};

/// One expected error span.
#[derive(Debug, Clone, Deserialize)]
struct Expectation {
    start: usize,
    end: usize,
    /// Expected replacement (compared case-insensitively against a suggestion).
    to: String,
}

/// One corpus case.
#[derive(Debug, Clone, Deserialize)]
struct Case {
    lang: String,
    text: String,
    #[serde(default)]
    expect: Vec<Expectation>,
}

/// Engine-level counts for one language.
#[derive(Debug, Default, Clone, Copy)]
struct Counts {
    tp: usize,
    fp: usize,
    fn_: usize,
    /// True positives attributed to the deterministic rules.
    tp_rules: usize,
    /// True positives attributed to the spell checker.
    tp_spell: usize,
}

impl Counts {
    fn precision(&self) -> f64 {
        let denom = self.tp + self.fp;
        if denom == 0 {
            1.0
        } else {
            self.tp as f64 / denom as f64
        }
    }

    fn recall(&self) -> f64 {
        let denom = self.tp + self.fn_;
        if denom == 0 {
            1.0
        } else {
            self.tp as f64 / denom as f64
        }
    }

    fn f1(&self) -> f64 {
        let (p, r) = (self.precision(), self.recall());
        if p + r == 0.0 {
            0.0
        } else {
            2.0 * p * r / (p + r)
        }
    }

    fn merge(&mut self, other: Counts) {
        self.tp += other.tp;
        self.fp += other.fp;
        self.fn_ += other.fn_;
        self.tp_rules += other.tp_rules;
        self.tp_spell += other.tp_spell;
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let corpus = parse_corpus_arg(&args)?;
    let min_f1 = parse_min_f1(&args);

    let packs = registry();
    let rules: RuleSet = all_rules();

    let mut per_language: BTreeMap<String, Counts> = BTreeMap::new();
    let mut totals = Counts::default();
    let mut case_count = 0usize;

    for path in corpus_files(&corpus)? {
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        for (line_no, line) in content.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            let case: Case = serde_json::from_str(line)
                .with_context(|| format!("{}:{}: invalid JSONL", path.display(), line_no + 1))?;
            let language: LanguageId = case.lang.parse().map_err(anyhow::Error::msg)?;
            let pack = packs
                .get(language)
                .with_context(|| format!("no pack for {}", case.lang))?;

            let document = pack.document(&case.text);
            #[allow(unused_mut)]
            let mut diagnostics = rules.check(&document);

            #[cfg(feature = "hunspell")]
            {
                let dir = pack_path(&format!("lang-{}/lexicon", language.code()));
                if let Ok(Some(checker)) =
                    langcheck_spell::HunspellSpellChecker::load_from_dir(language, &dir)
                {
                    diagnostics.extend(langcheck_spell::SpellChecker::check(&checker, &document));
                }
            }

            langcheck_rules::dedup_diagnostics(&mut diagnostics);
            let counts = score_case(&diagnostics, &case.expect);
            per_language
                .entry(case.lang.clone())
                .or_default()
                .merge(counts);
            totals.merge(counts);
            case_count += 1;
        }
    }

    print_report(&per_language, &totals, case_count);
    enforce_min_f1(min_f1, &per_language, &totals)
}

/// Enforces `--min-f1`, returning an error when any language (or the micro
/// total) falls below the threshold.
fn enforce_min_f1(
    min_f1: Option<f64>,
    per_language: &BTreeMap<String, Counts>,
    totals: &Counts,
) -> Result<()> {
    let Some(threshold) = min_f1 else {
        return Ok(());
    };

    let mut failures = Vec::new();
    for (lang, counts) in per_language {
        if counts.f1() + f64::EPSILON < threshold {
            failures.push(format!("{lang}: F1={:.3}", counts.f1()));
        }
    }
    if totals.f1() + f64::EPSILON < threshold {
        failures.push(format!("TOTAL: F1={:.3}", totals.f1()));
    }

    if failures.is_empty() {
        Ok(())
    } else {
        anyhow::bail!(
            "F1 below the minimum of {threshold:.3}: {}",
            failures.join(", ")
        )
    }
}

/// Reads `--min-f1 <value>` from the arguments.
fn parse_min_f1(args: &[String]) -> Option<f64> {
    let mut iter = args.iter().skip(1);
    while let Some(arg) = iter.next() {
        if arg == "--min-f1" {
            return iter.next().and_then(|value| value.parse().ok());
        }
        if let Some(value) = arg.strip_prefix("--min-f1=") {
            return value.parse().ok();
        }
    }
    None
}

/// Resolves a `packs/...` path relative to the cwd, then to the crate.
#[allow(dead_code)]
fn pack_path(relative: &str) -> PathBuf {
    let rel = Path::new("packs").join(relative);
    if rel.is_dir() {
        return rel;
    }
    let from_manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(&rel);
    if from_manifest.is_dir() {
        return from_manifest;
    }
    rel
}

/// Scores one case: engine-level TP/FP/FN plus layer attribution.
///
/// A true positive is one *expected* error caught by at least one diagnostic;
/// diagnostics matching no expectation are false positives. This avoids
/// double-counting when both the rules and the spell checker flag the same span.
fn score_case(diagnostics: &[Diagnostic], expected: &[Expectation]) -> Counts {
    let mut counts = Counts::default();
    let mut matched = vec![false; expected.len()];

    for diagnostic in diagnostics {
        let hit = expected.iter().position(|want| {
            want.start == diagnostic.span.start
                && want.end == diagnostic.span.end
                && diagnostic
                    .suggestions
                    .iter()
                    .any(|s| s.value.eq_ignore_ascii_case(&want.to))
        });

        match hit {
            Some(index) => {
                if !matched[index] {
                    matched[index] = true;
                    counts.tp += 1;
                    match diagnostic.engine {
                        Engine::Spell => counts.tp_spell += 1,
                        _ => counts.tp_rules += 1,
                    }
                }
            }
            None => counts.fp += 1,
        }
    }

    counts.fn_ = matched.iter().filter(|hit| !**hit).count();
    counts
}

/// Reads the `--corpus <dir>` argument (defaults to `tests/corpus`).
fn parse_corpus_arg(args: &[String]) -> Result<PathBuf> {
    let mut iter = args.iter().skip(1);
    while let Some(arg) = iter.next() {
        if arg == "--corpus" {
            return Ok(PathBuf::from(
                iter.next().context("--corpus needs a directory")?,
            ));
        }
        if let Some(value) = arg.strip_prefix("--corpus=") {
            return Ok(PathBuf::from(value));
        }
    }
    Ok(PathBuf::from("tests/corpus"))
}

/// Lists `*.jsonl` files in `dir` (or returns `dir` itself if it is a file).
fn corpus_files(dir: &Path) -> Result<Vec<PathBuf>> {
    if dir.is_file() {
        return Ok(vec![dir.to_path_buf()]);
    }
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        let path = entry?.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("jsonl") {
            files.push(path);
        }
    }
    files.sort();
    if files.is_empty() {
        anyhow::bail!("no *.jsonl files found in {}", dir.display());
    }
    Ok(files)
}

fn print_report(per_language: &BTreeMap<String, Counts>, totals: &Counts, case_count: usize) {
    println!("langcheck end-to-end evaluation ({case_count} cases)\n");
    println!(
        "{:<6} {:>7} {:>4} {:>4} {:>4} {:>7} {:>10} {:>10}",
        "lang", "targets", "TP", "FP", "FN", "F1", "tp:rules", "tp:spell"
    );

    for (lang, counts) in per_language {
        println!(
            "{:<6} {:>7} {:>4} {:>4} {:>4} {:>7.3} {:>10} {:>10}",
            lang,
            counts.tp + counts.fn_,
            counts.tp,
            counts.fp,
            counts.fn_,
            counts.f1(),
            counts.tp_rules,
            counts.tp_spell,
        );
    }

    println!();
    println!(
        "TOTAL  P={:.3}  R={:.3}  F1={:.3}  (TP={} FP={} FN={})",
        totals.precision(),
        totals.recall(),
        totals.f1(),
        totals.tp,
        totals.fp,
        totals.fn_,
    );
}
