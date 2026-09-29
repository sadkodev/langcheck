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

# Everything CI runs.
check: fmt-check lint test
