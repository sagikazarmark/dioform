# Form models

`#[derive(Form)]` gives a non-generic struct with named fields a typed
`FieldPath<Model, Value>` for each field. Start with the
[Dioxus quick start](../README.md#quick-start) or use
[core-only models](#core-only-models) for another renderer.

## Derive field names

By default the HTML name matches the Rust identifier. Set
`#[form(rename_all = "camelCase")]` to change the rendered names or
`#[form(name = "...")]` to override a single segment. Neither changes the
identity Dioform uses to track the field.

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

`"camelCase"` is the only supported `rename_all` policy. Field overrides take
precedence. Serde rename attributes do not affect HTML names.

The generated `ProfileFormFields` implements `Copy`, `Clone`, `Debug` and
`Default` independently of the model and its values. Capture `fields` in
multiple `move` closures:

```rust
let first_name = move || fields.first_name();
let last_name = move || fields.last_name();
assert_eq!(first_name().field_name(), "firstName");
assert_eq!(last_name().field_name(), "family-name");
```

Use `field_name()` to borrow a `&str` from an existing path. When the path is
temporary, `field_name_owned()` copies the rendered name into a `String`
that Dioxus accepts directly in RSX:

```rust
rsx! {
    input { name: ProfileForm::fields().first_name().field_name_owned() }
}
```

## Core-only models

For server validation or another renderer, install the trait and macro directly:

```bash
cargo add dioform-core dioform-derive
```

Both `Form` and `FieldGroup` generate paths through `::dioform` by default.
Set `#[form(crate = "...")]` on the model to target core or a renamed dependency:

```rust
use dioform_core::Form;
use dioform_derive::Form;

#[derive(Clone, Form)]
#[form(crate = "::dioform_core")]
struct SignupForm {
    email: String,
}

assert_eq!(SignupForm::fields().email().field_name(), "email");
```

The Dioxus client can use the same model. See
[server validation](../crates/dioform-core/README.md#validating-on-the-server-with-dioform-core)
for validator registration, triggers and owned diagnostics.

## Reusable field groups

Derive `FieldGroup` on a group of fields to generate a map that works with
different parent models. Here `CheckoutForm` contains a nested `Address`,
while `ProfileForm` stores the same data in three top-level fields.

```rust
use dioform::{FieldGroup, Form, FormHandle};
use dioxus::prelude::*;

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

fn address_fields<Model: 'static>(
    form: &FormHandle<Model>,
    fields: AddressFieldGroupMap<Model>,
) -> Element {
    let street = form.text(fields.street());
    let city = form.text(fields.city());
    let zip = form.text(fields.zip());

    rsx! {
        fieldset {
            label {
                "Street"
                input {
                    name: street.name(), value: street.value(),
                    oninput: street.oninput(), onblur: street.onblur(),
                }
            }
            label {
                "City"
                input {
                    name: city.name(), value: city.value(),
                    oninput: city.oninput(), onblur: city.onblur(),
                }
            }
            label {
                "ZIP"
                input {
                    name: zip.name(), value: zip.value(),
                    oninput: zip.oninput(), onblur: zip.onblur(),
                }
            }
        }
    }
}

fn checkout_address(form: FormHandle<CheckoutForm>) -> Element {
    let billing = Address::mount(CheckoutForm::fields().billing());
    address_fields(&form, billing)
}

fn profile_address(form: FormHandle<ProfileForm>) -> Element {
    let fields = ProfileForm::fields();
    let address = AddressFieldGroupMap {
        street: fields.street_line(),
        city: fields.locality(),
        zip: fields.postcode(),
    };
    address_fields(&form, address)
}
```

The map selects fields. Register cross-field rules on the parent form and
use [collection bindings](collection-fields.md) for item identity.

## Splitting a form across components

Pass `FormHandle` as a prop when a child renders part of a form. Dioxus
compares handles by form instance and ID namespace, so cloning a handle
alone does not force a re-render. Use a [form context scope](form-context.md)
when several intermediate components would only pass the handle along.

Call hooks such as `use_parsed_text`, `use_number`, `use_date` and collection
item hooks in the component that renders the input. In contrast, `form.text`
owns no hook state, so `address_fields` can stay a plain function.

Use a received handle directly. Calling `use_form_handle` again in the
child would deactivate the owner's form when the child unmounts.
