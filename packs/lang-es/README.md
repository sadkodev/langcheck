# Spanish language pack

- **Code:** `es`
- **Status:** initial

## Contents

- `rules/` — Spanish-specific rule definitions and notes.
- `lexicon/` — dictionaries (git-ignored; fetched by scripts).

## Built-in rules

| Rule id | Kind | Example |
|---|---|---|
| `es/spelling/dia` | Spelling | `dia` → `día` |
| `es/spelling/aqui` | Spelling | `aqui` → `aquí` |
| `es/spelling/asi` | Spelling | `asi` → `así` |
| `es/typography/double-space` | Punctuation | `a  b` → `a b` |

Rule data lives in `crates/langcheck-lang-es/rules/rules.toml`; the pack is in
`crates/langcheck-lang-es`. Contextual accents (`el/él`, `mas/más`, `tu/tú`) are
deferred (see `docs/ROADMAP.md`).

## Licensing

Original rules: MIT OR Apache-2.0.
Dictionary data must be documented here with its license.

## Optional assets

Fetched by `scripts/fetch-assets.sh` (git-ignored), enabled via the `nlprule`
and `hunspell` features:

- `nlprule/` — `es_tokenizer.bin`, `es_rules.bin`, **LGPL-2.1** (derived from
  LanguageTool 5.2). See `nlprule/NOTICE`.
- `lexicon/` — `es_ES.dic`, `es_ES.aff`, **MPL-1.1** (GPL-3.0/LGPL-3.0/MPL-1.1
  triple scheme; langcheck uses MPL-1.1). See `lexicon/NOTICE`.
