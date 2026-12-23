//! dioform demo: binary entry point (native fullstack server + wasm SPA
//! client).
//!
//! Feature pages mount a real example *and* render that example's own source
//! (via the compile-time `code!` macro), so the snippet you read is exactly the
//! code that runs. The UI lives in [`app`] (router + shell), [`components`]
//! (reusable presentation), [`pages`] (grouped by navigation section), and [`examples`] (the
//! small components the pages both mount and quote).
//!
//! `dioxus::launch` runs both halves: on the wasm client it hydrates the app,
//! on the Axum server it serves the app plus every registered `#[server]`
//! function. The Cloudflare Worker backend is a separate crate, see `worker/`.

mod app;
mod components;
mod examples;
mod pages;
mod server_api;
mod signup;

fn main() {
    dioxus::launch(app::App);
}
