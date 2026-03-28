use anyhow::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;
use std::io;

mod app;
mod drill;
mod progress;
mod sim;
mod ui;

fn main() -> Result<()> {
    // Check if we're running in a proper terminal
    if !atty::is(atty::Stream::Stdout) {
        eprintln!("Error: This application requires a terminal to run.");
        eprintln!("Please run it in an interactive terminal.");
        std::process::exit(1);
    }

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Run app (catch panics to restore terminal)
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| app::run(&mut terminal)));

    // Teardown terminal (always runs)
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    // Re-raise panic if there was one
    match result {
        Ok(inner) => inner,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}
