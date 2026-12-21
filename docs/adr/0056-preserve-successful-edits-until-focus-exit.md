# Preserve successful edits until Focus Exit

Parsed bindings format successful input immediately by default, as in
[ADR-0052](0052-bind-parsed-fields-to-the-field-convention-as-rendered-text.md).
That round trip can change the next keystroke: `1.0` renders as `1`, so appending `5`
produces `15` instead of `1.05`. A formatter that receives only the typed value cannot
recover the user's spelling.

`format_on_focus_exit()` opts a parsed binding into keeping successful user text for display.
The **Form Draft**, validation and submission still see each parsed value immediately.
Only **Focus Exit** ends the edit during normal interaction: **Commit** can happen while
focus remains inside the widget. Failed input retains its existing **Parse Blocker** even
on Focus Exit. Treating a trailing decimal point as a failure would block a valid value
and still lose trailing zeros.

The **Dioxus Adapter** keeps the spelling on the writing mount. A related replacement,
including an equal-value write, reset, reinitialization, re-addressing or unmount discards it.
Reordering alone keeps it with the logical collection item. Programmatic writes never start
an edit. The **Field Convention** reads the same text as the direct binding, and its binding
identity includes the formatting policy because differently configured clones can render
different text.

Origin: [issue #145](https://github.com/sagikazarmark/dioform/issues/145).
