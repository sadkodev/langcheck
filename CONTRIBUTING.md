# Contributing to langcheck

Thanks for helping! This document explains how to get set up and where changes
belong. For AI agents, [`AGENTS.md`](AGENTS.md) is the canonical guide.

> New here? Start with [`docs/CONTEXT.md`](docs/CONTEXT.md): the project's
> research knowledge base, prior art and handoff notes.

## Setup

- Rust stable (see `rust-toolchain.toml`).
- Optional: [`just`](https://github.com/casey/just) for the task shortcuts.

```bash
cargo build --workspace
cargo test  --workspace
```

## Ground rules

- Core crates stay **language-agnostic**; per-language code lives in `packs/`.
- The checking path is **pure, offline and deterministic**.
- Every new rule ships with tests.
- Keep `cargo clippy -- -D warnings` and `cargo fmt` clean.

## Common tasks

| I want to... | Do this |
|---|---|
| Add a phrase correction | `PhraseRule::new(...)` in the language's rules module |
| Add a POS/grammar rule | `PosPatternRule::new(...)` or a custom `Rule` |
| Add a word-order rule | Model it on `WordOrderRule` in `langcheck-rules` |
| Add a language | Create `packs/<lang>` + a `langcheck-lang-<lang>` crate |
| Add a dictionary | Put it under `packs/<lang>/lexicon/` (git-ignored) and add a download script |

## Pull requests

1. Fork and branch from `main`.
2. Use conventional commit messages.
3. Ensure CI is green (fmt, clippy, tests).
4. Describe the license/provenance of any data you add.

## Licensing of contributions

Unless stated otherwise, contributions to the code are licensed under
**MIT OR Apache-2.0**. Data files may be under other licenses; document them in
[`docs/LICENSING.md`](docs/LICENSING.md).
