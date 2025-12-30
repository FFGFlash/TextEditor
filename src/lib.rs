pub mod backend;
pub mod buffer;
pub mod command;

#[cfg(feature = "tui")]
pub mod tui;

#[cfg(feature = "gui")]
pub mod gui;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn start() {
  std::panic::set_hook(Box::new(console_error_panic_hook));
}

#[cfg(target_arch = "wasm32")]
fn console_error_panic_hook(info: &std::panic::PanicInfo) {
  web_sys::console::error_1(&format!("{}", info).into());
}

#[cfg(target_arch = "wasm32")]
pub use wasm::WasmEditor;
