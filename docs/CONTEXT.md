# Context & handoff

This document is the **knowledge base** gathered while designing `langcheck`.
It records *what we know*, *what we verified*, *what we decided* and *where every
fact came from*, so a new contributor or agent can continue without re-doing the
research.

> Read this before [`ARCHITECTURE.md`](ARCHITECTURE.md), [`PRD.md`](../PRD.md) and
> [`ROADMAP.md`](ROADMAP.md).

---

## 1. Mission recap

`langcheck` is a fast, multi-language, offline-first **natural-language linter**
(spelling, punctuation, grammar, word order) with an **optional AI layer only for
semantics**. First languages: **EN, FR, ES**.

Positioning:

- Not a replacement for LLMs; the deterministic niche LLMs cannot guarantee
  (offline, private, explainable, deterministic, fast).
- The opposite philosophy of Grammarly (cloud/opaque) and the fast/multilingual
  complement to LanguageTool (heavy) and Harper (English-only).

---

## 2. Prior art: what each project is

### 2.1 Harper (Automattic)

- **License:** Apache-2.0. **Language:** Rust → WebAssembly. **Scope:** English only.
- **`harper-core`**: tokenize + POS ("Brill") + lemma + linters. Types:
  `Document`, `Parser`, `Linter`, `ExprLinter`, `PatternLinter`.
- **Rules formats (five):**
  1. Rust linters in `harper-core/src/linting/*.rs`.
  2. Phrase maps in `phrase_corrections/mod.rs` and
     `phrase_set_corrections/mod.rs`.
  3. Proper-noun rules: `harper-core/proper_noun_rules.json`.
  4. **Weir** DSL (`.weir`) under `harper-core/src/linting/weir_rules`.
  5. Curated dictionary: `harper-core/dictionary.dict` + `annotations.json`.
- **`dictionary.dict` format:** `Word/PROPERTIES`, e.g. `Berlin/ONSg>Z`.
  `annotations.json` has `affixes` (prefix/suffix expansion with
  `condition`/`remove`/`add`, `cross_product`, `target`, `base_metadata`) and
  `properties` (letter → metadata: `noun`, `verb`, `adjective`, `adverb`,
  `determiner`, `pronoun`, dialects, ...).
- **Weir** supports sequences `()`, alternatives `[]`, filters `<>`, UPOS tags,
  `PROG`, exceptions `!`, wildcards `*`, references `@`, `test`/`allows`.
- **`harper.js`** (npm, v2.10.0): `WorkerLinter` (offline, non-blocking) and
  `LocalLinter`; `binaryInlined` / `slimBinary`; API: `lint`, `applySuggestion`,
  `importWords`, `ignoreLint(s)`, `exportIgnoredLints`, `LintConfig`,
  `getStructuredLintConfig`. `Lint` exposes `message()`, `span()`,
  `lint_kind()`, `suggestions()`. Suggestion kinds: Replace/Remove/InsertAfter.
- **`LintKind`** enum includes `WordOrder`, `WordChoice`, etc.
- **Known gaps:** no word-order rule ships (`the car blue` is *not* caught);
  gender metadata (`♂`/`♀`) is marked *"not yet implemented"*; no language
  agnosticism (English lexer, English dialects enum).

### 2.2 LanguageTool

- **License:** core **LGPL-2.1+**; premium & the ~16 GB n-gram dataset are *not*
  under the free core. **Language:** Java/JVM. **Scope:** 30+ languages, **French
  is mature**.
- Hybrid engine: hand-written rules (Java/XML) + optional statistical n-grams.
- Self-hostable; HTTP API `POST /v2/check` (this is what Remède calls).
- **Use for langcheck:** best open corpus of French rules + tests to *inspire*
  original rules; benchmark oracle. Do **not** copy LGPL data into `crates/`.

### 2.3 nlprule

- **License:** code MIT/Apache-2.0; the compiled rule binaries (`*.bin`) are
  **LGPL-2.1** (derived from LanguageTool 5.2); linked per LGPL §6(a).
- **Language:** pure Rust, WebAssembly-capable. **Scope:** **EN, DE, ES**
  (Spanish experimental). ~3725 EN grammar rules, ~2970 DE.
- Pipeline: sentence segmentation, POS tagging, lemmatization, chunking,
  disambiguation, GEC.
- Example: `rules.correct("He wants that you send him an email.")` →
  `"He wants you to send him an email."`.
- **Decision:** langcheck is **nlprule-first** for EN/ES (M1) instead of building
  the tokenizer/POS/rules from scratch. FR must be built separately (M2).
