# Dioform documentation

Start with the [web quick start](../README.md#quick-start), try the
[example gallery](../demo/README.md) or browse the [API reference](https://docs.rs/dioform).

## Models and controls

| I want to… | Start here |
|---|---|
| Derive field names, compose paths or reuse a group | [Form models](form-models.md) |
| Bind controls, parse text or provide accessible labels | [Input helpers](input-helpers.md) |
| Traverse an `Option` or represent an empty value | [Optional fields](optional-fields.md) |
| Add repeatable fields and keep row identity stable | [Collection fields](collection-fields.md) |
| Work with selected files outside the draft | [File fields](file-fields.md) |
| Share a form across a component subtree | [Form context](form-context.md) |
| React to edits, blur or submission | [Form listeners](form-listeners.md) |

## Validation and submission

| I want to… | Start here |
|---|---|
| Choose when validators run | [Validation and submission](../README.md#validation-and-submission) |
| Debounce a check and handle stale responses | [Async validation](async-validation.md) |
| Integrate `garde`, `validator` or a custom library | [Validation adapters](validation-adapters.md) |
| Show errors from across the form | [Error summaries](error-summary.md) |
| Distinguish saving a draft from publishing | [Submit intent](submit-intent.md) |
| Post HTML controls and restore rejected values | [Browser submission](browser-submission.md) |
| Map server rejections and transport failures | [Dioxus Fullstack](../crates/dioform-fullstack/README.md) |
| Validate a model without Dioxus | [Server validation](../crates/dioform-core/README.md#validating-on-the-server-with-dioform-core) |
| Capture and restore a draft and its metadata | [Form-state serialization](form-state-serialization.md) |

See the [glossary](../CONTEXT.md) for definitions of field identity, commit,
focus exit and other terms used throughout these guides.
