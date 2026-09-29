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

- [x] Integrate [`nlprule`](https://github.com/bminixhofer/nlprule) for EN/ES GEC.
- [x] Adopt [`spellbook`](https://github.com/helix-editor/spellbook) + Hunspell dicts.
- [x] SARIF output validated against the spec.
- [x] `criterion` benchmarks wired into CI (smoke).
- [x] L1-interference fixtures (fr→en, es→en).

**Exit:** EN/ES curated corpus checked with an agreed false-positive rate; median
sentence < 10 ms.

> nlprule and Hunspell are **feature-gated and off by default**; assets are
> fetched explicitly with `scripts/fetch-assets.sh`. Baseline L0–L3 is ~2–3 µs
> per sentence (see `cargo bench -p langcheck-langs`).

## M2 — French pack

- [x] Tokenizer/POS for French (élision, apostrophes, accents) — own heuristic
  tagger in `langcheck-lang-fr`.
- [x] Spell dictionary (Grammalecte) with a download script.
- [x] Initial FR rules: accents (`tres`, `ete`, `voila`, `ca`), élision
  (`le ami` → `l'ami`, aspirated-h aware), contextual `a` → `à`, homophones
  (`et/est`, `ses/c'est`, `son/sont`, `ou/où`), typography (NBSP before `;:!?`).
- [ ] Lexicon import tooling (e.g. OpenLexicon / Remède) with provenance.

**Exit:** `lang-check --lang fr` covers the initial FR rule set with tests.

## M3 — Word order & L1 interference

- [x] Rules targeting frequent transfer errors between EN/FR/ES (EN adjective
  placement; EN contractions/homophones; FR élision/accents/homophones).
- [ ] Generalize `WordOrderRule` beyond adjective placement (ES word order).
- [x] Fixture suite per language (`tests/fixtures/{en_word_order,fr_rules,es_rules}.json`).
- [x] Evaluation harness with `--min-f1` gate (`langcheck-eval`), corpus in
  `tests/corpus/`.

**Exit:** word-order and transfer fixtures pass across languages.

## M4 — Optional AI & hardening

- [ ] `SemanticChecker` implementation behind a feature flag (ONNX).
- [ ] Only ambiguous spans reach L4 (span selection heuristics).
- [ ] Size/perf tuning; WASM build in CI.

**Exit:** AI off by default, opt-in; release build within size/perf targets.

> nlprule is kept out of the WASM build by design: the `nlprule` feature is off
> by default, so the `wasm32` job stays lean and dependency-light.
