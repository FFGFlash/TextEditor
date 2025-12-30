use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, KeyboardEvent};

use crate::{buffer::Buffer, command::Command};

#[wasm_bindgen]
pub struct WasmEditor {
  buffer: Buffer,
  canvas: HtmlCanvasElement,
  context: CanvasRenderingContext2d,
  width: u32,
  height: u32,
  char_width: f64,
  line_height: f64,
}

#[wasm_bindgen]
impl WasmEditor {
  #[wasm_bindgen(constructor)]
  pub fn new(canvas_id: &str) -> Result<WasmEditor, JsValue> {
    let window = web_sys::window().ok_or("No window found")?;
    let document = window.document().ok_or("No document found")?;

    let canvas = document
      .get_element_by_id(canvas_id)
      .ok_or("Canvas not found")?
      .dyn_into::<HtmlCanvasElement>()?;

    let context = canvas
      .get_context("2d")?
      .ok_or("Failed to get 2d context")?
      .dyn_into::<CanvasRenderingContext2d>()?;

    let width = canvas.width();
    let height = canvas.height();

    context.set_font("16px monospace");
    let metrics = context.measure_text("M")?;
    let char_width = metrics.width();
    let line_height = 20.0;

    Ok(WasmEditor {
      buffer: Buffer::new(),
      canvas,
      context,
      width,
      height,
      char_width,
      line_height,
    })
  }

  pub fn load_content(&mut self, content: String) {
    self.buffer = Buffer::from_string(content);
    self.render();
  }

  pub fn get_content(&self) -> String {
    self.buffer.to_string()
  }

  pub fn handle_key_event(&mut self, event: KeyboardEvent) {
    if let Some(cmd) = self.key_to_command(&event) {
      self.buffer.execute(cmd);
      self.render();
    }
  }

  fn render(&self) {
    self.context.set_fill_style_str("#1e1e1e");
    self
      .context
      .fill_rect(0.0, 0.0, self.width as f64, self.height as f64);

    self.context.set_font("16px monospace");
    self.context.set_fill_style_str("#d4d4d4");

    let lines = self.buffer.lines();
    let (cursor_row, cursor_col) = self.buffer.cursor();

    for (idx, line) in lines.iter().enumerate() {
      let y = (idx as f64 + 1.0) * self.line_height;
      self.context.fill_text(line, 10.0, y).unwrap_or(());
    }

    let cursor_x = 10.0 + (cursor_col as f64 * self.char_width);
    let cursor_y = cursor_row as f64 * self.line_height;

    self.context.set_fill_style_str("#ffffff");
    self
      .context
      .fill_rect(cursor_x, cursor_y + 5.0, 2.0, self.line_height - 5.0);
  }

  pub fn resize(&mut self, width: u32, height: u32) {
    self.width = width;
    self.height = height;
    self.canvas.set_width(width);
    self.canvas.set_height(height);
    self.render();
  }
}

impl WasmEditor {
  fn key_to_command(&self, event: &KeyboardEvent) -> Option<Command> {
    let key = event.key();
    let ctrl = event.ctrl_key();
    let meta = event.meta_key();
    let shift = event.shift_key();

    match (key.as_str(), ctrl || meta) {
      ("ArrowUp", _) => Some(Command::MoveUp),
      ("ArrowDown", _) => Some(Command::MoveDown),
      ("ArrowLeft", _) => Some(Command::MoveLeft),
      ("ArrowRight", _) => Some(Command::MoveRight),
      ("Backspace", _) => Some(Command::Backspace),
      ("Delete", _) => Some(Command::Delete),
      ("Enter", _) => Some(Command::Enter),
      ("Home", false) => Some(Command::Home),
      ("Home", true) => Some(Command::PageHome),
      ("End", false) => Some(Command::End),
      ("End", true) => Some(Command::PageEnd),
      ("Tab", _) => Some(Command::Insert('\t')),
      (key, false) => {
        if key.len() != 1 {
          return None;
        }
        key.chars().next().map(|char| {
          let char = if shift {
            char.to_ascii_uppercase()
          } else {
            char.to_ascii_lowercase()
          };
          Command::Insert(char)
        })
      }
      _ => None,
    }
  }
}
