set ignore-comments := true

# The dioxus-daisyui-components revision the demo's vendored components come from.
daisyui_components_rev := "706c7a0916b7a6450cd90c059a7395a47672ddbc"

# List the recipes.
[private]
default:
    @just --list --unsorted

# Run the CI jobs (the demo's included; deploying it is not).
ci: fmt clippy test package doc demo-test demo-build demo-build-fullstack demo-e2e demo-components-check

# Check formatting.
fmt:
    cargo fmt --all --check

# Run clippy.
clippy:
    cargo clippy --workspace --all-targets --all-features --locked -- --deny warnings

# Run the native test suite.
test:
    cargo test --workspace --all-features --locked

# `cargo publish` without uploading, as the Release workflow packages: catches files missing from
# a package and dev-dependencies that `cargo publish` strips. It skips the `publish = false` crates.
[doc("Build the published crates from their packaged sources.")]
package:
    cargo publish --dry-run --workspace --locked

# Build the documentation, denying rustdoc warnings.
[env("RUSTDOCFLAGS", "--deny warnings")]
doc:
    cargo doc --workspace --all-features --no-deps --locked

# Audit Cargo.lock for vulnerable crates.
audit:
    cargo audit

# Build the demo's stylesheet (Tailwind CSS and daisyUI) into demo/assets.
[working-directory("demo")]
demo-css:
    npm ci
    npm run build

# Run the demo's native tests (the examples' server-rendered markup).
[working-directory("demo")]
demo-test: demo-css
    cargo test --locked --features server

# Build the demo the way it deploys into demo/dist: the web SPA (dist/public, the Worker's static
# assets) and the Cloudflare Worker (dist/worker, the `/api/*` routes).
[doc("Build the demo's Cloudflare Worker bundle.")]
[working-directory("demo")]
demo-build: demo-css
    rm -rf dist
    dx bundle --release --platform web --fullstack false --debug-symbols false --out-dir dist
    worker-build --release --out-dir dist/worker . --no-default-features --features worker

# Build the native fullstack demo (server functions instead of the Worker's `/api/*` routes) into
# demo/target/fullstack. It does not deploy anywhere: the end-to-end tests run against it.
[doc("Build the native fullstack demo.")]
[working-directory("demo")]
demo-build-fullstack: demo-css
    rm -rf target/fullstack
    dx bundle --release --fullstack true --debug-symbols false --out-dir target/fullstack \
        @client --features fullstack-web

# Drive the built fullstack demo (`just demo-build-fullstack`) through the Playwright suite in
# demo/e2e, in Chromium; arguments go to `playwright test`. The browsers come from the devenv
# shell, at the Playwright version demo/package-lock.json pins. The report lands in
# demo/build/playwright.
[doc("Run the demo's end-to-end tests against the built fullstack demo.")]
[positional-arguments]
[working-directory("demo")]
demo-e2e *args:
    npm ci
    "{{ just_executable() }}" demo-with-server npm exec -- playwright test --config playwright.config.ts "$@"

# Capture every demo page at mobile, tablet and desktop resolutions into demo/build/screenshots,
# from the built fullstack demo (`just demo-build-fullstack`).
[doc("Capture screenshots of the built fullstack demo.")]
[working-directory("demo")]
demo-screenshots:
    npm ci
    "{{ just_executable() }}" demo-with-server node screenshots.mjs

# Serve the built fullstack demo on a local port and run `command` against it, with the demo's
# URL in PLAYWRIGHT_BASE_URL. It fails when the server exits or does not answer within
# `timeout` seconds (DEMO_READY_TIMEOUT overrides it).
[positional-arguments]
[private]
[working-directory("demo")]
demo-with-server +command:
    #!/usr/bin/env bash
    set -euo pipefail

    port="${DEMO_PORT:-8080}"
    url="http://127.0.0.1:$port"
    timeout="${DEMO_READY_TIMEOUT:-60}"

    # Each request is bounded, so a server that accepts connections without answering cannot
    # stall the wait. Any HTTP response counts: the tests wait for the app to hydrate themselves.
    answers() {
        curl --silent --output /dev/null --connect-timeout 2 --max-time 5 "$url"
    }

    # Otherwise the demo server fails to bind, and the command runs against whatever answers.
    if answers; then
        echo "something already answers at $url: stop it, or set DEMO_PORT to a free port" >&2
        exit 1
    fi

    (cd target/fullstack && IP=127.0.0.1 PORT="$port" exec ./server) &
    server=$!
    trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT

    deadline=$((SECONDS + timeout))
    while true; do
        if ! kill -0 "$server" 2>/dev/null; then
            echo "the demo server exited before it answered at $url" >&2
            exit 1
        fi
        if answers; then
            break
        fi
        if ((SECONDS >= deadline)); then
            echo "the demo server did not answer at $url within ${timeout}s" >&2
            exit 1
        fi
        sleep 1
    done

    PLAYWRIGHT_BASE_URL="$url" "$@"

