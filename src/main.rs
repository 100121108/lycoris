mod app;
mod dns;
mod event;
mod log;
mod net;
mod privilege;
mod rules;
mod tls;
mod tui;
mod ui;

use std::time::Duration;

use crossterm::event::{KeyCode, KeyEventKind};

use app::{App, Screen};
use event::{Event, EventHandler};

fn main() -> std::io::Result<()> {
    let mut terminal = tui::init()?;
    let mut app = App::new();
    let mut events = EventHandler::new(Duration::from_millis(250));

    while !app.should_quit {
        app.poll_dns_events();
        app.poll_tls_events();
        terminal.draw(|frame| ui::draw(frame, &app))?;

        if let Event::Key(key) = events.next()? {
            if key.kind == KeyEventKind::Press {
                handle_key(&mut app, key.code);
            }
        }
    }

    tui::restore()
}

fn handle_key(app: &mut App, code: KeyCode) {
    match app.screen {
        Screen::PrivilegeRequired => app.quit(),
        Screen::Setup => handle_setup_key(app, code),
        Screen::Main => handle_main_key(app, code),
    }
}

fn handle_setup_key(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Esc => app.quit(),
        KeyCode::Tab | KeyCode::Down => app.setup.next_field(),
        KeyCode::BackTab | KeyCode::Up => app.setup.previous_field(),
        KeyCode::Enter => app.submit_setup(),
        KeyCode::Backspace => app.setup.pop_char(),
        KeyCode::Char(c) => app.setup.push_char(c),
        _ => {}
    }
}

fn handle_main_key(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Char('q') | KeyCode::Esc => app.quit(),
        KeyCode::Tab => app.toggle_focus(),
        KeyCode::Down => app.select_next(),
        KeyCode::Up => app.select_previous(),
        KeyCode::Enter | KeyCode::Char(' ') => app.activate_selected(),
        _ => {}
    }
}
