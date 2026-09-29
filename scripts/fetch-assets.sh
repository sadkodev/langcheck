#!/usr/bin/env bash
#
# Downloads the optional, license-separated data needed by langcheck:
#
#   * nlprule binaries (LGPL-2.1) for EN/ES into packs/<lang>/nlprule/
#   * Hunspell dictionaries into packs/<lang>/lexicon/
#
# Assets are git-ignored and never fetched automatically: the checking path has
# no network access. Run this once, then use `--nlprule` / `--spell`.
#
# Usage:
#   scripts/fetch-assets.sh [nlprule] [spell] [all]
#
# Environment:
#   NPLRULE_VERSION   nlprule release tag (default: 0.6.4)
#   ASSETS_DIR        destination root (default: the repository's packs/)

set -euo pipefail

NPLRULE_VERSION="${NPLRULE_VERSION:-0.6.4}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ASSETS_DIR="${ASSETS_DIR:-$ROOT/packs}"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

log() { printf '[fetch-assets] %s\n' "$*"; }

need() {
    if ! command -v "$1" >/dev/null 2>&1; then
        printf 'error: required command not found: %s\n' "$1" >&2
        exit 1
    fi
}

download() {
    # download <url> <dest>
    local url="$1" dest="$2"
    log "downloading $(basename "$url")"
    if command -v curl >/dev/null 2>&1; then
        curl --fail --location --silent --show-error "$url" --output "$dest"
    elif command -v wget >/dev/null 2>&1; then
        wget --quiet "$url" --output-document="$dest"
    else
        printf 'error: need curl or wget\n' >&2
        exit 1
    fi
}

fetch_nlprule() {
    need gzip
    local base="https://github.com/bminixhofer/nlprule/releases/download/${NPLRULE_VERSION}"
    local lang file gz out
    for lang in en es; do
        out="$ASSETS_DIR/lang-$lang/nlprule"
        mkdir -p "$out"
        for file in tokenizer rules; do
            gz="$TMP_DIR/${lang}_${file}.bin.gz"
            download "$base/${lang}_${file}.bin.gz" "$gz"
            gzip --decompress --stdout "$gz" > "$out/${lang}_${file}.bin"
        done
        cat > "$out/NOTICE" <<EOF
nlprule binaries (${lang}_tokenizer.bin, ${lang}_rules.bin)
Source: https://github.com/bminixhofer/nlprule (release ${NPLRULE_VERSION})
These binaries are derived from LanguageTool 5.2 and are licensed under the
GNU Lesser General Public License v2.1 (LGPL-2.1). They are isolated under
packs/ and never copied into crates/. See docs/LICENSING.md.
EOF
        log "nlprule ${lang}: $(ls -1 "$out" | tr '\n' ' ')"
    done
}

fetch_spell() {
    local base="https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries"
    local lang out
    for lang in en es fr; do
        out="$ASSETS_DIR/lang-$lang/lexicon"
        mkdir -p "$out"
        case "$lang" in
            en)
                download "$base/en/index.dic" "$out/en_US.dic"
                download "$base/en/index.aff" "$out/en_US.aff"
                cat > "$out/NOTICE" <<'EOF'
en_US Hunspell dictionary (en_US.dic, en_US.aff)
Source: https://github.com/wooorm/dictionaries (from SCOWL)
The English dictionaries come from SCOWL and are distributed under the SCOWL
permissive license (see the upstream license file). Isolated under packs/.
EOF
                ;;
            es)
                download "$base/es/index.dic" "$out/es_ES.dic"
                download "$base/es/index.aff" "$out/es_ES.aff"
                cat > "$out/NOTICE" <<'EOF'
es_ES Hunspell dictionary (es_ES.dic, es_ES.aff)
Source: https://github.com/wooorm/dictionaries (LibreOffice/Apache OpenOffice)
Licensed under a disjunctive triple scheme; langcheck uses the MPL-1.1 option
(GPL-3.0 OR LGPL-3.0 OR MPL-1.1). Isolated under packs/.
EOF
                ;;
            fr)
                download "$base/fr/index.dic" "$out/fr_FR.dic"
                download "$base/fr/index.aff" "$out/fr_FR.aff"
                cat > "$out/NOTICE" <<'EOF'
fr_FR Hunspell dictionary (fr_FR.dic, fr_FR.aff)
Source: https://github.com/wooorm/dictionaries (Grammalecte, Olivier R.)
License: MPL-2.0 (Mozilla Public License 2.0).
See https://grammalecte.net/. Isolated under packs/.
EOF
                ;;
        esac
        log "dictionary ${lang}: $(ls -1 "$out" 2>/dev/null | tr '\n' ' ')"
    done
}

if [ "$#" -eq 0 ]; then
    set -- all
fi

for target in "$@"; do
    case "$target" in
        nlprule) fetch_nlprule ;;
        spell) fetch_spell ;;
        all) fetch_nlprule; fetch_spell ;;
        *) printf 'error: unknown target: %s\n' "$target" >&2; exit 2 ;;
    esac
done

log "done. Assets live under $ASSETS_DIR and are git-ignored."
