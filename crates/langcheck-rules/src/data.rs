//! Data-driven rules loaded from a pack's TOML.
//!
//! A pack declares its rules as data; `langcheck-lang` embeds these files with
//! `include_str!` and calls [`rules_from_toml`]. Three rule shapes are
//! supported, from lightest to heaviest:
//!
//! ```toml
//! # Literal, case-insensitive replacement.
//! [[phrase]]
//! id = "fr/typography/double-space"
//! message = "Supprimez l'espace en trop."
//! kind = "punctuation"
//! from = "  "
//! to = " "
//!
//! # Whole-token replacement (safe when `from` is not a valid word).
//! [[token]]
//! id = "fr/spelling/tres"
//! message = "« tres » s'écrit « très »."
//! kind = "spelling"
//! from = "tres"
//! to = "très"
//!
//! # POS-pattern rewrite. `{N}` refers to the N-th matched word.
//! [[pattern]]
//! id = "en/word-order/adjective-placement"
//! message = "Adjectives go before the noun."
//! kind = "word-order"
//! tags = ["Det", "Noun", "Adj"]
//! replace = "{2} {1}"
//! ```

use serde::Deserialize;

use langcore::{
    Diagnostic, Document, Engine, LanguageId, LintKind, Pos, Rule, RuleSet, Span, Suggestion,
};

/// A pack's rule file.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleFile {
    /// Literal phrase replacements.
    #[serde(default)]
    pub phrase: Vec<PhraseData>,
    /// Whole-token replacements.
    #[serde(default)]
    pub token: Vec<TokenData>,
    /// POS-pattern rewrites.
    #[serde(default)]
    pub pattern: Vec<PatternData>,
}

/// A literal, case-insensitive replacement.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhraseData {
    /// Stable rule id, namespaced by language (`fr/typography/...`).
    pub id: String,
    /// Human-readable explanation.
    pub message: String,
    /// Lint kind (`spelling`, `punctuation`, `grammar`, `word-order`, `style`).
    pub kind: String,
    /// Text to find.
    pub from: String,
    /// Replacement text.
    pub to: String,
}

/// A whole-token replacement.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenData {
    /// Stable rule id.
    pub id: String,
    /// Human-readable explanation.
    pub message: String,
    /// Lint kind.
    pub kind: String,
    /// Word to find (matched case-insensitively as a whole token).
    pub from: String,
    /// Replacement text.
    pub to: String,
}

/// A POS-pattern rewrite.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatternData {
    /// Stable rule id.
    pub id: String,
    /// Human-readable explanation.
    pub message: String,
    /// Lint kind.
    pub kind: String,
    /// POS tags that must appear contiguously.
    pub tags: Vec<String>,
    /// Rewrite template; `{0}`, `{1}`, ... refer to matched word texts.
    pub replace: String,
}

/// Parses `kind` into a [`LintKind`], defaulting to [`LintKind::Grammar`].
pub fn parse_kind(kind: &str) -> LintKind {
    match kind.to_ascii_lowercase().as_str() {
        "spelling" => LintKind::Spelling,
        "punctuation" | "typography" => LintKind::Punctuation,
        "word-order" | "word_order" | "wordorder" => LintKind::WordOrder,
        "style" => LintKind::Style,
        "semantics" => LintKind::Semantics,
        _ => LintKind::Grammar,
    }
}

/// Parses a Universal POS tag name (e.g. `"Det"`, `"NOUN"`).
pub fn parse_pos(tag: &str) -> Option<Pos> {
    Some(match tag.to_ascii_uppercase().as_str() {
        "ADJ" => Pos::Adj,
        "ADP" => Pos::Adp,
        "ADV" => Pos::Adv,
        "AUX" => Pos::Aux,
        "CCONJ" => Pos::Cconj,
        "DET" => Pos::Det,
        "INTJ" => Pos::Intj,
        "NOUN" => Pos::Noun,
        "NUM" => Pos::Num,
        "PART" => Pos::Part,
        "PRON" => Pos::Pron,
        "PROPN" => Pos::Propn,
        "SCONJ" => Pos::Sconj,
        "SYM" => Pos::Sym,
        "VERB" => Pos::Verb,
        "X" => Pos::X,
        _ => return None,
    })
}