# `dx components add` copies component source into the project instead of adding a crate, so the
# copies under demo/src/components/daisyui go stale as the registry moves without anything failing
# to build. This reinstalls the ones already vendored from the registry at `rev` (bump
# `daisyui_components_rev` to move them forward). The Cargo.toml entries `dx` writes are not kept.
[doc("Reinstall the vendored daisyUI components from the registry.")]
[working-directory("demo")]
demo-components rev=daisyui_components_rev:
    #!/usr/bin/env bash
    set -euo pipefail

    shopt -s nullglob

    module_path=src/components/daisyui

    # The committed copies are the list to reinstall: `dx` records nothing about what it installed,
    # and a second list would only drift from this one.
    components=()
    for dir in "$module_path"/*/; do
        components+=("$(basename "$dir")")
    done
    if ((${#components[@]} == 0)); then
        echo "no components under $module_path to reinstall" >&2
        exit 1
    fi

    # Under target/, on the same filesystem as the component tree, so the swap below is two renames.
    mkdir -p target
    work="$(mktemp -d -p target components.XXXXXX)"
    manifests_saved=false

    # Runs on every exit, failed or interrupted: the manifests go back to what they were, and the
    # component tree is the old one unless the new one is fully in place.
    cleanup() {
        if [[ $manifests_saved == true ]]; then
            cp "$work/Cargo.toml" "$work/Cargo.lock" .
        fi
        if [[ ! -e $module_path && -d $work/previous ]]; then
            mv "$work/previous" "$module_path"
        fi
        rm -rf "$work"
    }
    trap cleanup EXIT
    trap 'exit 129' HUP
    trap 'exit 130' INT
    trap 'exit 143' TERM

    git clone --quiet https://github.com/sagikazarmark/dioxus-daisyui-components "$work/registry"
    git -C "$work/registry" checkout --quiet --detach "{{ rev }}"

    cp Cargo.toml Cargo.lock "$work"
    manifests_saved=true

    # Generated into an empty staging tree, so a file the registry no longer ships does not survive
    # as a copy `dx` never overwrites.
    dx components add --force --path "$work/registry" --module-path "$work/daisyui" "${components[@]}"

    # `dx` writes the module file's component list in an arbitrary order: rustfmt sorts it.
    rustfmt --edition 2024 "$work/daisyui/mod.rs"

    mv "$module_path" "$work/previous"
    mv "$work/daisyui" "$module_path"

# Fail when the vendored daisyUI components are not what the registry produces at
# `daisyui_components_rev`.
[doc("Check the vendored daisyUI components against the registry.")]
demo-components-check: demo-components
    git diff --exit-code -- demo/src/components/daisyui
    test -z "$(git ls-files --others --exclude-standard -- demo/src/components/daisyui)"

# Deploy the built demo (`just demo-build`) to Cloudflare, with CLOUDFLARE_ACCOUNT_ID and
# CLOUDFLARE_API_TOKEN from the environment.
[doc("Deploy the built demo to production.")]
[working-directory("demo")]
demo-deploy:
    wrangler deploy

# Upload the built demo (`just demo-build`) as a preview version under the `pr-<number>` alias,
# without deploying it, and print wrangler's version-upload entry (JSON, with `preview_url` and
# `preview_alias_url`). Needs the same environment as `demo-deploy`.
[doc("Upload the built demo as a pull request preview.")]
[working-directory("demo")]
demo-preview pull_request commit:
    #!/usr/bin/env bash
    set -euo pipefail

    tag="$(cut -c1-7 <<<"{{ commit }}")"
    output="$(mktemp)"
    trap 'rm -f "$output"' EXIT

    WRANGLER_OUTPUT_FILE_PATH="$output" wrangler versions upload \
        --tag "$tag" \
        --message "Preview for PR #{{ pull_request }} ($tag)" \
        --preview-alias "pr-{{ pull_request }}" >&2

    jq --compact-output --exit-status 'select(.type == "version-upload")' "$output"
