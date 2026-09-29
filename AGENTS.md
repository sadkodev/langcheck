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
| `crates/langcore` | Traits & types only: `LanguageId` (open id), `Span`, `Token`, `Pos`, `Document`, `Diagnostic`, `Rule`, `SpellChecker`, `LanguageDetector`, `SemanticChecker`. **No language data.** |
| `crates/langcheck-rules` | Deterministic engine + generic building blocks (phrase, POS pattern, word order) + the TOML rule DSL. **No language data.** |
| `crates/langcheck-spell` | Hunspell-compatible spell checking (optional `hunspell` feature). |
| `crates/langcheck-nlprule` | Optional nlprule (LanguageTool) GEC backend (feature `nlprule`). |
| `crates/langcheck-lang` | `LanguagePack` trait, `PackRegistry`, data-driven rule loading, `lingua` detection. |
| `crates/langcheck-lang-<lang>` | One crate per language: tagger + rules (Rust and/or TOML). |
| `crates/langcheck-langs` | Aggregator: all built-in packs, `all_rules()`, `detector()`. |
| `crates/langcheck-eval` | End-to-end evaluation harness + curated corpus. |
| `crates/langcheck-ai` | Optional semantic layer (feature-gated, no-op by default). |
| `crates/langcheck-cli` | The `lang-check` binary. |
| `crates/langcheck-wasm` | WebAssembly bindings (planned). |
| `packs/<lang>` | Config, lexicon and detection data per language. |
| `schemas/diagnostic.schema.json` | Canonical output contract. |
| `tests/corpus/*.jsonl` | Curated E2E corpus (EN/FR/ES). |
| `docs/CONTEXT.md` | Research knowledge base & handoff for agents. |

> **Adding a language** = a new `langcheck-lang-<lang>` crate + a `packs/<lang>`
> pack, registered in `langcheck-langs`. The core is never edited.

## Build, test, lint

```bash
cargo build --workspace
cargo test  --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo run -p langcheck-eval -- --corpus tests/corpus   # E2E report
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

1. Create `crates/langcheck-lang-<lang>` with `packs/<lang>/config.toml` and, if
   data-driven, `<crate>/rules/rules.toml` embedded with `include_str!`.
2. Implement `langcheck_lang::LanguagePack` (id, tagger, rules). Provide a
   language-specific `Tagger` when the neutral default is insufficient.
3. Register the pack in `crates/langcheck-langs` (`registry()`), and add its
   language to the `lingua` features in `langcheck-lang/Cargo.toml`.
4. Add fixtures + tests and document the license/provenance of any data.

> Language-specific data (closed-class word lists, adjective lexicons, rule
> tables) must live in the pack, never in the core.

## Adding a rule

1. Pick the lightest form:
   - **TOML `[[phrase]]`** for literal (case-insensitive) replacements.
   - **TOML `[[token]]`** for whole-token replacements (accents, misspellings).
   - **TOML `[[pattern]]`** for POS-sequence rewrites (see `docs/RULES.md`).
   - **Custom `Rule`** only when context is needed (élision, homophones).
2. Place data rules in the pack's `rules/rules.toml`; custom rules in the
   language crate.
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