- **M1 integration (done):** nlprule lives in the optional `langcheck-nlprule`
  crate behind the `nlprule` feature, using the pure-Rust `regex-fancy` backend
  (no oniguruma C dependency, so it builds on Windows and wasm32). Assets are
  fetched by `scripts/fetch-assets.sh` into `packs/<lang>/nlprule/` (LGPL-2.1,
  git-ignored). `--nlprule` / `--assets` on the CLI; missing assets degrade to a
  no-op.

---

## 3. Remède: data inventory (candidate source for the FR pack)

Remède is a free French dictionary app, license **CECILL-2.1**. Its corrector is
**not local**: it delegates to a hosted LanguageTool
(`app/src/views/CorrectionView.vue:280` → `remede-corrector.camarm.fr/v2/check`).
**Therefore Remède contains zero grammar rules.** Its value to us is **lexical
data**.

### 3.1 `data/drime.db` (present, ~7.4 MB) — the valuable one

Derived from OpenLexicon/Drime. Table `words`:

| column | meaning | example |
|---|---|---|
| `word` | inflected form | `abaissaient` |
| `phon` | pronunciation in a **custom X-SAMPA-like alphabet** | `abEsE` |
| `orig` | `POS\|lemma` list | `VER\|abaisser` |
| `freq` | frequency | `1148.5` |
| `min_nsyl` / `max_nsyl` | syllables | `3` / `3` |
| `word_end` / `phon_end` | ending | `ent` / `E` |
| `elidable` | elision (`l'`, `d'`) | `1` |
| `feminine` | feminine form | `0` |

- **Verified counts:** 125,733 rows; 125,633 distinct words.
- **POS distribution (first token of `orig`):** VER 56621, NOM 40645, ADJ 26150,
  ADV 1745, ONO 169, ADJ:num 114, AUX 80, PRE 47, PRO:per 28, ADJ:pos 26,
  ADJ:ind 26, PRO:ind 17, PRO:int 14, CON 13, PRO:dem 12, MISC 8, ART:def 8,
  ADJ:int 4, ADJ:dem 4, ART:ind 2.
- **Phon alphabet is NOT IPA:** `#`=ɑ̃, `$`=ɔ̃, `@`=ə, `9`=œ, `E`=ɛ, `R`=ʁ,
  `Z`=ʒ, `S`=ʃ. Use it for elision/liaison, **not** for standard IPA output.

### 3.2 Other Remède resources

| Path | Size | Notes |
|---|---|---|
| `data/fr/words.txt` | 10.6 MB | `;`-separated word list |
| `data/fr/IPA.txt` | 25.7 MB | 1,345,814 lines `word\tipa` |
| `data/fr/ipa.json` | 43.6 MB | `word → ipa` |
| `data/wordlist-wiktionaire-fr.txt` | 12.4 MB | plain list |
| `data/wordlist-Words-CC0-1.0.txt` | 2.8 MB | plain list |
| `data/custom_words.json` | 5 KB | ~1 curated entry (`remède`), full doc |
| `data/fiches/*.md` | 2 files | grammar **prose**, not machine rules |
| `data/remede.db` | **absent** | git-ignored + Git LFS. Schema below |

`data/remede.db` schema (absent locally; regenerate to use):

```sql
CREATE TABLE dictionary (
  word TEXT, indexed TEXT, phoneme TEXT, nature TEXT,
  syllables INT, min_syllables INT, max_syllables INT,
  elidable BOOLEAN, feminine BOOLEAN, document TEXT
);
CREATE TABLE sources (identifier TEXT, label TEXT, url TEXT);
```

- `document` is a Remède JSON (schema: `data/remede.schema.json`): `synonyms`,
  `antonyms`, `etymologies`, `definitions[]{gender,nature,explanations,examples}`,
  `plurals[]{label,singular,plural}`, `sources`, `phoneme`, `pronunciation`,
  `conjugations{mode{temps{sujet}}}`.
- `nature` enum: LETTRE, LOC, VER, NOM, ADJ, ADV, PRO, CON, ONO.
- Generators: `scripts/generate.py` (+ `generate.en.py`), `add_word.py`,
  `check_validity.py`, `check_wordlist.py`, `pre_generate_ressources.py`.

### 3.3 Remède → langcheck FR mapping (planned)

