use std::{
  fs,
  io::{self, Write},
  path::{Path, PathBuf},
};

use crossterm::{
  cursor::{self, MoveTo},
  event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
  execute, queue,
  style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
  terminal::{self, Clear, ClearType},
};
use syntect::{easy::HighlightLines, parsing::SyntaxSet};
use two_face::{re_exports::syntect, theme::EmbeddedLazyThemeSet};

use crate::{backend::EditorBackend, buffer::Buffer, command::Command};

#[derive(Debug, Clone)]
enum PromptMode {
  Open,
  SaveAs,
}

pub struct TuiBackend {
  should_quit: bool,
  width: u16,
  height: u16,
  scroll_offset: usize,
  message: Option<String>,
  prompt_mode: Option<PromptMode>,
  prompt_input: String,
  syntax_set: SyntaxSet,
  theme_set: EmbeddedLazyThemeSet,
  current_file_extension: Option<String>,
}

impl TuiBackend {
  pub fn new() -> io::Result<Self> {
    terminal::enable_raw_mode()?;
    let (width, height) = terminal::size()?;

    let mut stdout = io::stdout();

    execute!(
      stdout,
      terminal::EnterAlternateScreen,
      cursor::EnableBlinking
    )?;

    Ok(Self {
      should_quit: false,
      width,
      height,
      scroll_offset: 0,
      message: None,
      prompt_mode: None,
      prompt_input: String::new(),
      syntax_set: two_face::syntax::extra_newlines(),
      theme_set: two_face::theme::extra(),
      current_file_extension: None,
    })
  }

  pub fn set_file_extension(&mut self, filepath: &Path) {
    self.current_file_extension = filepath
      .extension()
      .and_then(|ext| ext.to_str())
      .map(|s| s.to_string())
  }

  fn get_highlighter(&self) -> HighlightLines<'_> {
    let syntax = self
      .current_file_extension
      .as_ref()
      .and_then(|ext| self.syntax_set.find_syntax_by_extension(ext))
      .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

    let theme = &self.theme_set[two_face::theme::EmbeddedThemeName::Base16OceanDark];

