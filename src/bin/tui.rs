use std::io;

fn main() -> io::Result<()> {
  #[cfg(not(feature = "tui"))]
  {
    eprintln!("TUI feature not enabled. Build with: cargo run --bin editor-tui --features tui");
    return Ok(());
  }

  #[cfg(feature = "tui")]
  {
    use std::path::PathBuf;
    use text_editor::buffer::Buffer;
    use text_editor::tui::TuiBackend;

    let args: Vec<String> = std::env::args().collect();

    let mut filepath = if args.len() > 1 {
      Some(PathBuf::from(&args[1]))
    } else {
      None
    };

    let mut buffer = if let Some(ref path) = filepath {
      match std::fs::read_to_string(path) {
        Ok(content) => Buffer::from_string(content),
        Err(e) => {
          eprintln!("Warning: Could not read file '{}': {}", path.display(), e);
          eprintln!("Creating new file...");
          Buffer::new()
        }
      }
    } else {
      Buffer::new()
    };

    let mut backend = TuiBackend::new()?;
    backend.run(&mut buffer, &mut filepath)?;

    if let Some(path) = filepath {
      match std::fs::write(&path, buffer.to_string()) {
        Ok(_) => println!("File saved: {}", path.display()),
        Err(e) => eprintln!("Error saving file: {}", e),
      }
    }

    Ok(())
  }
}