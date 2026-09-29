# Writing rules

langcheck has four ways to express a check, from lightest to heaviest. Prefer the
lightest form that works. Language-specific rules live in the pack
(`langcheck-lang-<lang>`), never in the core.

## 1. TOML phrase rules (lightest)

Literal, case-insensitive replacement. Best for typography, fixed phrases and
common misspellings. No POS tagging needed. Declared in
`crates/langcheck-lang-<lang>/rules/rules.toml`:

```toml
[[phrase]]
id = "fr/typography/double-space"
message = "Supprimez l'espace en trop."
kind = "punctuation"
from = "  "
to = " "
```

## 2. TOML token rules

Whole-token replacement. Safe when `from` is never a valid word on its own.

```toml
[[token]]
id = "fr/spelling/tres"
message = "« tres » s'écrit « très »."
kind = "spelling"
from = "tres"
to = "très"
```

## 3. TOML pattern rules

Match a contiguous [Universal POS] sequence and rewrite it. `{0}`, `{1}`, ...
refer to the matched word texts.

```toml
[[pattern]]
id = "en/word-order/adjective-placement"
message = "Adjectives go before the noun."
kind = "word-order"
tags = ["Det", "Noun", "Adj"]
replace = "{2} {1}"
```

## 4. Custom `Rule`

When context beyond a POS sequence is needed (élision, homophones, lexicon
lookups), implement `langcore::Rule` inside the language crate:

```rust
use langcore::{Diagnostic, Document, Engine, LanguageId, LintKind, Rule, Span};

struct MyRule;

impl Rule for MyRule {
    fn id(&self) -> &str { "fr/grammar/my-rule" }
    fn language(&self) -> LanguageId { LanguageId::FR }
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

See `crates/langcheck-lang-fr/src/elision.rs` for a reference implementation.

## The word-order rule (reference)

`WordOrderRule::adjective_before_noun(language, adjectives)` flags
`DET NOUN ADJ` and suggests `DET ADJ NOUN`. The adjective lexicon is provided by
the pack (`crates/langcheck-lang-en`).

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

Add cases to `tests/fixtures/*.json` (shared by pack and CLI tests) or a
`#[cfg(test)]` module in the rule's crate.

## Rule id conventions

```text
<lang>/<category>/<name>
```

- `lang` ∈ any registered language code (`en`, `fr`, `es`, ...)
- `category` ∈ `typography`, `grammar`, `word-order`, `style`, `spelling`
- `name` is short and stable; changing it is a breaking change.

[Universal POS]: https://universaldependencies.org/u/pos/
