# French language pack

- **Code:** `fr`
- **Status:** initial

## Contents

- `rules/` — French-specific rule definitions and notes.
- `lexicon/` — dictionaries (git-ignored; fetched by scripts).

## Built-in rules

| Rule id | Kind | Example |
|---|---|---|
| `fr/typography/double-space` | Punctuation | `a  b` → `a b` |

## Planned (M2)

- French tokenizer/POS (élision, apostrophes, accents).
- Typography: non-breaking space before `; : ! ?`.
- Accent and homophone rules.
- Spell dictionary from Dicollecte.

## Licensing

Original rules: MIT OR Apache-2.0.
French lexical data (Dicollecte, Wiktionary, OpenLexicon/Remède) is CC BY-SA /
MPL / GPL depending on the source; document it here when added.
