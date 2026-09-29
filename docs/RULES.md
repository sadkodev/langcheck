# Writing rules

langcheck has three ways to express a check, from lightest to heaviest. Prefer the
lightest form that works.

## 1. Phrase rules (lightest)

Literal, case-insensitive replacement. Best for typography, fixed phrases and
common misspellings. No POS tagging needed.

```rust
use langcore::LintKind;
use langcheck_rules::PhraseRule;

PhraseRule::new(
    "en/typography/double-space",
    "Remove the duplicate space.",
    LintKind::Punctuation,
    "  ",   // from
    " ",    // to
)
```

The language is inferred from the id prefix (`en/`, `fr/`, `es/`).

## 2. POS-pattern rules

Match a contiguous sequence of [Universal POS] tags and rewrite it.

```rust
use langcore::{LintKind, Pos};
use langcheck_rules::{PosPattern, PosPatternRule};

PosPatternRule::new(
    "en/grammar/det-noun",
    "Example rule.",
    LintKind::Grammar,
    PosPattern::new(vec![Pos::Det, Pos::Noun, Pos::Adj]),
    |words| Some(format!("{} {}", words[2], words[1])),
)
```

## 3. Custom `Rule`

When neither fits, implement `langcore::Rule`:

```rust
use langcore::{Diagnostic, Document, Engine, LanguageId, LintKind, Rule, Span};

struct MyRule;

impl Rule for MyRule {
    fn id(&self) -> &str { "en/custom/my-rule" }
    fn language(&self) -> LanguageId { LanguageId::En }
    fn check(&self, document: &Document) -> Vec<Diagnostic> {
        // Inspect document.tokens / document.source and return diagnostics.
        vec![Diagnostic::new(
            self.id(),
            Span::new(0, 0),
            "message",
            LintKind::Style,
            Engine::Rules,
        )]
    }
}
```

## The word-order rule (reference)

`en/word-order/adjective-placement` flags `DET NOUN ADJ` and suggests
`DET ADJ NOUN`. It is implemented as a custom `Rule` because it consults a
lexicon (the adjective list) in addition to POS tags. See
[`crates/langcheck-rules/src/word_order.rs`](../crates/langcheck-rules/src/word_order.rs).

```text
input:  the car blue
span:         [car blue]
sugg.:        blue car
replacement:  the blue car
```

## Testing rules

Every rule must have:

- a **positive** test: text that should be flagged, and the expected suggestion;
- a **negative** test: text that should **not** be flagged.

```rust
#[test]
fn flags_reversed_adjective() {
    let doc = Document::new("the car blue", LanguageId::En);
    let diags = english_rules().check(&doc);
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].suggestions[0].value, "blue car");
}

#[test]
fn accepts_correct_order() {
    let doc = Document::new("the blue car", LanguageId::En);
    assert!(english_rules().check(&doc).is_empty());
}
```

## Rule id conventions

```text
<lang>/<category>/<name>
```

- `lang` ∈ `en`, `fr`, `es`
- `category` ∈ `typography`, `grammar`, `word-order`, `style`, `spelling`
- `name` is short and stable; changing it is a breaking change.

[Universal POS]: https://universaldependencies.org/u/pos/