| Remède | langcheck / Harper-like target |
|---|---|
| `drime.orig` POS | `langcore::Pos` tags / FR pack POS lists |
| `drime.word` | lexicon entries |
| `drime.orig` lemma | lemmatization |
| `drime.feminine` | gender metadata (FR pack) |
| `drime.elidable` | elision rules (`l'`, `d'`, `qu'`) |
| `drime.freq` | ranking / suggestion priority |
| `words.txt` + IPA + wordlists | spell dictionary (Dicollecte preferred) |
| `remede.db` `conjugations`/`plurals` | morphology data (if regenerated) |

> The actual export tooling (Remède → FR pack) is **not built yet**; it is a
> candidate task for M2. If built inside Remède it should live in that repo and
> emit files consumed here.

---

## 4. The word-order problem (why langcheck exists)

`the car blue` → `the blue car` is a **syntactic word-order** error, not semantic.

- Names: *word order error* / *adjective placement*; classic error taxonomy
  **misordering** (vs omission/addition/misformation); cause **L1 interference /
  language transfer**; detection field **GEC/GED**, subtype **word order (WO)**;
  Harper's label `LintKind::WordOrder`.
- Reachable with POS + lexicon rules (no AI). Implemented in
  [`crates/langcheck-rules/src/word_order.rs`](../crates/langcheck-rules/src/word_order.rs).
- **Semantics** (meaning) is the only thing that needs L4/AI.

---

## 5. Layer model

```text
L0 tokenize/segment ─ L1 spell ─ L2 punctuation/style ─ L3 grammar/POS/word-order ─ L4 AI (optional)
       μs                μs              μs                    μs-ms                     10-100ms
```

AI runs **only on selected spans**, never on the whole document.

---

## 6. Library shortlist (verified on crates.io)

| Need | Crate | License | Notes |
|---|---|---|---|
| GEC rules + tokenizer/POS/lemma | `nlprule` + `nlprule-build` | MIT/Apache (bin LGPL) | EN/DE/ES, WASM |
| POS/deps multi-language | `udpipe-rs` | MPL (models vary) | FR/EN/ES, UD |
| Spell check | `spellbook` | MPL-2.0 | Hunspell, `no_std`, Helix |
| Spell check (alt) | `zspell` | non-standard | FFI Hunspell, unstable |
| Fast multi-pattern | `daachorse` | MIT/Apache | double-array Aho-Corasick |
| Lexicon / fuzzy | `fst` | Unlicense/MIT | compact FST |
| Unicode | `unicode-segmentation`, `unicode-normalization` | MIT/Apache | |
| Language detection | `lingua` | Apache-2.0 | 75 languages |
| On-device AI | `ort` (ONNX), `candle`, `tokenizers` | MIT/Apache | feature-gated |
| Parallelism | `rayon` | MIT/Apache | per sentence |
| CLI / serde / bench | `clap`, `serde`, `criterion` | MIT/Apache | already in use |

Currently in the workspace: `serde`, `serde_json`, `thiserror`, `anyhow`, `clap`,
`unicode-segmentation`, `unicode-normalization`, `daachorse` (declared),
`criterion`. `nlprule`/`spellbook`/etc. are commented in `Cargo.toml` pending M1.

---

## 7. Licensing matrix (must respect)

| Source | License | Where it may go |
|---|---|---|
| This project's code | MIT OR Apache-2.0 | `crates/` |
| LanguageTool rules | LGPL-2.1 | `packs/` only, isolated + notice |
| nlprule binaries | LGPL-2.1 (code MIT/Apache) | linked dynamically |
| Hunspell dicts (Dicollecte, SCOWL, ...) | varies (MPL/LGPL/...) | `packs/<lang>/lexicon/` |
| Wiktionary / kaikki | CC BY-SA | data packs + attribution |
| OpenLexicon / Remède `drime.db` | CC BY-SA 4.0 / GPL-v3 | data packs + attribution |
| Universal Dependencies | CC BY-SA / CC BY | data packs + attribution |

Rule: never copy LGPL/CC BY-SA content into `crates/`. See
[`LICENSING.md`](LICENSING.md).

---

## 8. Decisions already made (and defaults open to change)

1. **Repo** lives outside Remède (`/home/sadko/Workspace/langcheck`).
2. **Name**: binary `lang-check`, crates `langcheck*`, core `langcore`.
3. **License**: `MIT OR Apache-2.0`.
4. **Engine strategy**: nlprule-first for EN/ES; custom work for FR.
5. **Languages**: EN, FR, ES.
6. **Layers**: L0–L4, AI feature-gated and off by default.
7. **CLI output**: `text`, `json` (schema `schemas/diagnostic.schema.json`),
   `sarif` 2.1.0.
8. **No `unsafe`**; determinism required in the checking path.

Open questions: repo hosting/org; AI model (local ONNX vs API); whether to ship an
LGPL FR rule pack.

