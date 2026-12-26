# dioform-validation-adapter

[![crates.io](https://img.shields.io/crates/v/dioform-validation-adapter?style=flat-square)](https://crates.io/crates/dioform-validation-adapter)
[![docs.rs](https://img.shields.io/docsrs/dioform-validation-adapter?style=flat-square)](https://docs.rs/dioform-validation-adapter)
[![Rust version](https://img.shields.io/crates/msrv/dioform-validation-adapter?style=flat-square)](https://crates.io/crates/dioform-validation-adapter)

**Route diagnostics from a validation library to typed [Dioform](https://github.com/sagikazarmark/dioform) fields.**

Use this crate when writing an adapter. If your application uses `garde` or
`validator`, install [`dioform-garde`](https://crates.io/crates/dioform-garde)
or [`dioform-validator`](https://crates.io/crates/dioform-validator) directly.

## Quick start

```bash
cargo add dioform-core dioform-derive dioform-validation-adapter
```

In a Rust test, look up an external path and pass any matching collection
rules to `route_diagnostic`. Here the model has no collections:

```rust
use dioform_core::{Form, ValidationTarget};
use dioform_derive::Form;
use dioform_validation_adapter::{PathMap, route_diagnostic};

#[derive(Form)]
#[form(crate = "::dioform_core")]
struct Signup {
    email: String,
}

let paths = PathMap::<Signup>::derived();
let route = route_diagnostic(paths.exact_target_for_path("email"), []);
assert_eq!(route.target(), ValidationTarget::Field(Signup::fields().email().identity()));

let unknown = route_diagnostic(paths.exact_target_for_path("unknown"), []);
assert_eq!(unknown.target(), ValidationTarget::Form);
```

The known path targets the email field. An unmapped diagnostic stays
at form level. Use `DiagnosticView::from_route` to pass the borrowed diagnostic
and its routing decision to your error mapper.

## Documentation

Resolve collection rules through `FormValidatorContext` for synchronous
validation or `AsyncValidatorContext` for the snapshot captured at the start
of an async run. See [writing a third-party adapter](https://github.com/sagikazarmark/dioform/blob/main/docs/validation-adapters.md#writing-a-third-party-adapter).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
