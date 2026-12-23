use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use super::util::centered_rect;

pub fn draw(frame: &mut Frame) {
    let area = frame.area();

    let [header_area, body_area, footer_area] = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(area);

    draw_header(frame, header_area);
    draw_alert(frame, centered_rect(46, 6, body_area));
    draw_footer(frame, footer_area);
}

fn draw_header(frame: &mut Frame, area: Rect) {
    let text = vec![
        Line::from(Span::styled(
            "lycoris",
            Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "github.com/100121108/lycoris",
            Style::default().fg(Color::DarkGray),
        )),
    ];

    let header = Paragraph::new(text).block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    frame.render_widget(header, area);
}

fn draw_alert(frame: &mut Frame, area: Rect) {
    let text = vec![
        Line::from(Span::styled(
            "elevated privileges required",
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "binding to port 53 requires root",
            Style::default().fg(Color::Gray),
        )),
        Line::from(Span::styled(
            "re-run this with sudo",
            Style::default().fg(Color::Gray),
        )),
    ];

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White))
        .title(Span::styled("Alert", Style::default().fg(Color::Gray)));

    frame.render_widget(Paragraph::new(text).block(block), area);
}

fn draw_footer(frame: &mut Frame, area: Rect) {
    let footer =
        Paragraph::new("press any key to quit").style(Style::default().fg(Color::DarkGray));
    frame.render_widget(footer, area);
}
