use ratatui::layout::{Constraint, Direction, Flex, Layout, Rect};

pub fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let [area] = Layout::default()
        .direction(Direction::Vertical)
        .flex(Flex::Center)
        .constraints([Constraint::Length(height)])
        .areas(area);
    let [area] = Layout::default()
        .direction(Direction::Horizontal)
        .flex(Flex::Center)
        .constraints([Constraint::Length(width)])
        .areas(area);
    area
}
