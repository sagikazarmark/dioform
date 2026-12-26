# dioform

[![crates.io](https://img.shields.io/crates/v/dioform?style=flat-square)](https://crates.io/crates/dioform)
[![docs.rs](https://img.shields.io/docsrs/dioform?style=flat-square)](https://docs.rs/dioform)
[![Rust version](https://img.shields.io/crates/msrv/dioform?style=flat-square)](https://crates.io/crates/dioform)

**Headless typed form state and Dioxus bindings for Rust form models.**

[Dioform](https://github.com/sagikazarmark/dioform) derives typed
`FieldPath<Model, Value>` accessors from a Rust struct. Use them with your
own components and choose HTML names independently of field identity.

This crate is the Dioxus-facing facade. It provides `FormConfig`, form hooks,
explicit `FormHandle` APIs, headless input bindings, parse blockers, managed
submission, async and debounced validation, and an `advanced` module for
low-level core/runtime/serialization types. The shared validation error type
defaults to `String`; applications that need structured errors can choose their
own `Error` type through `FormHandle<Model, Error>` or `FormConfig<Model, Error>`.

## Quick start

In a Dioxus 0.7 application, add the library. It includes both derive macros.

```bash
cargo add dioform
```

Try this in a Rust test to see how a naming policy and a field override interact:

```rust
use dioform::Form;

#[derive(Form)]
#[form(rename_all = "camelCase")]
struct ProfileForm {
    first_name: String,
    #[form(name = "family-name")]
    last_name: String,
}

let fields = ProfileForm::fields();
assert_eq!(fields.first_name().identity().as_str(), "first_name");
assert_eq!(fields.first_name().field_name(), "firstName");
assert_eq!(fields.last_name().field_name(), "family-name");
```

The Rust identity stays `first_name` even though the browser submits `firstName`.

## Examples

Bind a field and handle submission in the [complete web app](https://github.com/sagikazarmark/dioform#quick-start)
or explore the [live gallery](https://dioform-demo.dioxus.cc/).

## Feature flags

| Feature | Default | Description |
|---|:---:|---|
| `dioxus-field` | | Convert compatible field handles and bindings to `dioxus_field::Binding` or `FieldContext` with reactive metadata |
| `serde` | | Enable [snapshot serialization](https://github.com/sagikazarmark/dioform/blob/main/docs/form-state-serialization.md) through `dioform-core/serde` |

With `dioxus-field`, parsed inputs expose a `Binding<String>` and report
unresolved parse errors as field errors. A commit updates metadata and can
trigger validation. Focus exit marks the field blurred and touched and calls
blur listeners. See [input helpers](https://github.com/sagikazarmark/dioform/blob/main/docs/input-helpers.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
