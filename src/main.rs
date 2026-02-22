#![allow(dead_code)]

mod app;
mod data;
mod panels;
mod source;
mod ui;

use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::Result;
use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use crate::app::{App, Panel};

#[derive(Parser)]
#[command(name = "ruflo-tui", about = "Real-time TUI dashboard for claude-flow")]
struct Cli {
    /// Project root directory (defaults to current directory)
    #[arg(short = 'd', long, default_value = ".")]
    dir: PathBuf,

    /// Tick rate in seconds
    #[arg(short = 't', long, default_value = "1")]
    tick: u64,

    /// Skip CLI subprocess calls (tier 3)
    #[arg(long)]
    no_cli: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let root = std::fs::canonicalize(&cli.dir)?;
    let mut app = App::new(root, cli.no_cli);

    // Initial full refresh
    app.refresh_all();

    // Setup terminal
    enable_raw_mode()?;
    io::stdout().execute(EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let tick_duration = Duration::from_secs(cli.tick);
    let mut last_tick = Instant::now();

    loop {
        // Draw
        terminal.draw(|f| ui::draw(f, &app))?;

        // Poll events with timeout
        let timeout = tick_duration.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Tab => {
                        if key.modifiers.contains(KeyModifiers::SHIFT) {
                            app.focused = app.focused.prev();
                        } else {
                            app.focused = app.focused.next();
                        }
                    }
                    KeyCode::BackTab => {
                        app.focused = app.focused.prev();
                    }
                    KeyCode::Char('r') => app.refresh_all(),
                    KeyCode::Char('1') => app.focused = Panel::Swarm,
                    KeyCode::Char('2') => app.focused = Panel::Agents,
                    KeyCode::Char('3') => app.focused = Panel::Tasks,
                    KeyCode::Char('4') => app.focused = Panel::Memory,
                    KeyCode::Char('5') => app.focused = Panel::Performance,
                    KeyCode::Char('6') => app.focused = Panel::Daemon,
                    _ => {}
                }
            }
        }

        // Tick-based refresh
        if last_tick.elapsed() >= tick_duration {
            app.tick_refresh(2, 4, 10);
            last_tick = Instant::now();
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
