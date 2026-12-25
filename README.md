# dioform

[![GitHub Workflow Status](https://img.shields.io/github/actions/workflow/status/sagikazarmark/dioform/ci.yaml?style=flat-square)](https://github.com/sagikazarmark/dioform/actions/workflows/ci.yaml)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/sagikazarmark/dioform/badge?style=flat-square)](https://securityscorecards.dev/viewer/?uri=github.com/sagikazarmark/dioform)
[![crates.io](https://img.shields.io/crates/v/dioform?style=flat-square)](https://crates.io/crates/dioform)
[![docs.rs](https://img.shields.io/docsrs/dioform?style=flat-square)](https://docs.rs/dioform)

**Headless typed form state and Dioxus bindings for Rust form models.**

Dioform is a Rust-first **Headless Form Library**. It is not a dynamic schema
form builder, styled component kit, or clone of every JavaScript form-library
feature. The primary API is a compile-time **Form Model** with typed
`FieldPath<Model, Value>` values; rendered field names exist for HTML
interoperability, not as the main addressing mechanism.

## Features

- **Typed field paths**: a compile-time form model with `FieldPath<Model, Value>` addressing, derived by `#[derive(Form)]`.
- **Headless Dioxus bindings**: explicit `FormHandle` APIs, input bindings, parse blockers, and managed submission, with no styled components.
- **Renderer-agnostic core**: form draft, validation, submission, reset, and reinitialization semantics live in `dioform-core`, independent of Dioxus.
- **Validation modes and triggers**: Commit/change/submit modes, async and debounced validators, stale-result handling, and observer diagnostics.
- **Form-owned collections**: repeatable items with library-owned, opaque item identity.
- **Reusable field groups**: `#[derive(FieldGroup)]` typed field-group maps, mountable under nested paths or explicitly remapped.
- **Optional field traversal**: `FieldPath::or` derives a total path through an `Option<Inner>` from a fallback supplied at the call site.
- **Optional scalar input helpers**: `optional_text` controlled presence bindings plus `use_optional_number` and `use_optional_date` parsed helpers, where only exact empty input means absent.
- **Optional validation adapters**: `garde` and `validator` adapters that map external diagnostics into Dioform validation errors.

## Workspace

- `dioform-core`: renderer-agnostic form draft, field path, validation, submission, reset, reinitialization, async validation, debounce, stale-result, and observer semantics.
- `dioform`: Dioxus-facing `FormConfig`, hooks, explicit `FormHandle` APIs, headless bindings, parse blockers, managed submission, async validation task spawning, debounced validation timers, cleanup guards, and an explicit `advanced` module for low-level core/runtime/serialization types.
- `dioform-derive`: `#[derive(Form)]` and `#[derive(FieldGroup)]` support for named form structs.
- `dioform-fullstack`: Dioxus Fullstack submit adapters mapping server payloads into structured submit errors.
- `dioform-garde`: optional renderer-agnostic `garde` validation adapter for mapping external diagnostics into Dioform validation errors.
- `dioform-validator`: optional renderer-agnostic `validator` validation adapter that flattens nested `validator` diagnostics into Dioform validation errors.
- `dioform-validation-adapter`: shared support crate for building validation adapters.

Input helpers are documented in [`docs/input-helpers.md`](docs/input-helpers.md). File fields are documented in [`docs/file-fields.md`](docs/file-fields.md). Collection fields are documented in [`docs/collection-fields.md`](docs/collection-fields.md). Optional fields are documented in [`docs/optional-fields.md`](docs/optional-fields.md). Async and debounced validation are documented in [`docs/async-validation.md`](docs/async-validation.md). Validation adapters are documented in [`docs/validation-adapters.md`](docs/validation-adapters.md). Reusable field groups are introduced below.

The [`demo/`](demo) directory is a docs-by-example gallery with an extensive,
feature-by-feature set of live examples mounted next to their exact source, plus
realistic product forms that combine multiple features without quoting their
full source. See [`demo/README.md`](demo/README.md) for the required CSS build
and fullstack client/server command.

The Dioxus facade defaults the shared validation error type to `String` for simple forms. Applications that need structured errors can choose their own `Error` type through `FormHandle<Model, Error>` or `FormConfig<Model, Error>`.

## Derive Field Names

`#[derive(Form)]` supports non-generic named structs with direct field accessors. By default, each rendered field name uses the Rust field identifier, while **Field Identity** remains Rust-based and separate from rendered names.

Use `#[form(name = "...")]` on a field to override one rendered **Field Name** segment. Use `#[form(rename_all = "camelCase")]` on the form model to derive all non-overridden rendered field-name segments in `camelCase`:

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

The generated `ProfileFormFields` accessor namespace implements `Copy`, `Clone`,
`Debug`, and `Default` without requiring those traits on the form model or its
field values. Bind it once with `let fields = ProfileForm::fields();` and capture
it in multiple `move` closures:

```rust
let first_name = move || fields.first_name();
let last_name = move || fields.last_name();
assert_eq!(first_name().field_name(), "firstName");
assert_eq!(last_name().field_name(), "family-name");
```

Supported `rename_all` values: `"camelCase"`. Field-level `#[form(name = "...")]` takes precedence over the form-level policy. Serde rename attributes are intentionally not used for form field names.

Use `field_name_owned()` for an owned **Field Name** that can outlive a temporary
path, including inline RSX attributes:

```rust
rsx! {
    input { name: ProfileForm::fields().first_name().field_name_owned() }
}
```

The accessor copies the name into a `String`, preserving field-name overrides
and policies. Dioxus 0.7 accepts `String` directly as an attribute value. Use
`field_name()` for a borrowed `&str` when the path remains in scope.

### Core-only Models

The derives generate paths through `::dioform` by default. For server validation
or another renderer, depend directly on core and the derive crate:

```toml
[dependencies]
dioform-core = "0.11"
dioform-derive = "0.11"
```

Use the model-level `#[form(crate = "…")]` attribute to select the generated
crate path. Both `Form` and `FieldGroup` support it; a renamed dependency can be
selected the same way. Core-only models use `::dioform_core`:

```rust
use dioform_core::Form;   // Trait providing fields().
use dioform_derive::Form; // Derive macro, in a separate namespace.

#[derive(Clone, Form)]
#[form(crate = "::dioform_core")]
struct SignupForm {
    email: String,
}

assert_eq!(SignupForm::fields().email().field_name(), "email");
```

The same shared model can be consumed by the Dioxus facade in a client
application. See [Validating on the Server with `dioform-core`](crates/dioform-core/README.md#validating-on-the-server-with-dioform-core)
for validator registration, trigger selection, and owned diagnostic extraction.

## Reusable Field Groups

`#[derive(FieldGroup)]` generates a typed field-group map for reusable groups of fields. A group can be mounted under a nested typed path, or explicitly mapped into a form with a different shape, while reusable rendering still receives an explicit `FormHandle<Model>`.

```rust
use dioxus::prelude::*;
use dioform::{FieldGroup, Form, FormHandle};

#[derive(Clone, Form, FieldGroup)]
pub struct Address {
    pub street: String,
    pub city: String,
    pub zip: String,
}

#[derive(Clone, Form)]
pub struct CheckoutForm {
    billing: Address,
}

#[derive(Clone, Form)]
pub struct ProfileForm {
    street_line: String,
    locality: String,
    postcode: String,
}

fn address_fields<Model>(form: &FormHandle<Model>, fields: AddressFieldGroupMap<Model>) -> Element
where
    Model: 'static,
{
    let street = form.text(fields.street());
    let city = form.text(fields.city());
    let zip = form.text(fields.zip());

    rsx! {
        fieldset {
            input { name: street.name(), value: street.value() }
            input { name: city.name(), value: city.value() }
            input { name: zip.name(), value: zip.value() }
        }
    }
}

fn checkout_address(form: FormHandle<CheckoutForm>) -> Element {
    let billing = Address::mount(CheckoutForm::fields().billing());

    rsx! { {address_fields(&form, billing)} }
}

fn profile_address(form: FormHandle<ProfileForm>) -> Element {
    let address = AddressFieldGroupMap {
        street: ProfileForm::fields().street_line(),
        city: ProfileForm::fields().locality(),
        zip: ProfileForm::fields().postcode(),
    };

    rsx! { {address_fields(&form, address)} }
}
```

Field groups do not own validation or collection item identity. Register cross-field rules with existing form validators, and use collection bindings for collection item fields.

## Splitting a Form Across Components

`FormHandle` is a Dioxus prop: it compares by observable identity — the form instance together with its form ID namespace — so a `#[component]` can take one, and prop diffing never forces a re-render for a handle that has not changed. Pass the handle as a prop when a component renders part of one form. Use a [**Form Context Scope**](docs/form-context.md) instead when a handle would otherwise be threaded through a subtree of renderless helpers.

Either way, a component boundary is a hook-ownership boundary. Bindings that call a `use_` hook — `use_parsed_text`, `use_number`, `use_date`, the collection-item helpers — own hook state in the scope that calls them, so they belong to the component that renders them; `docs/collection-fields.md` covers what that means for keyed collection rows. Value bindings such as `form.text(...)` own no hook state and can be built anywhere, which is why the field-group helper above stays a plain `fn`: it is parameterised by a field group map rather than by a form, which is not something a prop boundary or context could supply. A component that receives a handle uses it directly and must not re-adopt it with `use_form_handle`, whose cleanup would deactivate the owner's form at the child's unmount.

`ValidationMode::on_commit()` is the default validation mode: validators run on **Commit** and submit, but not on every change. Use `ValidationMode::on_submit()` for true submit-only validation, `ValidationMode::on_change()` when value changes should also run validation, or `ValidationMode::submit_then_revalidate()` to validate on submit before the first submit attempt and then revalidate on change or Commit. Validator registration still uses explicit `ValidationTriggers`; the validation mode only controls automatic execution, and `ErrorVisibilityPolicy` controls when stored errors are shown. A binding's native `onblur()` convenience reports Commit and then **Focus Exit**; custom widgets can report the two events independently.

Design terminology lives in [`CONTEXT.md`](CONTEXT.md).

The first release intentionally keeps form drafts form-owned, reinitialization explicit, input parsing separate from validation, collection item identity library-owned and opaque, and Dioxus access explicit through `FormHandle` as the primary path. Optional typed context access is documented in [`docs/form-context.md`](docs/form-context.md). Advanced escape hatches such as `FormHandle::write_advanced` are intentionally named as low-level APIs.

## Development

In the `devenv` shell, run `just ci` to run the [CI](.github/workflows/ci.yaml)
checks locally and build the demo for Cloudflare. To run individual checks, see the
[workspace recipes](justfile) and [demo recipes](demo/justfile).

CI runs on pull requests and pushes to `main`. The [Deploy](.github/workflows/deploy.yaml)
workflow creates demo previews for same-repository pull requests opened by people
and handles production deployments.

Run [Release](.github/workflows/release.yaml) on `main` with an exact version
or a patch, minor or major bump. `verify` (default) rehearses the version
commit and checks all seven public packages without pushing. `start` pushes
the verified commit and annotated `v{version}` tag atomically, publishes
missing crates and finally creates the GitHub Release. An existing, non-yanked
crate with the same name and version counts as published.

After an interruption, fix access and **re-run failed jobs**. If the final
`gh release create` result is uncertain, check GitHub Releases first. If the
release is already published for the correct tag, no retry is needed.
If the original run is unavailable and the tag exists, choose `resume`.
Set `bump` to `version` and enter the original version without `v`.
This uses the tagged commit even if `main` has moved. Stop on a conflicting
tag or yanked version; never move a release tag or start another bump to recover.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