    HighlightLines::new(syntax, theme)
  }

  pub fn run(&mut self, buffer: &mut Buffer, filepath: &mut Option<PathBuf>) -> io::Result<()> {
    if let Some(path) = filepath {
      self.set_file_extension(&path);
    }

    loop {
      self.render(buffer);

      if let Some(cmd) = self.handle_input() {
        match cmd {
          Command::Quit => break,
          Command::Open(path) => {
            if let Some(path) = path {
              match fs::read_to_string(&path) {
                Ok(content) => {
                  *buffer = Buffer::from_string(content);
                  *filepath = Some(path.clone());
                  self.set_file_extension(&path);
                  self.message = Some(format!("Opened: {}", path.display()));
                  self.scroll_offset = 0;
                }
                Err(e) => self.message = Some(format!("Error opening file: {}", e)),
              }
            } else {
              self.start_prompt(PromptMode::Open);
            }
          }
          Command::Save => {
            if filepath.is_none() {
              self.start_prompt(PromptMode::SaveAs);
            } else {
              self.save_file(buffer, filepath.as_ref().unwrap())?;
            }
          }
          Command::SaveAs(path) => {
            if let Some(path) = path {
              match self.save_file(buffer, &path) {
                Ok(_) => {
                  *filepath = Some(path.clone());
                  self.set_file_extension(&path);
                }
                Err(_) => {}
              }
            } else {
              self.start_prompt(PromptMode::SaveAs);
            }
          }
          Command::New => {
            *filepath = None;
            self.current_file_extension = None;
            buffer.execute(cmd);
            self.update_scroll(buffer);
          }
          _ => {
            buffer.execute(cmd);
            self.update_scroll(buffer);
          }
        }
      }
    }

    self.cleanup()?;
    Ok(())
  }

  fn save_file(&mut self, buffer: &Buffer, path: &Path) -> io::Result<()> {
    match fs::write(path, buffer.to_string()) {
      Ok(_) => {
        self.message = Some(format!("Saved: {}", path.display()));
        Ok(())
      }
      Err(e) => {
        self.message = Some(format!("Error saving: {}", e));
        Err(e)
      }
    }
  }

  fn start_prompt(&mut self, mode: PromptMode) {
    self.prompt_mode = Some(mode);
    self.prompt_input.clear();
  }

  fn check_prompt_result(&mut self) -> Option<Command> {
    if let Some(mode) = self.prompt_mode.take() {
      if !self.prompt_input.is_empty() {
        let path = PathBuf::from(self.prompt_input.clone());
        self.prompt_input.clear();

        return Some(match mode {
          PromptMode::Open => Command::Open(Some(path)),
          PromptMode::SaveAs => Command::SaveAs(Some(path)),
        });
      }
    }
    None
  }

  fn cleanup(&self) -> io::Result<()> {
    let mut stdout = io::stdout();

    execute!(
      stdout,
      ResetColor,
      cursor::Show,
      terminal::LeaveAlternateScreen
    )?;
    terminal::disable_raw_mode()?;
    Ok(())
  }

  fn update_scroll(&mut self, buffer: &Buffer) {
    let (cursor_row, _) = buffer.cursor();
    let visible_lines = (self.height as usize).saturating_sub(2); // Reserve two lines for status bar

    // Scroll down if cursor is below visible area
    if cursor_row >= self.scroll_offset + visible_lines {
      self.scroll_offset = cursor_row - visible_lines + 1;
    }

    // Scroll up if cursor is above visible area
    if cursor_row < self.scroll_offset {
      self.scroll_offset = cursor_row;
    }
  }

  fn draw_status_bar(&self, buffer: &Buffer) -> io::Result<()> {
    let mut stdout = io::stdout();
    let (cursor_row, cursor_col) = buffer.cursor();
    let line_count = buffer.lines().len();

    // Position at bottom
    queue!(
      stdout,
      MoveTo(0, self.height - 2),
      SetBackgroundColor(Color::DarkBlue),
      SetForegroundColor(Color::White)
    )?;

    let status_left = format!(
      " Line {}/{} Col {} ",
      cursor_row + 1,
      line_count,
      cursor_col + 1
    );
    queue!(stdout, Print(&status_left))?;

    let remaining = self.width as usize - status_left.len();
    queue!(stdout, Print(" ".repeat(remaining)))?;

    queue!(
      stdout,
      MoveTo(0, self.height - 1),
      ResetColor,
      Clear(ClearType::CurrentLine)
    )?;

    if let Some(ref mode) = self.prompt_mode {
      let prompt_text = match mode {
        PromptMode::Open => "Open file: ",
        PromptMode::SaveAs => "Save as: ",
      };

      queue!(
        stdout,
        SetForegroundColor(Color::Yellow),
        Print(prompt_text),
        ResetColor,
        Print(&self.prompt_input),
        Print("█")
      )?;
    } else if let Some(msg) = &self.message {
      queue!(stdout, Print(msg))?;
    } else {
      queue!(
        stdout,
        Print("Ctrl+Q: Quit | Ctrl+S: Save | Arrow keys: Move | Ctrl+H: Help")
      )?;
    }

    queue!(stdout, ResetColor)?;
    Ok(())
  }

  fn show_help(&mut self) {
    self.message = Some(
      "HELP: Ctrl+Q=Quit | Ctrl+S=Save | Ctrl+W=SaveAs | Ctrl+O=Open | Ctrl+N=New | Arrows=Move | Home/End=Start/End | PgUp/PgDn=Scroll"
        .to_string(),
    );
  }
}

