//! Post-processing of merged diagnostics.
//!
//! Different layers (hand-written rules, nlprule, spell checking) can flag the
//! same text. [`dedup_diagnostics`] removes redundant findings so the CLI and
//! the evaluator see one diagnostic per real problem.

use langcore::{Diagnostic, Engine};

/// Heuristic priority for a diagnostic (higher wins when two overlap).
///
/// Language-specific rules are trusted over nlprule, which is trusted over the
/// generic spell checker. Typography rules rank below grammar/word-order.
fn priority(diagnostic: &Diagnostic) -> u8 {
    if diagnostic.rule.contains("/nlprule/") {
        return 30;
    }
    match diagnostic.engine {
        Engine::Spell => 10,
        Engine::Ai => 50,
        Engine::Rules => {
            let category = diagnostic
                .rule
                .split('/')
                .nth(1)
                .unwrap_or_default()
                .to_ascii_lowercase();
            match category.as_str() {
                "typography" | "punctuation" => 20,
                _ => 40,
            }
        }
    }
}

/// Removes redundant diagnostics, keeping the highest-priority one.
///
/// Two diagnostics are considered redundant when:
/// - they cover the exact same span, or
/// - one span fully contains the other **and** both are the same [`LintKind`]
///   (the narrower finding is a subset of the broader correction).
pub fn dedup_diagnostics(diagnostics: &mut Vec<Diagnostic>) {
    // Highest priority first; ties broken by span so the kept one is stable.
    diagnostics.sort_by(|a, b| {
        priority(b)
            .cmp(&priority(a))
            .then_with(|| a.span.start.cmp(&b.span.start))
            .then_with(|| a.span.end.cmp(&b.span.end))
    });

    let mut kept: Vec<Diagnostic> = Vec::with_capacity(diagnostics.len());
    for candidate in diagnostics.drain(..) {
        let redundant = kept
            .iter()
            .any(|existing| is_redundant(existing, &candidate));
        if !redundant {
            kept.push(candidate);
        }
    }

    kept.sort_by_key(|d| (d.span.start, d.span.end));
    *diagnostics = kept;
}

fn is_redundant(existing: &Diagnostic, candidate: &Diagnostic) -> bool {
    let same_span =
        existing.span.start == candidate.span.start && existing.span.end == candidate.span.end;
    if same_span {
        return true;
    }
    let candidate_contained = existing.span.start <= candidate.span.start
        && candidate.span.end <= existing.span.end
        && existing.span != candidate.span;
    candidate_contained && existing.kind == candidate.kind
}

#[cfg(test)]
mod tests {
    use super::*;
    use langcore::{LintKind, Span};

    fn diagnostic(
        rule: &str,
        engine: Engine,
        kind: LintKind,
        start: usize,
        end: usize,
    ) -> Diagnostic {
        Diagnostic::new(rule, Span::new(start, end), "msg", kind, engine)
    }

    #[test]
    fn drops_spell_duplicate_of_language_rule() {
        let mut diags = vec![
            diagnostic("fr/spelling/tres", Engine::Rules, LintKind::Spelling, 6, 10),
            diagnostic(
                "spell/unknown-word",
                Engine::Spell,
                LintKind::Spelling,
                6,
                10,
            ),
        ];
        dedup_diagnostics(&mut diags);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "fr/spelling/tres");
    }

    #[test]
    fn drops_narrower_typography_inside_nlprule() {
        let mut diags = vec![
            diagnostic(
                "es/typography/double-space",
                Engine::Rules,
                LintKind::Punctuation,
                22,
                24,
            ),
            diagnostic(
                "es/nlprule/typography/incorrect_spaces/0",
                Engine::Rules,
                LintKind::Punctuation,
                18,
                25,
            ),
        ];
        dedup_diagnostics(&mut diags);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].rule.contains("nlprule"));
    }

    #[test]
    fn keeps_distinct_diagnostics() {
        let mut diags = vec![
            diagnostic("en/word-order/x", Engine::Rules, LintKind::WordOrder, 4, 12),
            diagnostic(
                "spell/unknown-word",
                Engine::Spell,
                LintKind::Spelling,
                0,
                3,
            ),
        ];
        dedup_diagnostics(&mut diags);
        assert_eq!(diags.len(), 2);
    }
}
