# Justfile

fmt:
    cargo +nightly fmt --all

clippy:
    cargo +nightly clippy --locked --all-targets -- -D warnings

check: clippy test
    cargo fmt --all -- --check
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --document-private-items

test:
    cargo test --locked --all-targets

# Check dependencies for advisories, licenses, and sources. Needs network access.
deny:
    cargo deny --locked check

# Check everything in Cargo.lock for advisories. Needs network access.
audit:
    cargo audit --deny warnings

build:
    cargo build --release --locked

# Preview with `cargo release <level>`, which is a dry run.
release level:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo release {{level}} --no-confirm --execute
    tag=$(git describe --exact-match)
    git cat-file -p "$tag" | grep -q 'BEGIN SSH SIGNATURE'
    git cliff --latest --strip all | gh release create "$tag" --title "$tag" --notes-file - --verify-tag
