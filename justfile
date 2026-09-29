# Tasks for langcheck. Requires https://github.com/casey/just

default:
    @just --list

build:
    cargo build --workspace

test:
    cargo test --workspace

lint:
    cargo clippy --workspace --all-targets -- -D warnings

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

# Try the CLI on a canonical example.
demo:
    cargo run -p langcheck-cli -- "the car blue"

# JSON output.
demo-json:
    cargo run -p langcheck-cli -- --format json "the car blue"

# Spell check demo.
demo-spell:
    cargo run -p langcheck-cli -- --spell "teh car"

# Interactive session.
demo-interactive:
    cargo run -p langcheck-cli -- -i

# Interactive session with the optional nlprule + Hunspell backends.
# Fetch assets first: just assets
demo-interactive-full:
    cargo run -p langcheck-cli --features "nlprule hunspell" -- --spell --nlprule -i

# Everything CI runs.
check: fmt-check lint test

# Fetch optional nlprule + Hunspell assets (git-ignored).
assets:
    bash scripts/fetch-assets.sh

# Test including the optional backends.
test-all:
    cargo test --workspace --features "langcheck-cli/nlprule langcheck-cli/hunspell langcheck-spell/hunspell langcheck-nlprule/nlprule"

# L0–L3 benchmark smoke.
bench:
    cargo bench -p langcheck-langs -- --test

# End-to-end evaluation over the curated corpus (rules only).
eval:
    cargo run -p langcheck-eval -- --corpus tests/corpus

# End-to-end evaluation including the Hunspell layer.
eval-hunspell:
    cargo run -p langcheck-eval --features hunspell -- --corpus tests/corpus
