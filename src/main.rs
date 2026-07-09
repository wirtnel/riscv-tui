mod app;
mod decoder;
mod ui;

use app::{App, ActivePane};
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

fn main() -> Result<(), io::Error> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    loop {
        terminal.draw(|f| ui::render(f, &app))?;

        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Esc => break,
                    KeyCode::Tab => {
                        app.active_pane = match app.active_pane {
                            ActivePane::Input => ActivePane::History,
                            ActivePane::History => ActivePane::Input,
                        };
                    }
                    KeyCode::Char('z') | KeyCode::Char('Z') => {
                        app.is_little_endian = !app.is_little_endian;
                        app.update_preview();
                    }
                    // Handle inputs based on active pane
                    _ => match app.active_pane {
                        ActivePane::Input => match key.code {
                            KeyCode::Char(c) if c.is_ascii_hexdigit() && app.input.len() < 8 => {
                                app.input.push(c);
                                app.update_preview();
                            }
                            KeyCode::Backspace => {
                                app.input.pop();
                                app.update_preview();
                            }
                            KeyCode::Enter | KeyCode::Char(' ') => {
                                app.commit_to_history();
                            }
                            _ => {}
                        },
                        ActivePane::History => match key.code {
                            KeyCode::Up | KeyCode::Char('k') => app.history_up(),
                            KeyCode::Down | KeyCode::Char('j') => app.history_down(),
                            _ => {}
                        },
                    },
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}
