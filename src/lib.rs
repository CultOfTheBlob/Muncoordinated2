//!  Muncoordinated, but better.

pub mod app;
mod components;
mod pages;
mod routes;
pub mod themes;

/// Initializes the application
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::*;

    _ = console_log::init_with_level(log::Level::Debug);
    console_error_panic_hook::set_once();

    leptos::mount::hydrate_body(App);
}
