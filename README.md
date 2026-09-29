<div align="center">

# langcheck

**Fast, modular, offline-first grammar & spelling checker. Multi-language by design.**

[![CI](https://github.com/langcheck/langcheck/actions/workflows/ci.yml/badge.svg)](../../actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#licensing)

</div>

## What is langcheck?

`langcheck` is a **natural-language linter**: it finds spelling, punctuation, grammar
and word-order issues in text, fast and deterministically, with optional AI only for
semantics. It is the engine behind an extensible, multi-language proofreading stack.

- **Multi-language by design** — English, French and Spanish first.
- **Fast & low-resource** — microseconds-to-milliseconds per sentence, runnable in WASM.
- **Offline & private** — nothing leaves the device by default.
- **Deterministic & explainable** — every issue has a rule id, a span and suggestions.
- **AI-first only where it matters** — semantic/fluency checks are optional (L4 layer).

## Status

Early PoC. See [`PRD.md`](PRD.md) and [`docs/ROADMAP.md`](docs/ROADMAP.md).

## Install & run

```bash
# from a checkout
cargo install --path crates/langcheck-cli

# or run directly
cargo run -p langcheck-cli -- "the car blue"
```

Text output:

```text
   4: car blue     In English, adjectives usually come before the noun they modify. [en/word-order/adjective-placement]
      -> blue car

1 issue(s) found.
```

JSON output:

```bash
lang-check --format json "the car blue"
```

```json
{
  "language": "en",
  "issues": [
    {
      "rule": "en/word-order/adjective-placement",
      "span": { "start": 4, "end": 12 },
      "message": "In English, adjectives usually come before the noun they modify.",
      "kind": "WordOrder",
      "engine": "rules",
      "suggestions": [{ "value": "blue car" }],
      "replacement": "the blue car"
    }
  ]
}
```

Spell checking and stdin:

```bash
lang-check --spell "teh car"
echo "bonjour  le monde" | lang-check --lang fr
```

SARIF (for editors / CI):

```bash
lang-check --format sarif --fail-on-issue "the car blue"
```

## Design

```text
L0 tokenize/segment ─ L1 spell ─ L2 punctuation/style ─ L3 grammar/POS/word-order ─ L4 AI (optional)
       μs                μs              μs                    μs-ms                     10-100ms
```

Only ambiguous spans reach L4. See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

## Workspace

| Crate | Purpose |
|---|---|
| [`langcore`](crates/langcore) | Core traits & types (no language logic) |
| [`langcheck-rules`](crates/langcheck-rules) | Deterministic rule engine |
| [`langcheck-spell`](crates/langcheck-spell) | Hunspell-compatible spell checking |
| [`langcheck-ai`](crates/langcheck-ai) | Optional semantic layer (feature-gated) |
| [`langcheck-cli`](crates/langcheck-cli) | The `lang-check` binary |
| [`langcheck-wasm`](crates/langcheck-wasm) | WebAssembly bindings (planned) |

Language rules and lexicons live in [`packs/<lang>`](packs).

## Languages

| Language | Spell | Rules | Notes |
|---|---|---|---|
| English | ✅ | ✅ | word-order + typography + spell |
| Spanish | ✅ | 🚧 | spell + typography; `nlprule` planned |
| French | ✅ | 🚧 | spell + typography; lexicon planned |

## Development

```bash
just build     # cargo build --workspace
just test      # cargo test --workspace
just lint      # cargo clippy --workspace --all-targets -- -D warnings
just fmt       # cargo fmt --all
```

Without `just`:

```bash
cargo build --workspace
cargo test  --workspace
```

## Licensing

Code is **MIT OR Apache-2.0**. Rule packs may carry other licenses:

- Rules derived from LanguageTool → **LGPL-2.1** (kept isolated in packs).
- Lexical data from Wiktionary / OpenLexicon / Remède → **CC BY-SA**.

See [`docs/LICENSING.md`](docs/LICENSING.md).

## Contributing

Read [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`AGENTS.md`](AGENTS.md).
Project background, prior-art research and handoff notes live in
[`docs/CONTEXT.md`](docs/CONTEXT.md).

## Acknowledgments

Inspired by [Harper](https://github.com/Automattic/harper), powered by
[nlprule](https://github.com/bminixhofer/nlprule) and
[LanguageTool](https://languagetool.org) resources.
