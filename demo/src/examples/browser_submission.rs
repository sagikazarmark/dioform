use dioform::prelude::*;
use dioxus::prelude::*;

use crate::components::daisyui::{
    field::{Field as DaisyField, FieldLabel},
    input::InputField,
    radio_group::{RadioGroup, RadioItem, RadioItemColor},
};
use crate::components::{DemoPane, DemoSurface};

#[derive(Clone, PartialEq, Form)]
#[form(rename_all = "camelCase")]
struct Registration {
    display_name: String,
    attendance_mode: String,
}

#[component]
fn ProgressiveForm() -> Element {
    let form = use_form_handle(|| {
        let form = FormHandle::new(Registration {
            display_name: String::new(),
            attendance_mode: "in-person".to_owned(),
        })
        .with_id_namespace("progressive");
        form.field(Registration::fields().display_name())
            .validator("display-name")
            .on(ValidationTrigger::Submit)
            .check_optional(|value, _| {
                (value.trim().chars().count() < 3)
                    .then(|| "Use at least three characters.".to_owned())
            });
        form
    });
    let fields = Registration::fields();
    let name = form.text(fields.display_name()).use_field_context();
    let attendance = form
        .radio_group(fields.attendance_mode())
        .use_field_context();
    let options = [("in-person", "In person"), ("remote", "Remote")];
    let browser = form.browser_submit("/api/browser-post");
    let submit = form.progressive_submit();
    let mut result = use_signal(|| None);

    rsx! {
        DemoSurface {
            primary: rsx! {
                DemoPane { label: "Progressive submission",
                    // The registry supplies both names from Field Meta. Disable HTML
                    // validation here so even an empty input reaches Dioform's preflight.
                    form {
                        class: "space-y-4",
                        method: browser.method(),
                        action: browser.action(),
                        target: "browser-receipt",
                        novalidate: true,
                        onsubmit: move |event| result.set(Some(submit.on_submit(event))),
                        InputField {
                            context: name,
                            label: "Display name",
                            required: true,
                            class: "min-w-0 w-full",
                            placeholder: "Ada Lovelace",
                        }
                        DaisyField {
                            context: attendance,
                            class: "min-w-0 grid-cols-1",
                            FieldLabel { class: "font-medium", "Attendance" }
                            RadioGroup { horizontal: true,
                                for (index, (value, label)) in options.into_iter().enumerate() {
                                    label { class: "flex cursor-pointer items-center gap-2 text-sm",
                                        RadioItem {
                                            color: RadioItemColor::Primary,
                                            value: value.to_owned(),
                                            index,
                                            aria_label: label,
                                        }
                                        "{label}"
                                    }
                                }
                            }
                        }
                        button { class: "btn btn-primary btn-sm", r#type: "submit", "Send browser POST" }
                    }
                }
            },
            secondary: rsx! {
                DemoPane { label: "Browser POST",
                    p { class: "font-mono text-xs text-base-content/70",
                        "method=\"{browser.method()}\" action=\"{browser.action()}\""
                    }
                    p { role: "status", class: "my-3 text-sm",
                        match result() {
                            None => "Try submitting an empty name first.",
                            Some(ProgressiveSubmitResult::Blocked(_)) => {
                                "Preflight blocked the POST. Correct the name and try again."
                            }
                            Some(ProgressiveSubmitResult::Allowed) => {
                                "Preflight passed. The browser submitted the form."
                            }
                        }
                    }
                    p { class: "mb-2 text-sm font-medium", "Last server response" }
                    // Only the browser navigates this frame. Its contents come from
                    // the POST body, independently of the typed draft.
                    iframe {
                        name: "browser-receipt",
                        title: "Browser POST receipt",
                        class: "h-28 w-full rounded-xl border border-base-300 bg-white",
                        srcdoc: "<pre>No POST received yet.</pre>",
                    }
                }
            },
        }
    }
}

/// Managed submission prevents the default and runs the typed lifecycle.
/// The managed submit button intentionally stays enabled when availability is
/// false: hard-disabling it would suppress the submit attempt that reveals
/// errors still withheld by the configured Error Visibility policy.
#[derive(Clone, Debug, Default, PartialEq, Form)]
struct SignupForm {
    email: String,
}

fn blocked_reason(
    blocker: SubmitBlocker,
    validation_errors: &[ValidationErrorSnapshot<String>],
    parse_errors: &[ParseError],
    pending_validation: &[String],
) -> (&'static str, Vec<String>) {
    match blocker {
        SubmitBlocker::ValidationErrors => (
            "Validation errors",
            validation_errors
                .iter()
                .map(|snapshot| snapshot.error().clone())
                .collect(),
        ),
        SubmitBlocker::ParseErrors => (
            "Parse errors",
            parse_errors
                .iter()
                .map(|error| error.message().to_owned())
                .collect(),
        ),
        SubmitBlocker::PendingValidation => ("Pending validation", pending_validation.to_vec()),
        SubmitBlocker::InFlightSubmission => (
            "Submission in progress",
            vec!["Wait for the current submission to finish.".to_string()],
        ),
        _ => (
            "Another submit blocker",
            vec!["Review the form and try submitting again.".to_string()],
        ),
    }
}

#[component]
pub fn BrowserSubmissionExample() -> Element {
    let form = use_form_handle(|| {
        let handle = FormHandle::<SignupForm>::from_config(
            FormConfig::new(SignupForm::default()).validation_mode(ValidationMode::on_change()),
        );
        handle.write_advanced(|core| {
            core.register_sync_field_validator(
                SignupForm::fields().email(),
                "required",
                |value, _ctx| {
                    if value.trim().is_empty() {
                        vec!["Email is required.".to_string()]
                    } else {
                        Vec::new()
                    }
                },
            );
        });
        handle
    });

    let fields = SignupForm::fields();
    let email = form.text(fields.email());
    let email_oninput = email.clone();
    let submit = form.managed_submit();
    let mut message = use_signal(String::new);

    let availability = form.submit_availability();
    let can_submit = availability.is_available();
    let email_errors = form.visible_field_validation_errors(fields.email());
    let validation_errors = form.validation_errors();
    let parse_errors = form.parse_errors();
    let pending_validation = form
        .validation_statuses()
        .into_iter()
        .filter(|status| status.status() == ValidationStatus::Pending)
        .map(|status| format!("{} validator is still running.", status.source()))
        .collect::<Vec<_>>();
    let blocked_reasons = availability
        .blockers()
        .iter()
        .copied()
        .map(|blocker| {
            blocked_reason(
                blocker,
                &validation_errors,
                &parse_errors,
                &pending_validation,
            )
        })
        .collect::<Vec<_>>();

    rsx! {
        ProgressiveForm {}
        div { class: "mt-6 border-t border-base-300 pt-6",
            DemoPane { label: "Managed submit",
                form {
                    class: "space-y-3",
                    onsubmit: move |event| {
                        let result = submit
                            .on_submit(event, |_s| SubmitErrors::<SignupForm, String>::none());
                        message.set(format!("managed submit → {result:?}"));
                    },
                    input {
                        class: "input input-bordered w-full",
                        r#type: "email",
                        placeholder: "Email (required)",
                        name: email.name(),
                        value: email.value(),
                        oninput: move |e| email_oninput.on_input(e.value()),
                    }
                    for error in email_errors {
                        p { class: "text-sm text-error", "{error.error()}" }
                    }
                    button { class: "btn btn-primary btn-sm", r#type: "submit", "Managed submit" }
                }
                p { class: "mt-2 text-xs text-base-content/55",
                    "submit.can_submit() → {can_submit}"
                }
                if !blocked_reasons.is_empty() {
                    div { class: "mt-3 rounded-xl border border-warning/40 bg-warning/5 p-3",
                        p { class: "text-sm font-semibold", "Current submit availability blockers" }
                        for (category, details) in blocked_reasons {
                            div { class: "mt-2",
                                p { class: "text-xs font-semibold uppercase tracking-wide text-warning",
                                    "{category}"
                                }
                                ul { class: "mt-1 list-inside list-disc text-sm text-base-content/75",
                                    for detail in details {
                                        li { "{detail}" }
                                    }
                                }
                            }
                        }
                    }
                }
                if !message.read().is_empty() {
                    p { class: "mt-1 text-sm text-base-content/75", "{message}" }
                }
            }
        }
    }
}
