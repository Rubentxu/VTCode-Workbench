//! CSR entry point for Trunk.
//!
//! Compiles to WASM and mounts the Leptos app to `<body>`.

use vtcode_workbench_leptos::app::App;

pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
