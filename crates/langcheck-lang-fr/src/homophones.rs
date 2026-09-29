//! Context-dependent French homophone rules.
//!
//! These need surrounding context, so they are Rust [`Rule`]s. They are
//! intentionally **conservative** — each fires only in a high-confidence
//! configuration backed by a negative test — to keep precision high. Context is
//! taken from closed-class words and curated lexicons (not the coarse tagger).

use langcore::{Diagnostic, Document, Engine, LanguageId, LintKind, Rule, Span, Suggestion};

/// Subject pronouns after which `et` is almost certainly the verb `est`.
const SUBJECT_PRONOUNS: &[&str] = &[
    "je", "j'", "tu", "il", "elle", "on", "ce", "c'", "ça", "cela",
];

/// Adjectives that make `ses` read as `c'est`.
const CEST_ADJECTIVES: &[&str] = &[
    "bon",
    "bien",
    "vrai",
    "faux",
    "sûr",
    "sur",
    "trop",
    "beau",
    "clair",
    "fin",
    "prêt",
    "gentil",
    "dommage",
    "possible",
    "important",
    "difficile",
    "facile",
    "normal",
];

/// Participles/adjectives plural that make `son` read as `sont`.
const SONT_PARTICIPLES: &[&str] = &[
    "partis", "allés", "venus", "tombés", "arrivés", "grands", "petits", "beaux", "bien",
    "nombreux", "prêts", "morts", "nés",
];

fn push(diagnostic: Diagnostic, diagnostics: &mut Vec<Diagnostic>) {
    diagnostics.push(diagnostic);
}

fn word_diagnostic(
    rule: &str,
    index: usize,
    document: &Document,
    message: &str,
    to: &str,
) -> Diagnostic {
    Diagnostic::new(
        rule,
        Span::new(
            document.tokens[index].span.start,
            document.tokens[index].span.end,
        ),
        message,
        LintKind::Grammar,
        Engine::Rules,
    )
    .with_suggestion(Suggestion::replace(to))
}

fn next_word<'a>(
    document: &'a Document,
    words: &[(usize, langcore::Pos)],
    at: usize,
) -> Option<&'a str> {
    words
        .get(at + 1)
        .map(|(idx, _)| document.tokens[*idx].text.as_str())
}

fn prev_word<'a>(
    document: &'a Document,
    words: &[(usize, langcore::Pos)],
    at: usize,
) -> Option<&'a str> {
    at.checked_sub(1)
        .and_then(|index| words.get(index))
        .map(|(idx, _)| document.tokens[*idx].text.as_str())
}

/// `et` (conjunction) → `est` (verb) directly after a subject pronoun.
pub struct EtToEst;

impl Rule for EtToEst {
    fn id(&self) -> &str {
        "fr/grammar/et-est"
    }
    fn language(&self) -> LanguageId {
        LanguageId::FR
    }
    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let words = document.word_indices();
        let mut diagnostics = Vec::new();
        for (i, (idx, _)) in words.iter().enumerate() {
            if document.tokens[*idx].lower() != "et" {
                continue;
            }
            let previous = prev_word(document, &words, i).map(str::to_lowercase);
            let previous_is_subject = previous
                .as_deref()
                .map(|w| SUBJECT_PRONOUNS.contains(&w))
                .unwrap_or(false);
            if previous_is_subject {
                push(
                    word_diagnostic(
                        self.id(),
                        *idx,
                        document,
                        "« et » (conjonction) ou « est » (verbe être) ? Ici, il faut « est ».",
                        "est",
                    ),
                    &mut diagnostics,
                );
            }
        }
        diagnostics
    }
}

/// `ses` (possessive) → `c'est` before a common adjective.
pub struct SesToCest;

