# AGENTS.md

Guidance for AI agents and human contributors working in this repository.

> **Read first:** [`docs/CONTEXT.md`](docs/CONTEXT.md) — the full research and
> handoff knowledge base (prior art, Remède data inventory, decisions, sources).
> Do not re-research what is already recorded there; extend it instead.

## Project at a glance

`langcheck` is a Rust workspace implementing a fast, multi-language, offline-first
grammar/spelling linter. **Core logic is language-agnostic; languages live in
`packs/`.**

## Golden rules

1. **Never add language-specific logic to the core crates** (`langcore`,
   `langcheck-rules`, `langcheck-spell`, `langcheck-ai`). It belongs in
   `packs/<lang>` or a `langcheck-lang-<lang>` crate.
2. **Keep the layers separated** (L0 tokenize → L1 spell → L2 style → L3
   grammar → L4 AI). AI must **never** run on the whole text — only on spans
   selected by earlier layers.
3. **Determinism**: rules must be pure. No randomness, no network, no I/O in the
   checking path.
4. **Every rule ships with tests**: at least one positive and one negative case.
5. **No secrets, no telemetry.** Offline by default.

## Repository layout

| Path | Responsibility |
|---|---|
| `crates/langcore` | Traits & types: `LanguageId`, `Span`, `Token`, `Pos`, `Document`, `Diagnostic`, `Rule`, `SpellChecker`, `SemanticChecker`. |
| `crates/langcheck-rules` | Deterministic engine + built-in rules (phrase, POS pattern, word order). |
| `crates/langcheck-spell` | Hunspell-compatible spell checking. |
| `crates/langcheck-ai` | Optional semantic layer (feature-gated, no-op by default). |
| `crates/langcheck-cli` | The `lang-check` binary. |
| `crates/langcheck-wasm` | WebAssembly bindings (planned). |
| `packs/<lang>` | Rules, lexicons and config per language. |
| `schemas/diagnostic.schema.json` | Canonical output contract. |
| `docs/CONTEXT.md` | Research knowledge base & handoff for agents. |

## Build, test, lint

```bash
cargo build --workspace
cargo test  --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
```

With `just`:

```bash
just build
just test
just lint
just fmt
```

## Coding conventions

- Edition 2021; MSRV pinned in `Cargo.toml` (`rust-version`) and
  `rust-toolchain.toml`.
- `rustfmt` + `clippy` clean — CI enforces `-D warnings`.
- Errors: `thiserror` in libraries; `anyhow` only in the CLI.
- Public items documented with `///`; prefer `&str`/`Cow` on hot paths.
- No `unsafe` (`#![forbid(unsafe_code)]` in every crate).

## Adding a language

1. Create `packs/<lang>/` with `rules/`, `lexicon/` and `config.toml`.
2. Add a `langcheck-lang-<lang>` crate implementing `langcore` traits
   (`Tokenizer`, `Tagger`) if the default ones are insufficient.
3. Register the language's `RuleSet` and wire it into the CLI `--lang`.
4. Add fixtures + tests and document the license/provenance of any data.

## Adding a rule

1. Pick the lightest form:
   - **`PhraseRule`** for literal (case-insensitive) replacements.
   - **`PosPatternRule`** for sequences of POS tags.
   - **Custom `Rule`** only when neither fits.
2. Place it under the relevant pack / `rules` module.
3. Add at least one negative test (`allows`-style) plus a positive one.
4. Do **not** hardcode language specifics in core.

## Licensing

- New code: **MIT OR Apache-2.0**.
- Never import LGPL rule data into core — keep it in the pack with its notice.
- Record provenance for all data; see [`docs/LICENSING.md`](docs/LICENSING.md).

## Commit & PR

- Conventional commits: `feat:`, `fix:`, `docs:`, `chore:`, `refactor:`, `test:`.
- PRs must pass CI (fmt, clippy, tests).
- Update `PRD.md` / `docs/ROADMAP.md` when scope changes.

## Do not

- Do not commit build artifacts, dictionaries or model weights (use scripts).
- Do not add network calls to the checking path.
- Do not introduce a dependency without checking its license.