impl EditorBackend for TuiBackend {
  fn render(&mut self, buffer: &Buffer) {
    let mut stdout = io::stdout();
    let lines = buffer.lines();
    let (cursor_row, cursor_col) = buffer.cursor();
    let visible_lines = (self.height as usize).saturating_sub(2);

    let _ = queue!(stdout, Clear(ClearType::All));

    let mut highlighter = self.get_highlighter();

    for row in 0..visible_lines {
      let file_row = row + self.scroll_offset;
      let _ = queue!(stdout, MoveTo(0, row as u16));

      if file_row < lines.len() {
        let line = &lines[file_row];

        let _ = queue!(
          stdout,
          SetForegroundColor(Color::DarkGrey),
          Print(format!("{:4} ", file_row + 1)),
          ResetColor
        );

        let max_width = (self.width as usize).saturating_sub(5);

        let ranges = highlighter
          .highlight_line(line, &self.syntax_set)
          .unwrap_or_default();

        let mut col_count = 0;
        for (style, text) in ranges {
          if col_count >= max_width {
            break;
          }

          let remaining = max_width - col_count;
          let display_text = if text.len() > remaining {
            &text[..remaining]
          } else {
            text
          };

          let fg = rgb_to_color(style.foreground);
          let _ = queue!(stdout, SetForegroundColor(fg), Print(display_text));

          col_count += display_text.len();
        }
        let _ = queue!(stdout, ResetColor);
      } else {
        let _ = queue!(
          stdout,
          SetForegroundColor(Color::DarkBlue),
          Print("~"),
          ResetColor
        );
      }
    }

    let _ = self.draw_status_bar(buffer);

    let screen_row = cursor_row.saturating_sub(self.scroll_offset) as u16;
    let screen_col = (cursor_col + 5) as u16;
    let _ = queue!(stdout, MoveTo(screen_col, screen_row));

    let _ = stdout.flush();
  }

  fn handle_input(&mut self) -> Option<Command> {
    if let Ok(Event::Key(key_event)) = event::read() {
      if key_event.kind != KeyEventKind::Press && key_event.kind != KeyEventKind::Repeat {
        return None;
      }

      if self.prompt_mode.is_some() {
        return self.process_prompt_key(key_event);
      }

      self.message = None;
      return self.process_key(key_event);
    }
    None
  }

  fn should_quit(&self) -> bool {
    self.should_quit
  }
}

impl TuiBackend {
  fn process_prompt_key(&mut self, key: KeyEvent) -> Option<Command> {
    match key.code {
      KeyCode::Enter => {
        let result = self.check_prompt_result();

        if result.is_none() {
          self.message = Some("Cancelled".into());
        }
        self.prompt_mode = None;

        result
      }
      KeyCode::Esc => {
        self.prompt_mode = None;
        self.prompt_input.clear();
        self.message = Some("Cancelled".into());
        None
      }
      KeyCode::Backspace => {
        self.prompt_input.pop();
        None
      }
      KeyCode::Char(c) => {
        self.prompt_input.push(c);
        None
      }
      _ => None,
    }
  }

  fn process_key(&mut self, key: KeyEvent) -> Option<Command> {
    match (key.code, key.modifiers) {
      (KeyCode::Char('q'), KeyModifiers::CONTROL) => {
        self.should_quit = true;
        Some(Command::Quit)
      }

      (KeyCode::Char('s'), KeyModifiers::CONTROL) => Some(Command::Save),
      (KeyCode::Char('w'), KeyModifiers::CONTROL) => Some(Command::SaveAs(None)),
      (KeyCode::Char('o'), KeyModifiers::CONTROL) => Some(Command::Open(None)),
      (KeyCode::Char('n'), KeyModifiers::CONTROL) => Some(Command::New),

      (KeyCode::Char('h'), KeyModifiers::CONTROL) => {
        self.show_help();
        None
      }

      (KeyCode::Up, _) => Some(Command::MoveUp),
      (KeyCode::Down, _) => Some(Command::MoveDown),
      (KeyCode::Left, _) => Some(Command::MoveLeft),
      (KeyCode::Right, _) => Some(Command::MoveRight),

      (KeyCode::Home, KeyModifiers::CONTROL) => Some(Command::PageHome),
      (KeyCode::End, KeyModifiers::CONTROL) => Some(Command::PageEnd),
      (KeyCode::Home, _) => Some(Command::Home),
      (KeyCode::End, _) => Some(Command::End),

      (KeyCode::Char(c), KeyModifiers::NONE | KeyModifiers::SHIFT) => Some(Command::Insert(c)),
      (KeyCode::Backspace, _) => Some(Command::Backspace),
      (KeyCode::Enter, _) => Some(Command::Enter),
      (KeyCode::Delete, _) => Some(Command::Delete),
      (KeyCode::Tab, _) => Some(Command::Insert('\t')),

      _ => None,
    }
  }
}

impl Drop for TuiBackend {
  fn drop(&mut self) {
    let _ = self.cleanup();
  }
}

fn rgb_to_color(color: syntect::highlighting::Color) -> Color {
  Color::Rgb {
    r: color.r,
    g: color.g,
    b: color.b,
  }
}
