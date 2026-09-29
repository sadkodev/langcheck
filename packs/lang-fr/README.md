# French language pack

- **Code:** `fr`
- **Status:** active

## Contents

- `rules/` — French-specific rule definitions (data-driven TOML).
- `lexicon/` — Hunspell dictionary (git-ignored; fetched by scripts).

## Built-in rules

| Rule id | Kind | Example |
|---|---|---|
| `fr/spelling/tres` | Spelling | `tres` → `très` |
| `fr/spelling/ete` | Spelling | `ete` → `été` |
| `fr/spelling/voila` | Spelling | `voila` → `voilà` |
| `fr/spelling/ca` | Spelling | `ca` → `ça` |
| `fr/spelling/a-à` | Spelling | `a Paris` → `à Paris` |
| `fr/grammar/elision` | Grammar | `le ami` → `l'ami` |
| `fr/typography/double-space` | Punctuation | `a  b` → `a b` |

Rule data lives in `crates/langcheck-lang-fr/rules/rules.toml`; contextual rules
(élision, `a`→`à`) live in `crates/langcheck-lang-fr/src/elision.rs`.

## Optional assets (M2)

Fetched by `scripts/fetch-assets.sh` (git-ignored), enabled via the `hunspell`
feature:

- `lexicon/` — `fr_FR.dic`, `fr_FR.aff`, **MPL-2.0** (Grammalecte, Olivier R.).
  See `lexicon/NOTICE`.

nlprule does **not** support French; FR grammar is built from our own rules.

## Licensing

Original rules: MIT OR Apache-2.0.
French lexical data (Grammalecte) is **MPL-2.0**; documented in `lexicon/NOTICE`.
