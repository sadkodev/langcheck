# Product Requirements Document — langcheck

- **Status:** Draft / PoC
- **Owner:** langcheck contributors
- **Last updated:** 2026-09-29

## 1. Problem

Existing proofreaders are either expensive/proprietary (Grammarly), heavy
(LanguageTool: JVM + ~16 GB n-grams), monolingual (Harper: English only), or
cloud-only and opaque. There is no fast, offline, explainable **multi-language**
linter that runs on-device and uses AI only for semantics.

## 2. Goals

- **G1.** Deterministic, explainable checking (spelling, punctuation, grammar, word order).
- **G2.** Multi-language from day one: **EN, FR, ES**.
- **G3.** Fast: L0–L3 end-to-end **< 10 ms** for an average sentence; WASM-capable.
- **G4.** Offline & private by default.
- **G5.** Extensible: adding a language = adding a pack, with no core change.
- **G6.** AI is optional and scoped to semantics/fluency (L4), never required.

## 3. Non-goals (v0)

- Full semantic understanding / world knowledge.
- Replacing LLMs for rewriting.
- GUI or editor plugins (v0 ships a CLI + library only).
- Languages beyond EN/FR/ES.

## 4. Users & use cases

- **Developers** integrating a checker into apps, editors or CI (library/CLI/SARIF).
- **Writers** needing offline proofreading.
- **Bilingual users** with L1-interference errors (`the car blue`).

## 5. Functional requirements

| ID | Requirement | Priority |
|---|---|---|
| F1 | CLI `lang-check "<text>"` with `text`/`json`/`sarif` output | P0 |
| F2 | Language detection or `--lang` override | P0 |
| F3 | Spell checking per language | P0 |
| F4 | Rule engine: phrase rules + POS patterns | P0 |
| F5 | Word-order rule (`DET NOUN ADJ` → `DET ADJ NOUN`) | P0 |
| F6 | Stable `Diagnostic` schema (rule, span, message, suggestions, kind, engine) | P0 |
| F7 | Library API usable without the CLI | P0 |
| F8 | Optional L4 AI semantic pass (`--ai`) | P2 |
| F9 | WASM build | P3 |

## 6. Non-functional requirements

- **Performance:** < 10 ms median per sentence (L0–L3); measured with `criterion`.
- **Size:** CLI binary small; dictionaries loaded lazily / not embedded by default.
- **Determinism:** identical input ⇒ identical output.
- **Portability:** Linux, macOS, Windows, `wasm32-unknown-unknown`.
- **Licensing:** permissive core; copyleft rule data isolated in packs.

## 7. Architecture

Five layers, L0–L4 (see [`docs/ARCHITECTURE.md`](ARCHITECTURE.md)). `langcore`
holds the traits and the output contract; each `packs/<lang>` implements them.
Reuse `nlprule` for EN/ES rules; build FR from LanguageTool XML and/or own rules.
The AI layer (`ort`/`candle`) sits behind a feature flag.

## 8. Milestones

- **M0 — Foundation.** Workspace, `langcore` traits, CLI skeleton, JSON schema. ✅
- **M1 — EN/ES rules.** Integrate `nlprule` + `spellbook`; SARIF; benchmarks.
- **M2 — FR pack.** Tokenizer/POS (UDPipe/UD) + Dicollecte spell + initial rules.
- **M3 — Word order & L1 interference.** Rules + tests across EN/FR/ES.
- **M4 — Optional AI + hardening.** Semantic layer, performance and size work.

## 9. Success metrics

- 100% of `the car blue`-style fixtures pass.
- False-positive rate below an agreed threshold per language on a curated corpus.
- < 10 ms median per sentence in the CI benchmark.

## 10. Risks

- **FR support in `nlprule` is absent** → custom work (schedule risk, mitigations in M2).
- **Licensing conflicts** (LGPL rules, CC BY-SA data) → isolation strategy.
- **WASM size/perf** → lazy packs, `opt-level` tuning.

## 11. Open questions

- Hosting/org for the repository.
- AI model choice (local ONNX vs API).
- Whether to ship an LGPL French rule pack.

## 12. References

- Research knowledge base & handoff: [`docs/CONTEXT.md`](docs/CONTEXT.md).
- Architecture: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).
- Roadmap: [`docs/ROADMAP.md`](docs/ROADMAP.md).
- Licensing: [`docs/LICENSING.md`](docs/LICENSING.md).
