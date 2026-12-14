mod app;
use juggling_renderer::{audio, canvas};
mod export;

use leptos::{mount::mount_to_body, prelude::*};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| {
        view! { <app::App /> }
    });
}
