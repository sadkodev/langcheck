# Architecture

> Background research, prior art, data inventory and decisions are recorded in
> [`CONTEXT.md`](CONTEXT.md). Keep it up to date when the design changes.

langcheck is organized in five layers. Earlier layers are cheap, deterministic
and always run; the last is optional.

```text
                       ┌──────────────────────────────────────────────┐
   input text  ─────▶  │ L0  Tokenize / segment                       │  μs
                       ├──────────────────────────────────────────────┤
                       │ L1  Spell check (Hunspell / word lists)      │  μs
                       ├──────────────────────────────────────────────┤
                       │ L2  Punctuation & typography (phrase rules)  │  μs
                       ├──────────────────────────────────────────────┤
                       │ L3  Grammar / POS / word order               │  μs–ms
                       ├──────────────────────────────────────────────┤
                       │ L4  Semantics & fluency (AI, optional)       │  10–100 ms
                       └──────────────────────────────────────────────┘
                                          │
                                          ▼
                            diagnostics (rule, span, message,
                              kind, engine, suggestions)
```

## Core types (`langcore`)

`langcore` is deliberately dependency-light and contains **no language logic**.

- `LanguageId` — `En`, `Fr`, `Es`.
- `Span` — byte range `[start, end)`.
- `Token`, `TokenKind`, `Tokenizer`, `SimpleTokenizer`.
- `Pos` (Universal POS), `Tagger`, `BasicTagger`.
- `Document` — source + tokens + tags.
- `Diagnostic`, `Suggestion`, `LintKind`, `Engine` — the output contract.
- `Rule`, `RuleSet` — the deterministic rule interface.
- `SpellChecker`, `SemanticChecker` — optional extension points.

## Rule engine (`langcheck-rules`)

Provides two generic building blocks plus concrete built-in rules:

- `PhraseRule` — literal, case-insensitive replacement (typography, fixed phrases).
- `PosPatternRule` — matches contiguous sequences of POS tags and rewrites them.
- `WordOrderRule` — the flagship `DET NOUN ADJ` → `DET ADJ NOUN` rule.

`english_rules()`, `french_rules()`, `spanish_rules()` and `all_rules()` return
`RuleSet`s. A `RuleSet` only runs rules whose `language()` matches the document.

## AI layer (`langcheck-ai`)

`SemanticChecker` is the only entry point. The pipeline sends **only selected
spans** (unresolved or explicitly requested) to L4. When the feature is off, the
`NoopSemanticChecker` returns nothing, and the tool remains fully offline.

## Why this shape

- **Determinism & speed** for the common case (most errors are mechanical).
- **Explainability**: each diagnostic carries a stable `rule` id and a `span`.
- **Extensibility**: a new language is a new pack + `RuleSet`, not a core change.
- **Portability**: no `unsafe`, minimal deps, WASM-ready.

## Output contract

See [`schemas/diagnostic.schema.json`](../schemas/diagnostic.schema.json). The CLI
can emit `text`, `json` (this schema) or `sarif` 2.1.0.
