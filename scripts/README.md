# Scripts

Helper scripts that fetch optional, license-separated assets. They are **not**
part of the build and never run in the checking path (which stays offline).

## `fetch-assets.sh`

```bash
scripts/fetch-assets.sh          # nlprule + spell dictionaries (EN, ES)
scripts/fetch-assets.sh nlprule  # only nlprule binaries
scripts/fetch-assets.sh spell    # only Hunspell dictionaries
```

Downloads:

| Target | Destination | License |
|---|---|---|
| nlprule `{en,es}_{tokenizer,rules}.bin` | `packs/<lang>/nlprule/` | LGPL-2.1 (derived from LanguageTool 5.2) |
| en_US Hunspell dictionary | `packs/lang-en/lexicon/` | SCOWL permissive |
| es_ES Hunspell dictionary | `packs/lang-es/lexicon/` | GPL-3.0 / LGPL-3.0 / MPL-1.1 (langcheck uses MPL-1.1) |

All downloaded files are git-ignored. Each directory gets a `NOTICE` recording
source and license. French assets (Dicollecte) are planned for M2.

Environment overrides: `NPLRULE_VERSION`, `ASSETS_DIR`.
