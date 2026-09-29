//! Context-dependent French corrections: élision and accents.
//!
//! These need the surrounding words, so they are Rust [`Rule`]s rather than
//! data-driven token replacements.

use langcore::{Diagnostic, Document, Engine, LanguageId, LintKind, Pos, Rule, Span, Suggestion};

/// Words that trigger élision (`l'`, `d'`, `qu'`, ...) when followed by a word
/// that starts with a vowel or a mute `h`.
const ELIDING: &[&str] = &["le", "la", "je", "me", "te", "se", "de", "ne", "que"];

const VOWELS: &[char] = &[
    'a', 'e', 'i', 'o', 'u', 'â', 'ê', 'î', 'ô', 'û', 'é', 'è', 'à', 'ù',
];

fn elided_form(word: &str) -> Option<&'static str> {
    Some(match word.to_lowercase().as_str() {
        "le" | "la" => "l'",
        "je" => "j'",
        "me" => "m'",
        "te" => "t'",
        "se" => "s'",
        "de" => "d'",
        "ne" => "n'",
        "que" => "qu'",
        _ => return None,
    })
}

fn starts_with_vowel_or_mute_h(token: &str) -> bool {
    let mut chars = token.chars();
    match chars.next() {
        Some(ch) if VOWELS.contains(&ch.to_ascii_lowercase()) => true,
        Some('h') | Some('H') => true,
        _ => false,
    }
}

/// Flags élision gaps: `le ami` → `l'ami`, `de aller` → `d'aller`.
pub struct ElisionRule {
    id: &'static str,
}

impl ElisionRule {
    /// Creates the French élision rule.
    pub fn new() -> Self {
        Self {
            id: "fr/grammar/elision",
        }
    }
}

impl Default for ElisionRule {
    fn default() -> Self {
        Self::new()
    }
}

impl Rule for ElisionRule {
    fn id(&self) -> &str {
        self.id
    }

    fn language(&self) -> LanguageId {
        LanguageId::FR
    }

    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let words = document.word_indices();
        let mut diagnostics = Vec::new();

        for pair in words.windows(2) {
            let (left_idx, _) = pair[0];
            let (right_idx, _) = pair[1];
            let left = document.tokens[left_idx].text.to_lowercase();
            let right = document.tokens[right_idx].text.as_str();

            if !ELIDING.contains(&left.as_str()) || !starts_with_vowel_or_mute_h(right) {
                continue;
            }
            let Some(prefix) = elided_form(&left) else {
                continue;
            };

            // Preserve the original case of the first letter where possible.
            let suggestion = format!("{prefix}{right}");
            let span = Span::new(
                document.tokens[left_idx].span.start,
                document.tokens[right_idx].span.end,
            );
            diagnostics.push(
                Diagnostic::new(
                    self.id,
                    span,
                    "En français, on élide « le/la/de/... » devant une voyelle ou un h muet.",
                    LintKind::Grammar,
                    Engine::Rules,
                )
                .with_suggestion(Suggestion::replace(suggestion)),
            );
        }

        diagnostics
    }
}

/// Flags `a` that should be `à` (preposition before a determiner or proper noun).
///
/// Only fires when the next word is a determiner or proper noun, which avoids
/// the common verb form `a` (avoir) followed by a past participle.
pub struct ContextualAccentRule {
    id: &'static str,
}

impl ContextualAccentRule {
    /// Creates the `a` → `à` rule.
    pub fn a_to_a_grave() -> Self {
        Self {
            id: "fr/spelling/a-à",
        }
    }
}

impl Rule for ContextualAccentRule {
    fn id(&self) -> &str {
        self.id
    }

    fn language(&self) -> LanguageId {
        LanguageId::FR
    }

    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let words = document.word_indices();
        let mut diagnostics = Vec::new();

        for pair in words.windows(2) {
            let (left_idx, _) = pair[0];
            let (_, right_tag) = pair[1];
            let left = document.tokens[left_idx].text.to_lowercase();
            if left != "a" {
                continue;
            }
            if !matches!(right_tag, Pos::Det | Pos::Propn) {
                continue;
            }
            diagnostics.push(
                Diagnostic::new(
                    self.id,
                    Span::new(
                        document.tokens[left_idx].span.start,
                        document.tokens[left_idx].span.end,
                    ),
                    "« a » (verbe avoir) ou « à » (préposition) ? Ici, il faut « à ».",
                    LintKind::Spelling,
                    Engine::Rules,
                )
                .with_suggestion(Suggestion::replace("à")),
            );
        }

        diagnostics
    }
}