/// Language inferred from a rule id's first `/`-separated component.
///
/// Unknown prefixes yield `None`, in which case the caller's language is used.
pub fn language_from_id(id: &str) -> Option<LanguageId> {
    id.split('/').next().and_then(|code| code.parse().ok())
}

/// Parses a TOML rule file for `language`, returning the assembled [`RuleSet`].
pub fn rules_from_toml(language: LanguageId, toml: &str) -> Result<RuleSet, toml::de::Error> {
    let file: RuleFile = toml::from_str(toml)?;
    Ok(rules_from_file(language, file))
}

/// Assembles a [`RuleSet`] from an already-parsed [`RuleFile`].
///
/// `fallback` is used for rule ids without a recognizable language prefix.
pub fn rules_from_file(fallback: LanguageId, file: RuleFile) -> RuleSet {
    let mut set = RuleSet::new();

    for rule in file.phrase {
        set.push_boxed(Box::new(rule.into_rule(fallback)));
    }
    for rule in file.token {
        set.push_boxed(Box::new(rule.into_rule(fallback)));
    }
    for rule in file.pattern {
        set.push_boxed(Box::new(rule.into_rule(fallback)));
    }

    set
}

/// Internal helper: the concrete phrase rule.
struct PhraseRuleRuntime {
    id: String,
    message: String,
    kind: LintKind,
    from: String,
    to: String,
    language: LanguageId,
}

impl Rule for PhraseRuleRuntime {
    fn id(&self) -> &str {
        &self.id
    }
    fn language(&self) -> LanguageId {
        self.language
    }
    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        if self.from.is_empty() || self.from == self.to {
            return Vec::new();
        }
        let haystack = document.source.to_lowercase();
        let needle = self.from.to_lowercase();
        let mut diagnostics = Vec::new();
        let mut offset = 0usize;
        while let Some(found) = haystack[offset..].find(&needle) {
            let start = offset + found;
            let end = start + needle.len();
            if document.source.is_char_boundary(start) && document.source.is_char_boundary(end) {
                diagnostics.push(
                    Diagnostic::new(
                        &self.id,
                        Span::new(start, end),
                        &self.message,
                        self.kind,
                        Engine::Rules,
                    )
                    .with_suggestion(Suggestion::replace(self.to.clone())),
                );
            }
            offset = end.max(start + 1);
        }
        diagnostics
    }
}

impl PhraseData {
    fn into_rule(self, fallback: LanguageId) -> PhraseRuleRuntime {
        PhraseRuleRuntime {
            language: language_from_id(&self.id).unwrap_or(fallback),
            id: self.id,
            message: self.message,
            kind: parse_kind(&self.kind),
            from: self.from,
            to: self.to,
        }
    }
}

/// Internal helper: the concrete token rule.
struct TokenRuleRuntime {
    id: String,
    message: String,
    kind: LintKind,
    from: String,
    to: String,
    language: LanguageId,
}

impl Rule for TokenRuleRuntime {
    fn id(&self) -> &str {
        &self.id
    }
    fn language(&self) -> LanguageId {
        self.language
    }
    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let from = self.from.to_lowercase();
        let mut diagnostics = Vec::new();
        for token in document.tokens.iter().filter(|t| t.is_word()) {
            if token.lower() == from {
                diagnostics.push(
                    Diagnostic::new(
                        &self.id,
                        Span::new(token.span.start, token.span.end),
                        &self.message,
                        self.kind,
                        Engine::Rules,
                    )
                    .with_suggestion(Suggestion::replace(self.to.clone())),
                );
            }
        }
        diagnostics
    }
}

impl TokenData {
    fn into_rule(self, fallback: LanguageId) -> TokenRuleRuntime {
        TokenRuleRuntime {
            language: language_from_id(&self.id).unwrap_or(fallback),
            id: self.id,
            message: self.message,
            kind: parse_kind(&self.kind),
            from: self.from,
            to: self.to,
        }
    }
}

/// Internal helper: the concrete POS-pattern rule.
struct PatternRuleRuntime {
    id: String,
    message: String,
    kind: LintKind,
    tags: Vec<Pos>,
    replace: String,
    language: LanguageId,
}

