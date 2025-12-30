use crate::{buffer::Buffer, command::Command};

pub trait EditorBackend {
  fn render(&mut self, buffer: &Buffer);
  fn handle_input(&mut self) -> Option<Command>;
  fn should_quit(&self) -> bool;
}
