//! Native browser POST endpoint shared by the fullstack server and the Worker.

use axum::Form;

/// Keep every submitted pair, including repeated names. Returning a String makes
/// the receipt plain text, so the browser never interprets field values as HTML.
pub async fn receipt(Form(fields): Form<Vec<(String, String)>>) -> String {
    fields
        .into_iter()
        .map(|(name, value)| format!("{name}: {value}"))
        .collect::<Vec<_>>()
        .join("\n")
}
