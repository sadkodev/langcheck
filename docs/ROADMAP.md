# Roadmap

Each milestone has a clear exit criterion. See [`PRD.md`](../PRD.md) for the
product context.

## M0 — Foundation ✅

- [x] Cargo workspace with `langcore`, `langcheck-rules`, `langcheck-spell`,
  `langcheck-ai`, `langcheck-cli`, `langcheck-wasm`.
- [x] Core traits and output contract (`Diagnostic`, schema).
- [x] `lang-check` CLI with `text` / `json` / `sarif`.
- [x] English word-order rule (`the car blue` → `the blue car`).
- [x] Spell checking (word-list backend).
- [x] CI (fmt, clippy, tests).

**Exit:** `cargo test --workspace` passes; `lang-check "the car blue"` reports the
word-order issue.

## M1 — English & Spanish rules

- [ ] Integrate [`nlprule`](https://github.com/bminixhofer/nlprule) for EN/ES GEC.
- [ ] Adopt [`spellbook`](https://github.com/helix-editor/spellbook) + Hunspell dicts.
- [ ] SARIF output validated against the spec.
- [ ] `criterion` benchmarks wired into CI (smoke).
- [ ] L1-interference fixtures (fr→en, es→en).

**Exit:** EN/ES curated corpus checked with an agreed false-positive rate; median
sentence < 10 ms.

## M2 — French pack

- [ ] Tokenizer/POS for French (élision, apostrophes, accents) via UDPipe/UD or own.
- [ ] Spell dictionary (Dicollecte) with a download script.
- [ ] Initial FR rules: typography (espace avant `;:!?`), accents, élision.
- [ ] Lexicon import tooling (e.g. OpenLexicon / Remède) with provenance.

**Exit:** `lang-check --lang fr` covers the initial FR rule set with tests.

## M3 — Word order & L1 interference

- [ ] Generalize `WordOrderRule` beyond adjective placement.
- [ ] Rules targeting frequent transfer errors between EN/FR/ES.
- [ ] Fixture suite per language pair.

**Exit:** word-order and transfer fixtures pass across languages.

## M4 — Optional AI & hardening

- [ ] `SemanticChecker` implementation behind a feature flag (ONNX).
- [ ] Only ambiguous spans reach L4 (span selection heuristics).
- [ ] Size/perf tuning; WASM build in CI.

**Exit:** AI off by default, opt-in; release build within size/perf targets.
