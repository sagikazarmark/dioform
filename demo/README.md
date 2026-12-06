# dioform demo

A docs-by-example gallery for `dioform`.

## Build targets

The crate builds for four targets via Cargo features (mirroring the `dioxus-clerk` demo):

| Feature         | What it is                                                                           |
| --------------- | ------------------------------------------------------------------------------------ |
| `web`           | Cloudflare-SPA client; reaches the backend by fetching the Worker's `/api/*` routes. |
| `fullstack-web` | Native fullstack client; calls Dioxus server functions directly.                     |
| `server`        | Native fullstack server (SSR + server functions).                                    |
| `worker`        | Cloudflare Worker `cdylib`; static assets plus the `/api/*` routes.                  |

Cloudflare Workers can't run Dioxus fullstack (server functions pull in Tokio networking paths
that don't compile for Workers), so the Worker reimplements the one server-backed example as a
plain Axum route. `src/signup.rs` keeps the actual rule in one place.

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

From the repository root, in the devenv shell:

```sh
just demo-css                          # compile assets/style.css (or, in demo/: npm run watch)
cd demo
dx serve --fullstack \
  @client --platform web --no-default-features --features fullstack-web \
  @server --platform server --no-default-features --features server
```

`--features fullstack-web` is required: the plain `web` feature is the Cloudflare-SPA client
(its backend calls target the Worker), while `fullstack-web` calls the local server functions.
`assets/style.css` is generated from `style.css` (Tailwind + daisyUI) and is git-ignored, so run
`just demo-css` before the first `dx serve`, and rerun `npm run build` after editing RSX classes
(`npm run watch` rebuilds on change).

## Build, test and deploy

```sh
just demo-test             # native tests
just demo-build            # the Worker bundle: dist/public (the SPA) and dist/worker
just demo-build-fullstack  # release build of the native fullstack app (not deployed)
just demo-e2e              # Playwright suite against the fullstack build
just demo-screenshots      # every page at mobile, tablet and desktop sizes, into build/screenshots
```

`just demo-e2e` and `just demo-screenshots` serve the fullstack build from
`target/fullstack` on port 8080 (`DEMO_PORT` overrides it) while they run. Arguments to
`just demo-e2e` go to `playwright test`; its report lands in `build/playwright`.

To run the built Worker locally, run `wrangler dev` from `demo/`. To deploy it, with
`CLOUDFLARE_ACCOUNT_ID` and `CLOUDFLARE_API_TOKEN` in the environment:

```sh
just demo-deploy
```

CI deploys automatically ([`demo.yaml`](../.github/workflows/demo.yaml)): pushes to
`main` roll out to production, and pull requests upload a preview version (its URLs posted
as a PR comment). Both jobs authenticate to Cloudflare with short-lived credentials from
the Cloudflare STS service (GitHub OIDC), so the repository holds no Cloudflare secrets;
preview only runs for same-repo, non-Dependabot PRs.

## daisyUI components

The controls under `src/components/daisyui` are vendored from the
[`dioxus-daisyui-components`](https://github.com/sagikazarmark/dioxus-daisyui-components)
registry. `dx components add` copies component source into the project rather than adding a
crate, so the files are checked in and compiled as part of the demo. They are generated: change
them upstream, not here.

Because the copies drift silently as the registry moves, `just demo-components` reinstalls every
component already under `src/components/daisyui` from the registry at the revision
`daisyui_components_rev` in the `justfile` pins. To pull the copies forward, bump that revision
and run it:

```sh
just demo-components                 # reinstall at the pinned revision
just demo-components <rev>           # or try another revision without bumping the pin
```

`just demo-components-check` runs in CI and fails when what is committed is not what the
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