impl Rule for SesToCest {
    fn id(&self) -> &str {
        "fr/grammar/ses-cest"
    }
    fn language(&self) -> LanguageId {
        LanguageId::FR
    }
    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let words = document.word_indices();
        let mut diagnostics = Vec::new();
        for (i, (idx, _)) in words.iter().enumerate() {
            if document.tokens[*idx].lower() != "ses" {
                continue;
            }
            let next = next_word(document, &words, i).map(str::to_lowercase);
            if next
                .as_deref()
                .map(|w| CEST_ADJECTIVES.contains(&w))
                .unwrap_or(false)
            {
                push(
                    word_diagnostic(
                        self.id(),
                        *idx,
                        document,
                        "« ses » (possessif) ou « c'est » ? Ici, il faut « c'est ».",
                        "c'est",
                    ),
                    &mut diagnostics,
                );
            }
        }
        diagnostics
    }
}

/// `son` (possessive) → `sont` (verb) before a plural participle/adjective.
pub struct SonToSont;

impl Rule for SonToSont {
    fn id(&self) -> &str {
        "fr/grammar/son-sont"
    }
    fn language(&self) -> LanguageId {
        LanguageId::FR
    }
    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let words = document.word_indices();
        let mut diagnostics = Vec::new();
        for (i, (idx, _)) in words.iter().enumerate() {
            if document.tokens[*idx].lower() != "son" {
                continue;
            }
            let next = next_word(document, &words, i).map(str::to_lowercase);
            if next
                .as_deref()
                .map(|w| SONT_PARTICIPLES.contains(&w))
                .unwrap_or(false)
            {
                push(
                    word_diagnostic(
                        self.id(),
                        *idx,
                        document,
                        "« son » (possessif) ou « sont » (verbe) ? Ici, il faut « sont ».",
                        "sont",
                    ),
                    &mut diagnostics,
                );
            }
        }
        diagnostics
    }
}

/// `ou` (conjunction) → `où` at the start of a sentence or after a comma.
///
/// This is the reliable interrogative/relative position; `ou` as a conjunction
/// normally joins two words, not a clause boundary.
pub struct OuToOu;

impl Rule for OuToOu {
    fn id(&self) -> &str {
        "fr/grammar/ou-où"
    }
    fn language(&self) -> LanguageId {
        LanguageId::FR
    }
    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let words = document.word_indices();
        let mut diagnostics = Vec::new();
        for (i, (idx, _)) in words.iter().enumerate() {
            if document.tokens[*idx].lower() != "ou" {
                continue;
            }
            let at_boundary = if i == 0 {
                true
            } else {
                prev_word(document, &words, i)
                    .map(|w| w == "," || w.ends_with('.'))
                    .unwrap_or(false)
            };
            if at_boundary {
                push(
                    word_diagnostic(
                        self.id(),
                        *idx,
                        document,
                        "« ou » (conjonction) ou « où » (lieu/question) ? Ici, il faut « où ».",
                        "où",
                    ),
                    &mut diagnostics,
                );
            }
        }
        diagnostics
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use langcheck_lang::LanguagePack;

    fn suggestions(rule: &impl Rule, text: &str) -> Vec<String> {
        let document = crate::FrenchPack::new().document(text);
        rule.check(&document)
            .into_iter()
            .filter_map(|d| d.suggestions.into_iter().next().map(|s| s.value))
            .collect()
    }

    #[test]
    fn et_to_est_positive_and_negative() {
        assert!(suggestions(&EtToEst, "il et parti").contains(&"est".to_string()));
        assert!(suggestions(&EtToEst, "elle et partie").contains(&"est".to_string()));
        // Conjunction between two nouns/pronouns: no change.
        assert!(suggestions(&EtToEst, "lui et moi").is_empty());
        assert!(suggestions(&EtToEst, "Pierre et Paul").is_empty());
    }

    #[test]
    fn ses_to_cest_positive_and_negative() {
        assert!(suggestions(&SesToCest, "ses bon").contains(&"c'est".to_string()));
        assert!(suggestions(&SesToCest, "ses amis").is_empty());
    }

    #[test]
    fn son_to_sont_positive_and_negative() {
        assert!(suggestions(&SonToSont, "son partis").contains(&"sont".to_string()));
        assert!(suggestions(&SonToSont, "son livre").is_empty());
    }

    #[test]
    fn ou_to_ou_positive_and_negative() {
        assert!(suggestions(&OuToOu, "ou vas-tu").contains(&"où".to_string()));
        assert!(suggestions(&OuToOu, "pommes ou poires").is_empty());
    }
}