---

## 9. Current repo state (baseline)

- Workspace builds, `cargo test --workspace` green, `clippy -D warnings` clean,
  `cargo fmt --check` clean. **MSRV 1.88** (raised from 1.75 by `lingua`'s
  let-chains and `indexmap`/`hashbrown` 0.17); verified with `cargo +1.88.0`.
- **Architecture refactor done:** `LanguageId` is now an **open** id (newtype
  over a code), language data moved out of `langcore`/`langcheck-rules` into
  per-language crates. New crates: `langcheck-lang` (trait `LanguagePack`,
  `PackRegistry`, TOML rule DSL, `lingua` detection), `langcheck-lang-{en,fr,es}`,
  `langcheck-langs` (aggregator), `langcheck-eval` (E2E harness). Adding a
  language = new crate + pack, no core edit.
- Rules are **data-driven** (`[[phrase]]`/`[[token]]`/`[[pattern]]` TOML,
  `include_str!`) plus Rust custom rules for context (FR élision, `a`→`à`).
- **M1 done (feature-gated):** `langcheck-nlprule` (EN/ES GEC via the `nlprule`
  feature, `regex-fancy`, LGPL assets from `packs/<lang>/nlprule/`), Hunspell
  spell checking (`langcheck-spell/hunspell` via `spellbook`), valid SARIF,
  criterion bench (`crates/langcheck-langs/benches/pipeline.rs`),
  L1-interference fixtures, `scripts/fetch-assets.sh`.
- **M2 (FR) started:** Grammalecte FR dictionary (MPL-2.0) + FR accent/élision
  rules; nlprule does not support French.
- **E2E:** `cargo run -p langcheck-eval -- --corpus tests/corpus` reports
  P/R/F1 per language (rules + optional Hunspell).
- Stubs: `langcheck-ai` (no-op), `langcheck-wasm` (`check_to_json`).
- **Gotcha fixed:** the tagger must be language-aware, or FR/EN closed-class
  words collide (e.g. French conjunction *car* mis-tagged `car` as `Cconj` in
  English). Each pack now owns its tagger.

### Command cheatsheet

```bash
cargo run -p langcheck-cli -- "the car blue"
cargo run -p langcheck-cli -- --lang fr "c'est tres bien"
cargo run -p langcheck-cli -- --lang es "el dia esta aqui"
cargo run -p langcheck-cli -- --format sarif "the car blue"
cargo run -p langcheck-cli -- -i            # interactive REPL (:help, :lang, :status, :quit)
just check   # fmt-check + clippy + test

# Optional backends (fetch assets first)
scripts/fetch-assets.sh
cargo run -p langcheck-cli --features "nlprule hunspell" -- --nlprule --spell "She was not been here"
cargo bench -p langcheck-langs -- --test          # L0–L3 smoke
cargo run -p langcheck-eval -- --corpus tests/corpus   # E2E P/R/F1
```

---

## 10. Primary sources (external)

- Harper: <https://github.com/Automattic/harper> · docs <https://writewithharper.com/docs>
  · `harper.js` <https://www.npmjs.com/package/harper.js>
- LanguageTool: <https://github.com/languagetool-org/languagetool> · <https://languagetool.org>
- nlprule: <https://github.com/bminixhofer/nlprule>
- Hunspell dictionaries: Dicollecte (FR) <https://www.dicollecte.org>, SCOWL (EN)
  <http://wordlist.aspell.net>, hunspell-es (ES)
- Universal Dependencies: <https://universaldependencies.org>
- OpenLexicon: <http://www.lexique.org> · Drime: <https://a3nm.net/git/drime>
- Wiktionary dumps: <https://kaikki.org>
- Remède: <https://github.com/camarm-dev/remede>

---

## 11. Suggested next tasks for a new agent

1. **M2 follow-up**: FR lexicon import tooling (OpenLexicon / Remède) with
   provenance; consider Dicollecte instead of Grammalecte if a different license
   is desired. Consider `udpipe-rs` for a better FR tagger (note MSRV 1.85).
2. **M3**: generalize `WordOrderRule` to ES; broaden transfer-error rules and
   expand `tests/fixtures/l1_interference.json` (EN→FR/ES too).
3. **M4**: `SemanticChecker` behind the `onnx` feature, span-scoped.
4. **Eval**: grow `tests/corpus/*.jsonl` and make CI assert a minimum F1; add
   false-positive cases for each language.
5. **Packaging**: keep `langcheck-langs` as the only crate the CLI depends on
   for language wiring; add new packs there.
