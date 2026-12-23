set lazy
set default-list
set ignore-comments

# The demo app: `just demo <recipe>`, or `just <recipe>` in demo/.
mod demo

# Run the CI jobs.
ci: fmt clippy test doc audit deny demo::test demo::build
    #!/usr/bin/env bash
    set -euo pipefail
    if ! devenv processes status demo:serve >/dev/null 2>&1; then
        devenv up -d demo:serve
        trap 'devenv down' EXIT
    fi
    devenv processes wait
    devenv shell -- just demo e2e

# Check formatting.
fmt:
    cargo fmt --all --check

# Run clippy.
clippy:
    cargo clippy --workspace --all-targets --all-features --locked -- --deny warnings

# Run the native test suite.
test:
    cargo test --workspace --all-features --locked

# Build the documentation.
[env("RUSTDOCFLAGS", "--deny warnings")]
doc:
    cargo doc --workspace --all-features --no-deps --locked

# Audit Cargo.lock for vulnerable crates.
audit:
    cargo audit

# Check dependency advisories, bans, licenses and sources.
deny:
    cargo deny --workspace --all-features --locked check
