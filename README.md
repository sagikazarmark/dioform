# dioform

[![CI](https://img.shields.io/github/actions/workflow/status/sagikazarmark/dioform/ci.yaml?style=flat-square&label=CI)](https://github.com/sagikazarmark/dioform/actions/workflows/ci.yaml)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/sagikazarmark/dioform/badge?style=flat-square)](https://securityscorecards.dev/viewer/?uri=github.com/sagikazarmark/dioform)
[![crates.io](https://img.shields.io/crates/v/dioform?style=flat-square)](https://crates.io/crates/dioform)
[![docs.rs](https://img.shields.io/docsrs/dioform?style=flat-square)](https://docs.rs/dioform)
[![Rust version](https://img.shields.io/crates/msrv/dioform?style=flat-square)](https://crates.io/crates/dioform)

**Build typed forms in Rust and bind them to your own Dioxus controls.**

Define your draft as a Rust struct. Dioform tracks edits, validation errors and
submission while you choose the markup and styling. Typed field paths let the
compiler check which values your controls read and write, even when the HTML
names differ from the Rust fields.

[Live demo](https://dioform-demo.dioxus.cc/) · [Examples](demo/README.md) · [Documentation](docs/README.md) · [API reference](https://docs.rs/dioform)

## Features

- 🦀 **Typed fields** — Derive field paths from named structs and compose them for nested models.
- 🎛️ **Headless bindings** — Connect text, checkbox, select, radio and file inputs to your own UI.
- 🔢 **Parsed inputs** — Keep unfinished edits visible without overwriting the last valid number or date.
- ✅ **Validation** — Check fields or the whole form on commit, change or submit. Debounce async checks and discard stale results.
- 🧩 **Reusable field groups** — Render the same controls for a nested address or map them to fields on a different model.
- 🔁 **Repeatable rows** — Keep errors attached to the right item when a collection is reordered.
- 📤 **Submission** — Handle a typed snapshot in Rust or let the browser post named controls.
- 🖥️ **Shared models** — Run validation on a server without pulling in Dioxus.

## Crates

| Crate | Description | Version | Documentation |
|---|---|---|---|
| [`dioform`](crates/dioform/) | Start here for Dioxus hooks, bindings and derives | [![crates.io](https://img.shields.io/crates/v/dioform?style=flat-square)](https://crates.io/crates/dioform) | [![docs.rs](https://img.shields.io/docsrs/dioform?style=flat-square)](https://docs.rs/dioform) |
| [`dioform-core`](crates/dioform-core/) | Manage form state and validation without a renderer | [![crates.io](https://img.shields.io/crates/v/dioform-core?style=flat-square)](https://crates.io/crates/dioform-core) | [![docs.rs](https://img.shields.io/docsrs/dioform-core?style=flat-square)](https://docs.rs/dioform-core) |
| [`dioform-derive`](crates/dioform-derive/) | Derive `Form` and `FieldGroup` directly for core-only models | [![crates.io](https://img.shields.io/crates/v/dioform-derive?style=flat-square)](https://crates.io/crates/dioform-derive) | [![docs.rs](https://img.shields.io/docsrs/dioform-derive?style=flat-square)](https://docs.rs/dioform-derive) |
| [`dioform-fullstack`](crates/dioform-fullstack/) | Map Dioxus server responses to submit errors | [![crates.io](https://img.shields.io/crates/v/dioform-fullstack?style=flat-square)](https://crates.io/crates/dioform-fullstack) | [![docs.rs](https://img.shields.io/docsrs/dioform-fullstack?style=flat-square)](https://docs.rs/dioform-fullstack) |
| [`dioform-garde`](crates/dioform-garde/) | Attach `garde` diagnostics to form fields | [![crates.io](https://img.shields.io/crates/v/dioform-garde?style=flat-square)](https://crates.io/crates/dioform-garde) | [![docs.rs](https://img.shields.io/docsrs/dioform-garde?style=flat-square)](https://docs.rs/dioform-garde) |
| [`dioform-validator`](crates/dioform-validator/) | Map nested `validator` errors to fields and rows | [![crates.io](https://img.shields.io/crates/v/dioform-validator?style=flat-square)](https://crates.io/crates/dioform-validator) | [![docs.rs](https://img.shields.io/docsrs/dioform-validator?style=flat-square)](https://docs.rs/dioform-validator) |
| [`dioform-validation-adapter`](crates/dioform-validation-adapter/) | Build an adapter for another validation library | [![crates.io](https://img.shields.io/crates/v/dioform-validation-adapter?style=flat-square)](https://crates.io/crates/dioform-validation-adapter) | [![docs.rs](https://img.shields.io/docsrs/dioform-validation-adapter?style=flat-square)](https://docs.rs/dioform-validation-adapter) |

## Quick start

With Rust 1.92 or newer, the `wasm32-unknown-unknown` target and the
[Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started/) for Dioxus 0.7,
create a web app:

```bash
cargo new greeting
cd greeting
cargo add dioform dioxus --features dioxus/web
```

Replace `src/main.rs` with this form. `use_form` owns the draft and
`managed_submit` passes an owned snapshot to the handler when validation succeeds.

```rust
use dioform::prelude::*;
use dioxus::prelude::*;

#[derive(Clone, Default, Form)]
struct Greeting {
    name: String,
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let form = use_form(Greeting::default());
    let name = form.text(Greeting::fields().name());
    let submit = form.managed_submit();
    let mut message = use_signal(String::new);

    rsx! {
        form {
            onsubmit: move |event| {
                submit.on_submit(event, |snapshot| {
                    message.set(format!("Hello, {}!", snapshot.value().name));
                    SubmitErrors::none()
                });
            },
            label {
                "Your name"
                input {
                    name: name.name(),
                    value: name.value(),
                    oninput: name.oninput(),
                    onblur: name.onblur(),
                }
            }
            button { r#type: "submit", "Greet" }
        }
        p { "{message}" }
    }
}
```

Serve the app. If you have `wasm-bindgen` on your `PATH`, its CLI version
must match the `wasm-bindgen` package in the app's `Cargo.lock`.

```bash
dx serve --platform web
```

Open the address printed by `dx`, enter `Ada` and click **Greet**. The page
shows **Hello, Ada!** without reloading. Next, [add validation](demo/src/examples/happy_path.rs).

## Examples

Try the [interactive gallery](https://dioform-demo.dioxus.cc/) or
[run it locally](demo/README.md). Select **Source** on a feature page to see
the Rust code behind the form.

## Documentation

| I want to… | Start here |
|---|---|
| Customize HTML names or reuse an address form | [Field paths and groups](docs/form-models.md) |
| Bind text, numbers, dates and optional values | [Input helpers](docs/input-helpers.md) · [Optional fields](docs/optional-fields.md) |
| Add, move or remove rows | [Collection fields](docs/collection-fields.md) |
| Share a form across components | [Form context](docs/form-context.md) |
| Check a value asynchronously | [Async validation](docs/async-validation.md) |
| Use `garde` or `validator` | [Validation adapters](docs/validation-adapters.md) |
| Choose who sends the form | [Browser submission](docs/browser-submission.md) |
| Validate a submitted model on the server | [Server validation](crates/dioform-core/README.md#validating-on-the-server-with-dioform-core) |

See the [documentation index](docs/README.md) for all guides.

## Feature flags

All switches below are off by default. `dioform` always includes both derives.

### `dioform`

| Feature | Default | Description |
|---|:---:|---|
| `dioxus-field` | | Connect compatible bindings to `dioxus_field::Binding` and `FieldContext` |
| `serde` | | Forward to `dioform-core/serde` for snapshot serialization |

### `dioform-core`

| Feature | Default | Description |
|---|:---:|---|
| `serde` | | Serialize and deserialize [form-state snapshots](docs/form-state-serialization.md) |

### `dioform-fullstack`

| Feature | Default | Description |
|---|:---:|---|
| `server` | | Enable `dioxus-server` and `dioxus-fullstack/server` in the native server build only |

## Validation and submission

By default, `ValidationMode::on_commit()` runs automatic validation when a
field is committed or the form is submitted. A native binding's `onblur()`
reports a commit followed by focus exit. Custom controls can report these
separately. Choose `on_change()`, `on_submit()` or `submit_then_revalidate()`
to change when validation runs. `ValidationTriggers` select the rules for each
event, and `ErrorVisibilityPolicy` controls when stored errors appear.

Use managed submission if client-side async checks must finish before the
handler runs. Browser preflight only checks synchronous rules and existing
blockers. Always validate incoming values on the server.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
