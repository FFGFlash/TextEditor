use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
  Quit,
  MoveUp,
  MoveDown,
  MoveLeft,
  MoveRight,
  Insert(char),
  Backspace,
  Delete,
  Enter,
  PageUp,
  PageDown,
  Home,
  End,
  PageHome,
  PageEnd,
  MoveTo(Option<usize>, Option<usize>),
  Save,
  SaveAs(Option<PathBuf>),
  Open(Option<PathBuf>),
  New,
}
