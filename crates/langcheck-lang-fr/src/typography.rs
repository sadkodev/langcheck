//! French typography: spacing before `; : ! ?` and inside guillemets.
//!
//! French requires a (narrow no-break) space before `;`, `:`, `!`, `?` and `»`,
//! and after `«`. The data-driven DSL cannot express *inserting* a space with
//! context, so this is a Rust rule.

use langcore::{Diagnostic, Document, Engine, LanguageId, LintKind, Rule, Span, Suggestion};

/// Narrow no-break space (U+202F), the typographically correct French spacing.
pub const NNBSP: char = '\u{202F}';

const PUNCTUATION: &[char] = &[';', ':', '!', '?'];

/// Flags missing or wrong spacing around French high punctuation and guillemets.
pub struct FrenchTypographyRule;

impl Rule for FrenchTypographyRule {
    fn id(&self) -> &str {
        "fr/typography/space-before-punctuation"
    }

    fn language(&self) -> LanguageId {
        LanguageId::FR
    }

    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let source = &document.source;
        let mut diagnostics = Vec::new();

        for (offset, ch) in source.char_indices() {
            // Space before ; : ! ?
            if PUNCTUATION.contains(&ch) {
                if let Some(previous) = source[..offset].chars().next_back() {
                    if previous == ' ' {
                        let start = offset - previous.len_utf8();
                        diagnostics.push(
                            Diagnostic::new(
                                self.id(),
                                Span::new(start, offset),
                                "En français, on met une espace (insécable) avant « ; : ! ? ».",
                                LintKind::Punctuation,
                                Engine::Rules,
                            )
                            .with_suggestion(Suggestion::replace(NNBSP.to_string())),
                        );
                    } else if previous != NNBSP {
                        // No space at all: insert one (zero-width span at offset).
                        diagnostics.push(
                            Diagnostic::new(
                                self.id(),
                                Span::new(offset, offset),
                                "En français, il faut une espace avant « ; : ! ? ».",
                                LintKind::Punctuation,
                                Engine::Rules,
                            )
                            .with_suggestion(Suggestion::replace(NNBSP.to_string())),
                        );
                    }
                }
            }

            // Space after «
            if ch == '«' {
                ensure_space_after(source, offset + ch.len_utf8(), &mut diagnostics, self.id());
            }
            // Space before »
            if ch == '»' {
                if let Some(previous) = source[..offset].chars().next_back() {
                    if previous != ' ' && previous != NNBSP {
                        diagnostics.push(
                            Diagnostic::new(
                                self.id(),
                                Span::new(offset, offset),
                                "En français, il faut une espace avant « » ».",
                                LintKind::Punctuation,
                                Engine::Rules,
                            )
                            .with_suggestion(Suggestion::replace(NNBSP.to_string())),
                        );
                    }
                }
            }
        }

        diagnostics
    }
}

fn ensure_space_after(source: &str, offset: usize, diagnostics: &mut Vec<Diagnostic>, rule: &str) {
    let next = source[offset..].chars().next();
    match next {
        Some(' ') | Some(NNBSP) | None => {}
        Some(_) => diagnostics.push(
            Diagnostic::new(
                rule,
                Span::new(offset, offset),
                "En français, il faut une espace après « « ».",
                LintKind::Punctuation,
                Engine::Rules,
            )
            .with_suggestion(Suggestion::replace(NNBSP.to_string())),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use langcheck_lang::LanguagePack;

    fn diags(text: &str) -> Vec<Diagnostic> {
        FrenchTypographyRule.check(&crate::FrenchPack::new().document(text))
    }

    #[test]
    fn flags_missing_space_before_bang() {
        let diagnostics = diags("Bonjour!");
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].suggestions[0].value, NNBSP.to_string());
    }

    #[test]
    fn flags_plain_space_before_question() {
        let diagnostics = diags("Ça va ?");
        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn accepts_nnbsp() {
        assert!(diags(&format!("Bonjour{NNBSP}!")).is_empty());
    }

    #[test]
    fn flags_guillemets() {
        assert!(!diags("«bonjour »").is_empty());
    }
}
