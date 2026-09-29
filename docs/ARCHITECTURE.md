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

- `LanguageId` — an **open** identifier wrapping a short code; adding a language
  never edits the core.
- `Span` — byte range `[start, end)`.
- `Token`, `TokenKind`, `Tokenizer`, `SimpleTokenizer`.
- `Pos` (Universal POS), `Tagger`, `NoopTagger`.
- `Document` — source + tokens + tags.
- `Diagnostic`, `Suggestion`, `LintKind`, `Engine` — the output contract.
- `Rule`, `RuleSet` — the deterministic rule interface (rules held behind `Arc`).
- `SpellChecker`, `LanguageDetector`, `SemanticChecker` — optional extension points.

## Rule engine (`langcheck-rules`)

Language-agnostic building blocks plus a data-driven DSL. **No language data.**

- `PhraseRule` — literal, case-insensitive replacement.
- `PosPatternRule` — matches contiguous sequences of POS tags and rewrites them.
- `WordOrderRule` — parameterized `DET NOUN ADJ` → `DET ADJ NOUN` rule.
- `data` module — TOML DSL (`[[phrase]]`, `[[token]]`, `[[pattern]]`).

## Language packs (`langcheck-lang` + `langcheck-lang-<lang>`)

- `LanguagePack` — id, tokenizer, tagger, rules, lexicon hint.
- `PackRegistry` — ordered packs; `rules()` flattens them into one `RuleSet`.
- `LinguaDetector` — `LanguageDetector` backed by `lingua` (EN/FR/ES models only).
- Data-driven rules are embedded per pack with `include_str!` and assembled via
  `langcheck_rules::data::rules_from_toml`.

`langcheck-langs` registers the built-in packs (`EnglishPack`, `FrenchPack`,
`SpanishPack`) and exposes `registry()`, `all_rules()` and `detector()`.

## AI layer (`langcheck-ai`)

`SemanticChecker` is the only entry point. The pipeline sends **only selected
spans** (unresolved or explicitly requested) to L4. When the feature is off, the
`NoopSemanticChecker` returns nothing, and the tool remains fully offline.

## Why this shape

- **Determinism & speed** for the common case (most errors are mechanical).
- **Explainability**: each diagnostic carries a stable `rule` id and a `span`.
- **Extensibility**: a new language is a new pack + crate, not a core change.
- **Portability**: no `unsafe`, minimal deps, WASM-ready (packs + `lingua` build
  for `wasm32`).

## Output contract

See [`schemas/diagnostic.schema.json`](../schemas/diagnostic.schema.json). The CLI
can emit `text`, `json` (this schema) or `sarif` 2.1.0 (validated against
[`schemas/sarif-2.1.0.json`](../schemas/sarif-2.1.0.json)).

## Evaluation (`langcheck-eval`)

`lang-check-eval --corpus tests/corpus` runs the engine over a curated JSONL
corpus and reports precision/recall/F1 per language, with true positives split
between the deterministic rules and the optional spell checker.
