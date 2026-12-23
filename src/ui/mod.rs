mod main_screen;
mod privilege;
mod setup;
mod util;

use ratatui::Frame;

use crate::app::{App, Screen};

pub fn draw(frame: &mut Frame, app: &App) {
    match app.screen {
        Screen::PrivilegeRequired => privilege::draw(frame),
        Screen::Setup => setup::draw(frame, app),
        Screen::Main => main_screen::draw(frame, app),
    }
}
