# Dioform demo

**Try [Dioform](../README.md) controls, validation and submission in a working Dioxus app.**

Switch between **Demo** and **Source** on a feature page, or explore how
several features work together in a checkout, invoice or project planner.

[Live demo](https://dioform-demo.dioxus.cc/) · [Project](../README.md) · [Documentation](../docs/README.md) · [API reference](https://docs.rs/dioform)

[![A registration form with Remote selected and the two submitted fields in the server receipt](../docs/images/preview.png)](https://dioform-demo.dioxus.cc/submit/browser)

## Try it

1. Open [Browser & progressive submission](https://dioform-demo.dioxus.cc/submit/browser).
2. Enter `Al` in **Display name** and click **Send browser POST**. The form
   asks for at least three characters. No request reaches the server.
3. Enter `Ada Lovelace`, select **Remote** and submit again. **Last server
   response** shows `displayName: Ada Lovelace` and `attendanceMode: remote`.
4. Select **Source** to see how `rename_all = "camelCase"` supplies the HTML
   names. The [receipt endpoint](src/browser_post.rs) echoes the browser's
   submitted fields without saving them.

## Examples

| Example | What to try | Source |
|---|---|---|
| [Minimal form](https://dioform-demo.dioxus.cc/minimal) | Enter a name and click **Greet** to see the submitted value | [Rust](src/examples/minimal.rs) |
| [Parsed inputs](https://dioform-demo.dioxus.cc/parsed) | Type letters in the price field and check the last valid total | [Rust](src/examples/parsed_inputs.rs) |
| [Collection item validation](https://dioform-demo.dioxus.cc/collections/validation) | Clear a guest's name and leave the field to see the row error | [Rust](src/examples/collection_validation.rs) |
| [Submit intents](https://dioform-demo.dioxus.cc/submit/intents) | Leave the title blank and compare **Save draft** with **Publish** | [Rust](src/examples/submit_intents.rs) |
| [Browser & progressive](https://dioform-demo.dioxus.cc/submit/browser) | Compare a browser POST with managed submission | [Rust](src/examples/browser_submission.rs) |
| [Server validation](https://dioform-demo.dioxus.cc/server) | Submit `taken@example.com` and check the email error | [Rust](src/examples/server_validation.rs) |
| [Invoice](https://dioform-demo.dioxus.cc/forms/invoice) | Add line items and edit their quantities to change the total | [Rust](src/pages/forms/invoice.rs) |

## Run locally

Install [devenv](https://devenv.sh/getting-started/) and run this from the
repository root:

```bash
devenv up demo:serve
```

This builds the stylesheet and starts the asset watcher and fullstack server.
Open the address in the server log (the first free port starting at
`http://127.0.0.1:8080`). Select **Minimal form** in the sidebar and try **Greet**.

### Without devenv

Install [Rust](https://rustup.rs/) with the `wasm32-unknown-unknown` target,
[Node.js and npm](https://nodejs.org/), [just](https://just.systems/) and
the [Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started/) for Dioxus 0.7.
From `demo/`, run:

```bash
just build-assets
just serve
```

For live CSS updates, run `just watch-assets` in another terminal in `demo/`.

### Local Worker

To try the hosted architecture locally, use the repository's `devenv` shell.
It supplies `worker-build`, `wasm-bindgen` and a WASM-capable Clang. From
`demo/`, run the following and open the URL printed by the Cloudflare CLI:

```bash
npm ci --ignore-scripts
just build
npm exec -- cf dev
```

## How it works

The [feature pages](src/pages/) mount the [example components](src/examples/)
and embed the same source at compile time. `just serve` pairs the `fullstack-web`
client with the native `server` build for Dioxus server functions. The hosted
`web` client calls the [Worker](worker/) over HTTP instead. Both servers share
the [signup rule](src/signup.rs) and browser POST handler.

## Troubleshooting

| Problem | Solution |
|---|---|
| The page has no styling | Run `just build-assets` in `demo/` to generate `assets/style.css` before serving. |
| The receipt stays empty | Enable JavaScript for preflight and the radio group. Use the fullstack server or Worker: static files alone cannot handle `POST /api/browser-post`. |

## Acknowledgements

The [daisyUI controls](src/components/daisyui/) are vendored from the
[`dioxus-daisyui-components` registry](https://github.com/sagikazarmark/dioxus-daisyui-components).
