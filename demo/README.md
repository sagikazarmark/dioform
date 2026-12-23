# dioform demo

A docs-by-example gallery for `dioform`.

## Build targets

The app is the `demo` crate, which builds for three targets via Cargo features:

| Feature         | What it is                                                                           |
| --------------- | ------------------------------------------------------------------------------------ |
| `web`           | Cloudflare-SPA client; reaches the backend by fetching the Worker's `/api/*` routes. |
| `fullstack-web` | Native fullstack client; calls Dioxus server functions directly.                     |
| `server`        | Native fullstack server (SSR + server functions).                                    |

The Cloudflare Worker that serves the `web` build is a separate crate in [`worker/`](worker):
static assets plus the `/api/*` routes.

Cloudflare Workers can't run Dioxus fullstack (server functions pull in Tokio networking paths
that don't compile for Workers), so the Worker reimplements the one server-backed example as a
plain Axum route. `src/signup.rs` keeps the actual rule in one place: the Worker
includes that file by path.

## What it covers

**Basics**: minimal form, a complete happy-path form, all field bindings
(text/textarea/checkbox/select/radio), direct `dioxus-field` integration with the daisyUI
components vendored from the `dioxus-daisyui-components` registry, and parsed inputs
(number/money).

**Validation**: validation modes & triggers, field & form (cross-field) validators, the
whole-form error summary, async & debounced validation, and the `garde` validation adapter.

**Fields & state**: collections (append/insert/remove/move/swap/replace/clear), collection item
validation, file fields, nested structs & composed paths with field-name overrides, reusable
field groups, dirty/touched/blurred/pristine meta with reset/reset_field/reinitialize, listeners
& dependent-field resets, and full form-state snapshot capture/restore.

**Submission**: submit intents (save draft vs publish), managed/browser/progressive submission,
and structured submit errors with stale-error clearing.

**Server**: fullstack server-function validation via `dioform-fullstack`.

**Realistic forms**: signup, checkout (conditional shipping), invoice (repeatable line items),
and a nested project planner, combining several features per page.

## Prerequisites

The root devenv shell supplies Rust, the `wasm32-unknown-unknown` target, npm, a
wasm-capable LLVM Clang, `just`, `dx`, `wasm-bindgen`, `worker-build` and Wrangler at the
versions `Cargo.lock` pins, and the Playwright browsers at the version `package-lock.json`
pins. Without devenv, install the equivalent tools yourself.

## Run locally

In the devenv shell:

```sh
devenv up demo:serve
```

This builds the assets, then runs two devenv processes side by side ([`_devenv.nix`](_devenv.nix)):
`demo:serve` (the app) and `demo:assets` (its stylesheet), both rebuilding on change. The app gets
the first free port from 8080 up; its log shows which.

Without devenv, run `just build-assets` in `demo/`, then `just watch-assets` and `just serve`, each
in its own terminal.

`--features fullstack-web` is required: the plain `web` feature is the Cloudflare-SPA client
(its backend calls target the Worker), while `fullstack-web` calls the local server functions.
`assets/style.css` is generated from `style.css` (Tailwind + daisyUI) and is git-ignored.

## Build, test and deploy

```sh
just demo test             # native tests
just demo build            # the Worker and the SPA, packaged into .cloudflare/output/v1
just demo e2e              # Playwright suite against the running demo
just demo screenshots      # every page at mobile, tablet and desktop sizes, into build/screenshots
just demo screenshots --project desktop  # only the 1440x900 viewport
```

Start the demo as described above before running `just demo e2e` or `just demo screenshots`.
Both commands pass arguments to `playwright test` and use `PLAYWRIGHT_BASE_URL`
(default `http://127.0.0.1:8080`). The E2E report lands in `build/playwright`.
Screenshots are full-page PNGs grouped by viewport size in `build/screenshots`.

To run the E2E checks as CI does, start the demo in the background:

```sh
devenv up -d demo:serve
devenv processes wait
devenv shell -- just demo e2e
devenv down
```

The readiness test connects to `/_dioxus/build_status` on `dx serve`. It waits for
`Ready` before opening the browser page, reports `BuildError` immediately, and checks
that the app hydrates. An HTTP 200 alone can mean the Dioxus loading page is still up.

From `demo/`, run `npm exec -- cf dev` to serve the Worker locally. With Cloudflare
authentication configured, deploy the output of `just build` or build a named preview:

```sh
npm exec -- cf deploy --prebuilt

just prepare-cloudflare
npm exec -- cf previews deploy --preview-name my-preview
```

[CI](../.github/workflows/ci.yaml) runs the native tests, component checks and Playwright
suite on PRs and pushes to `main`.
For same-repo PRs opened by a person, [`cf-preview`](../.github/actions/cf-preview/action.yaml)
builds and deploys `pr-<number>` in one `cf previews deploy` invocation and updates the PR comment.

[Deploy](../.github/workflows/deploy.yaml) runs only on pushes to `main` and publishes
the [prebuilt demo](../.github/workflows/build-demo.yaml) with
[`cf-deploy`](../.github/actions/cf-deploy/action.yaml). Both workflows authenticate with
Cloudflare STS (GitHub OIDC) and publish links in the job summary and GitHub environment.

## daisyUI components

The controls under `src/components/daisyui` are vendored from the
[`dioxus-daisyui-components`](https://github.com/sagikazarmark/dioxus-daisyui-components)
registry. `dx components add` copies component source into the project rather than adding a
crate, so the files are checked in and compiled as part of the demo. They are generated: change
them upstream, not here.

Because the copies drift silently as the registry moves, `just demo components` reinstalls every
component already under `src/components/daisyui` from the registry at the revision
`daisyui_components_rev` in the `justfile` pins. To pull the copies forward, bump that revision
and run it:

```sh
just demo components                 # reinstall at the pinned revision
just demo components <rev>           # or try another revision without bumping the pin
```

`just demo components-check` runs in CI and fails when what is committed is not what the
registry produces at the pinned revision.

To add a component the demo does not vendor yet, run `dx` directly once; the recipe picks it up
from then on:

```sh
dx components add \
  --git https://github.com/sagikazarmark/dioxus-daisyui-components \
  --module-path src/components/daisyui \
  dialog
cargo fmt
```

`dx components add` also writes the `dioxus-field` and `dioxus-primitives` entries the components
need into `Cargo.toml`. The recipe does not carry those back, so a new component that needs a new
crate has to be added this way.
