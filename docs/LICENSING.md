# Licensing

langcheck is designed so that **permissive code** and **copyleft data** can live
in the same repository without contaminating each other.

## Code

All Rust code in `crates/` is licensed under **MIT OR Apache-2.0**, at your
option. See [`LICENSE-MIT`](../LICENSE-MIT) and
[`LICENSE-APACHE`](../LICENSE-APACHE).

## Rule packs and data

Language resources under `packs/` may carry **different** licenses. Each pack must
document its own terms and provenance.

| Source | Typical license | Placement |
|---|---|---|
| Original rules (this project) | MIT OR Apache-2.0 | anywhere |
| Rules derived from LanguageTool | **LGPL-2.1** | `packs/<lang>/` only, with notice |
| `nlprule` binaries | LGPL-2.1 (code MIT/Apache) | loaded dynamically |
| `spellbook` (Hunspell engine) | **MPL-2.0** | crate dependency (`langcheck-spell`) |
| `lingua` (language detection) | **Apache-2.0** | crate dependency (`langcheck-lang`) |
| Hunspell dictionaries (Dicollecte, SCOWL, ...) | varies (often MPL/LGPL) | `packs/<lang>/lexicon/` |
| Wiktionary / kaikki | CC BY-SA | data packs, with attribution |
| OpenLexicon / Remède (`drime.db`) | CC BY-SA 4.0 / GPL-v3 | data packs, with attribution |
| Universal Dependencies treebanks | CC BY-SA / CC BY | data packs, with attribution |

Concrete sources fetched by `scripts/fetch-assets.sh`:

- **nlprule** `{en,es}_{tokenizer,rules}.bin` — LGPL-2.1, derived from
  LanguageTool 5.2; isolated under `packs/<lang>/nlprule/` with a `NOTICE`.
- **en_US Hunspell** — SCOWL (permissive); `packs/lang-en/lexicon/`.
- **es_ES Hunspell** — GPL-3.0 OR LGPL-3.0 OR MPL-1.1; langcheck uses the
  **MPL-1.1** option; `packs/lang-es/lexicon/`.
- **fr_FR Hunspell** (Grammalecte, Olivier R.) — **MPL-2.0**;
  `packs/lang-fr/lexicon/`.
- **lingua** — Apache-2.0; a crate dependency only (models for EN/FR/ES).

## Rules of thumb

1. **Never** copy LGPL rule XML or CC BY-SA data into `crates/`.
2. Put third-party resources in `packs/` (or `lexicon/`) with a `NOTICE`/`README`
   stating source, license and required attribution.
3. Prefer writing original rules inspired by a source over copying it verbatim.
4. When in doubt, ask before merging.

## Attribution

Every data pack must include the source URL and the license text (or a link) in
its own `README.md` inside the pack directory.
