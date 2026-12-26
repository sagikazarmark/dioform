# dioform-fullstack

[![crates.io](https://img.shields.io/crates/v/dioform-fullstack?style=flat-square)](https://crates.io/crates/dioform-fullstack)
[![docs.rs](https://img.shields.io/docsrs/dioform-fullstack?style=flat-square)](https://docs.rs/dioform-fullstack)
[![Rust version](https://img.shields.io/crates/msrv/dioform-fullstack?style=flat-square)](https://crates.io/crates/dioform-fullstack)

**Dioxus Fullstack submit adapters for [Dioform](https://github.com/sagikazarmark/dioform).**

This adapter keeps Dioform's submission lifecycle local to the form. Server
functions return application-defined transport payloads, and callers map those
payloads into structured `SubmitErrors`. Transport failures stay on a separate
explicit mapping path, so network, serialization, or server-function invocation
failures do not become submit errors by accident.

## Quick start

In a Dioxus 0.7 Fullstack app, add the bindings and submit adapter:

```bash
cargo add dioform dioform-fullstack
```

In `Cargo.toml`, add `dioform-fullstack/server` to your existing server
feature. Keep it out of the web client:

```toml
[features]
server = ["dioxus/server", "dioform-fullstack/server"]
```

Return a `ServerSubmitOutcome` as the success payload of your server function.
For example, convert a business rule's `Result` into a rejection in a Rust test:

```rust
use dioform_fullstack::ServerSubmitOutcome;

let signup: Result<(), &str> = Err("Email taken");
let outcome = ServerSubmitOutcome::from(signup);
assert_eq!(outcome, ServerSubmitOutcome::rejected("Email taken"));
```

Import `dioform_fullstack::SubmitBindingFullstackExt` in your component and
call `form.managed_submit().on_submit_server_fn(...)`. The
[signup example](https://github.com/sagikazarmark/dioform/blob/main/demo/src/examples/server_validation.rs)
maps a rejection to the email field and a network failure to the form.

## Feature flags

| Feature | Default | Description |
|---|:---:|---|
| `server` | | Enable `dioxus-server` and `dioxus-fullstack/server` for the native server build |

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