impl Rule for PatternRuleRuntime {
    fn id(&self) -> &str {
        &self.id
    }
    fn language(&self) -> LanguageId {
        self.language
    }
    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        if self.tags.is_empty() {
            return Vec::new();
        }
        let words = document.word_indices();
        let mut diagnostics = Vec::new();
        if words.len() < self.tags.len() {
            return diagnostics;
        }
        for window_start in 0..=(words.len() - self.tags.len()) {
            let window = &words[window_start..window_start + self.tags.len()];
            let matches = window
                .iter()
                .zip(self.tags.iter())
                .all(|((_, tag), expected)| tag == expected);
            if !matches {
                continue;
            }
            let first = window.first().map(|(i, _)| *i).unwrap_or(0);
            let last = window.last().map(|(i, _)| *i).unwrap_or(0);
            let texts: Vec<&str> = window
                .iter()
                .map(|(i, _)| document.tokens[*i].text.as_str())
                .collect();
            if let Some(replacement) = render_template(&self.replace, &texts) {
                diagnostics.push(
                    Diagnostic::new(
                        &self.id,
                        Span::new(
                            document.tokens[first].span.start,
                            document.tokens[last].span.end,
                        ),
                        &self.message,
                        self.kind,
                        Engine::Rules,
                    )
                    .with_suggestion(Suggestion::replace(replacement)),
                );
            }
        }
        diagnostics
    }
}

/// Expands `{0}`, `{1}`, ... against `texts`. Returns `None` if an index is out
/// of range or the template has an unescaped brace.
fn render_template(template: &str, texts: &[&str]) -> Option<String> {
    let mut output = String::new();
    let mut chars = template.char_indices().peekable();
    while let Some((_, ch)) = chars.next() {
        if ch == '{' {
            let mut index = String::new();
            for (_, inner) in chars.by_ref() {
                if inner == '}' {
                    break;
                }
                index.push(inner);
            }
            let idx: usize = index.parse().ok()?;
            output.push_str(texts.get(idx)?);
        } else {
            output.push(ch);
        }
    }
    Some(output)
}

impl PatternData {
    fn into_rule(self, fallback: LanguageId) -> PatternRuleRuntime {
        PatternRuleRuntime {
            language: language_from_id(&self.id).unwrap_or(fallback),
            id: self.id,
            message: self.message,
            kind: parse_kind(&self.kind),
            tags: self.tags.iter().filter_map(|tag| parse_pos(tag)).collect(),
            replace: self.replace,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use langcore::{LanguageId, Pos};

    #[test]
    fn parses_phrase_rules() {
        let toml = r#"
            [[phrase]]
            id = "fr/typography/double-space"
            message = "no double space"
            kind = "punctuation"
            from = "  "
            to = " "
        "#;
        let set = rules_from_toml(LanguageId::FR, toml).unwrap();
        assert_eq!(set.len(), 1);
        let doc = Document::new("a  b", LanguageId::FR);
        assert_eq!(set.check(&doc).len(), 1);
    }

    #[test]
    fn parses_token_rules() {
        let toml = r#"
            [[token]]
            id = "fr/spelling/tres"
            message = "tres -> très"
            kind = "spelling"
            from = "tres"
            to = "très"
        "#;
        let set = rules_from_toml(LanguageId::FR, toml).unwrap();
        let doc = Document::new("c'est tres bien", LanguageId::FR);
        let diags = set.check(&doc);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].suggestions[0].value, "très");
    }

    #[test]
    fn parses_pattern_rules() {
        let toml = r#"
            [[pattern]]
            id = "en/word-order/adjective-placement"
            message = "adjective placement"
            kind = "word-order"
            tags = ["Det", "Noun", "Adj"]
            replace = "{2} {1}"
        "#;
        let file: RuleFile = toml::from_str(toml).unwrap();
        assert_eq!(file.pattern[0].tags, vec!["Det", "Noun", "Adj"]);
        assert_eq!(parse_pos(&file.pattern[0].tags[0]), Some(Pos::Det));
    }

    #[test]
    fn renders_template() {
        assert_eq!(render_template("{1} {0}", &["a", "b"]), Some("b a".into()));
        assert_eq!(render_template("{5}", &["a"]), None);
    }
}
