use crate::command::Command;

pub struct Buffer {
  lines: Vec<String>,
  cursor_row: usize,
  cursor_col: usize,
}

impl Buffer {
  pub fn new() -> Self {
    Self {
      lines: vec![String::new()],
      cursor_row: 0,
      cursor_col: 0,
    }
  }

  pub fn from_string(content: String) -> Self {
    let lines: Vec<String> = content.lines().map(String::from).collect();
    let lines = if lines.is_empty() {
      vec![String::new()]
    } else {
      lines
    };

    Self {
      lines,
      cursor_row: 0,
      cursor_col: 0,
    }
  }

  pub fn execute(&mut self, cmd: Command) {
    match cmd {
      Command::MoveUp => self.move_up(),
      Command::MoveDown => self.move_down(),
      Command::MoveLeft => self.move_left(),
      Command::MoveRight => self.move_right(),
      Command::Insert(c) => self.insert_char(c),
      Command::Backspace => self.backspace(),
      Command::Delete => self.delete(),
      Command::Enter => self.insert_newline(),
      Command::PageUp => self.page_up(),
      Command::PageDown => self.page_down(),
      Command::Home => self.cursor_col = 0,
      Command::End => self.cursor_col = self.current_line().len(),
      Command::PageHome => {
        self.cursor_row = 0;
        self.cursor_col = 0;
      }
      Command::PageEnd => {
        self.cursor_row = self.lines.len() - 1;
        self.cursor_col = self.current_line().len();
      }
      Command::MoveTo(row, col) => self.move_to(row, col),
      Command::New => {
        self.lines.clear();
        self.lines.push(String::new());
      }
      Command::Quit | Command::Save | Command::SaveAs(_) | Command::Open(_) => {}
    }
  }

  pub fn lines(&self) -> &[String] {
    &self.lines
  }

  pub fn cursor(&self) -> (usize, usize) {
    (self.cursor_row, self.cursor_col)
  }

  fn current_line(&self) -> &str {
    &self.lines[self.cursor_row]
  }

  fn current_line_mut(&mut self) -> &mut String {
    &mut self.lines[self.cursor_row]
  }

  fn move_up(&mut self) {
    if self.cursor_row > 0 {
      self.cursor_row -= 1;
      self.clamp_cursor();
    }
  }

  fn move_down(&mut self) {
    if self.cursor_row < self.lines.len() - 1 {
      self.cursor_row += 1;
      self.clamp_cursor();
    }
  }

  fn move_left(&mut self) {
    if self.cursor_col > 0 {
      self.cursor_col -= 1;
    } else if self.cursor_row > 0 {
      self.cursor_row -= 1;
      self.cursor_col = self.current_line().len();
    }
  }

  fn move_right(&mut self) {
    if self.cursor_col < self.current_line().len() {
      self.cursor_col += 1;
    } else if self.cursor_row < self.lines.len() - 1 {
      self.cursor_row += 1;
      self.cursor_col = 0;
    }
  }

  fn move_to(&mut self, row: Option<usize>, col: Option<usize>) {
    if let Some(row) = row {
      self.cursor_row = row;
      self.clamp_cursor();
    }

    if let Some(col) = col {
      self.cursor_col = col;
    }
  }

  fn insert_char(&mut self, c: char) {
    let idx = self.cursor_col;
    let line = self.current_line_mut();
    line.insert(idx, c);
    self.cursor_col += 1;
  }

  fn backspace(&mut self) {
    if self.cursor_col > 0 {
      let idx = self.cursor_col - 1;
      self.current_line_mut().remove(idx);
      self.cursor_col -= 1;
    } else if self.cursor_row > 0 {
      let line = self.lines.remove(self.cursor_row);
      self.cursor_row -= 1;
      self.cursor_col = self.current_line().len();
      self.current_line_mut().push_str(&line);
    }
  }

  fn delete(&mut self) {
    if self.cursor_col < self.current_line().len() {
      let idx = self.cursor_col;
      self.current_line_mut().remove(idx);
    } else if self.cursor_row < self.lines.len() - 1 {
      let next_line = self.lines.remove(self.cursor_row + 1);
      self.current_line_mut().push_str(&next_line);
    }
  }

  fn insert_newline(&mut self) {
    let idx = self.cursor_col;
    let line = self.current_line_mut();
    let remainder = line.split_off(idx);
    self.lines.insert(self.cursor_row + 1, remainder);
    self.cursor_row += 1;
    self.cursor_col = 0;
  }

  fn page_up(&mut self) {
    self.cursor_row = self.cursor_row.saturating_sub(10);
    self.clamp_cursor();
  }

  fn page_down(&mut self) {
    self.cursor_row = (self.cursor_row + 10).min(self.lines.len() - 1);
    self.clamp_cursor();
  }

  fn clamp_cursor(&mut self) {
    let line_len = self.current_line().len();
    if self.cursor_col > line_len {
      self.cursor_col = line_len;
    }
  }

  pub fn to_string(&self) -> String {
    self.lines.join("\n")
  }
}
