//! Conservative English homophone rules.
//!
//! These target a small set of high-confidence bigrams/contexts; each has a
//! negative test. Wider homophone disambiguation is left to nlprule/the AI layer.

use langcore::{Diagnostic, Document, Engine, LanguageId, LintKind, Rule, Span, Suggestion};

/// `your` + these words is almost always `you're`.
const YOUR_TO_YOURE: &[&str] = &[
    "welcome",
    "right",
    "wrong",
    "amazing",
    "beautiful",
    "correct",
    "early",
    "late",
    "kidding",
    "joking",
    "awesome",
    "great",
    "the",
    "a",
];

/// `its` + these words is almost always `it's`.
const ITS_TO_ITS: &[&str] = &[
    "time",
    "raining",
    "snowing",
    "getting",
    "going",
    "coming",
    "working",
    "happening",
    "ok",
    "okay",
    "fine",
    "true",
    "possible",
    "important",
    "obvious",
    "a",
    "the",
];

/// Flags `your` → `you're` and `its` → `it's` in known high-confidence contexts.
pub struct EnglishHomophones;

impl Rule for EnglishHomophones {
    fn id(&self) -> &str {
        "en/grammar/homophones"
    }

    fn language(&self) -> LanguageId {
        LanguageId::EN
    }

    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let words = document.word_indices();
        let mut diagnostics = Vec::new();

        for pair in words.windows(2) {
            let (left_idx, _) = pair[0];
            let (right_idx, _) = pair[1];
            let left = document.tokens[left_idx].lower();
            let right = document.tokens[right_idx].lower();

            let replacement = match left.as_str() {
                "your" if YOUR_TO_YOURE.contains(&right.as_str()) => "you're",
                "its" if ITS_TO_ITS.contains(&right.as_str()) => "it's",
                _ => continue,
            };
            diagnostics.push(
                Diagnostic::new(
                    self.id(),
                    Span::new(
                        document.tokens[left_idx].span.start,
                        document.tokens[left_idx].span.end,
                    ),
                    format!(
                        "« {} » peut être « {} » ici (homophone).",
                        document.tokens[left_idx].text, replacement
                    ),
                    LintKind::Grammar,
                    Engine::Rules,
                )
                .with_suggestion(Suggestion::replace(replacement)),
            );
        }

        diagnostics
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use langcheck_lang::LanguagePack;

    fn diags(text: &str) -> Vec<Diagnostic> {
        EnglishHomophones.check(&crate::EnglishPack::new().document(text))
    }

    #[test]
    fn flags_your_welcome() {
        let d = diags("your welcome");
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].suggestions[0].value, "you're");
    }

    #[test]
    fn flags_its_raining() {
        let d = diags("its raining");
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].suggestions[0].value, "it's");
    }

    #[test]
    fn accepts_possessive() {
        assert!(diags("your car is red").is_empty());
        assert!(diags("its tail is long").is_empty());
    }
}
