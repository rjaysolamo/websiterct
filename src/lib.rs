// Leptos view types need additional compiler query depth in optimized WASM builds.
#![recursion_limit = "256"]

pub mod app;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::*;
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}

pub mod content;

mod sections;

#[cfg(feature = "hydrate")]
mod motion;
