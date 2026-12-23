//! dioform demo: binary entry point (native fullstack server + wasm SPA
//! client).
//!
//! Feature pages mount a real example *and* render that example's own source
//! (via the compile-time `code!` macro), so the snippet you read is exactly the
//! code that runs. The UI lives in [`app`] (router + shell), [`components`]
//! (reusable presentation), [`pages`] (grouped by navigation section), and [`examples`] (the
//! small components the pages both mount and quote).
//!
//! The native server adds a browser POST route alongside Dioxus server functions.
//! The Cloudflare Worker backend is a separate crate, see `worker/`.

mod app;
#[cfg(feature = "server")]
mod browser_post;
mod components;
mod examples;
mod pages;
mod server_api;
mod signup;

#[cfg(not(feature = "server"))]
fn main() {
    dioxus::launch(app::App);
}

#[cfg(feature = "server")]
fn main() {
    dioxus::serve(|| async {
        Ok(dioxus::server::router(app::App).route(
            "/api/browser-post",
            axum::routing::post(browser_post::receipt),
        ))
    });
}
