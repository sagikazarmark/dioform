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
that don't compile for Workers), so the Worker serves the signup validation rule as a plain
Axum route. It includes `src/signup.rs` and `src/browser_post.rs` by path to share the
validation rule and browser POST handler with the native server.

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

**Server**: fullstack server-function validation via `dioform-fullstack` and a shared
Axum endpoint for browser POST receipts.

**Realistic forms**: signup, checkout (conditional shipping), invoice (repeatable line items),
and a nested project planner, combining several features per page.

## Prerequisites

The root devenv shell supplies Rust, the `wasm32-unknown-unknown` target, npm, a
wasm-capable LLVM Clang, `just`, `dx`, `wasm-bindgen`, `worker-build` and the Playwright
browsers. Without devenv, install the equivalent tools yourself. The demo recipes install
the Cloudflare CLI and Wrangler from `package-lock.json` with `npm ci`.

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

### Try progressive submission

Open `/submit/browser` on the running demo. Enter `Al` and click **Send browser POST**.
Dioform's submit validator blocks the request. Change the name to `Ada Lovelace`, select
**Remote**, and submit again. The browser targets the receipt frame, which displays the
server's decoded `displayName` and `attendanceMode` pairs. Both names come from Field
metadata. The [endpoint](src/browser_post.rs) echoes the submitted fields without saving them.

The native fullstack server and Cloudflare Worker both serve `POST /api/browser-post`.
Static files alone cannot serve the receipt. Preflight and the interactive radio group
require JavaScript; the Worker serves a client-rendered SPA. To run the Chromium check
against the local fullstack server, run `just demo e2e browser-submission.spec.ts` from
the repository root (set `PLAYWRIGHT_BASE_URL` if the port differs from 8080).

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

[CI](../.github/workflows/ci.yaml) runs the native tests and Playwright suite on pull
requests and pushes to `main`.

[Deploy](../.github/workflows/deploy.yaml) authenticates with Cloudflare STS (GitHub OIDC).
For same-repository pull requests opened by a person,
[`cf-preview`](../.github/actions/cf-preview/action.yaml) builds and deploys `pr-<number>`
and updates the PR comment. The production job uses
[`cf-deploy`](../.github/actions/cf-deploy/action.yaml) to build and deploy the demo.

## daisyUI components

The controls under `src/components/daisyui` are vendored from the
[`dioxus-daisyui-components`](https://github.com/sagikazarmark/dioxus-daisyui-components)
registry. `dx components add` copies component source into the project rather than adding a
crate, so the files are checked in and compiled as part of the demo. They are generated: change
them upstream, not here.

To add a component, run `dx components add` from `demo/`. For example:

```sh
dx components add \
  --git https://github.com/sagikazarmark/dioxus-daisyui-components \
  --module-path src/components/daisyui \
  dialog
cargo fmt
```

`dx components add` also updates `Cargo.toml` with the component's dependencies.
