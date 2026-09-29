# English language pack

- **Code:** `en`
- **Status:** active

## Contents

- `rules/` — English-specific rule definitions and notes.
- `lexicon/` — dictionaries (git-ignored; fetched by scripts).

## Built-in rules

| Rule id | Kind | Example |
|---|---|---|
| `en/word-order/adjective-placement` | WordOrder | `the car blue` → `the blue car` |
| `en/grammar/homophones` | Grammar | `your welcome` → `you're welcome` |
| `en/spelling/doesnt` … | Spelling | `doesnt` → `doesn't` (contractions) |
| `en/typography/double-space` | Punctuation | `a  b` → `a b` |
| `en/typography/space-before-punct` | Punctuation | `Wait !` → `Wait!` |

The pack lives in `crates/langcheck-lang-en` (tagger, word-order + homophones);
the typography/contraction rules are data-driven in
`crates/langcheck-lang-en/rules/rules.toml`.

## Licensing

Original rules: MIT OR Apache-2.0.

Optional assets (fetched by `scripts/fetch-assets.sh`, git-ignored):

- `nlprule/` — `en_tokenizer.bin`, `en_rules.bin`, **LGPL-2.1** (derived from
  LanguageTool 5.2). See `nlprule/NOTICE`.
- `lexicon/` — `en_US.dic`, `en_US.aff`, SCOWL permissive. See `lexicon/NOTICE`.
