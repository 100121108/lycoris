use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::{App, SetupField};

use super::util::centered_rect;

pub fn draw(frame: &mut Frame, app: &App) {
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
    draw_form(frame, centered_rect(44, 7, body_area), app);
    draw_footer(frame, footer_area);
}

fn draw_header(frame: &mut Frame, area: Rect) {
    let text = vec![
        Line::from(Span::styled(
            "lycoris — setup",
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

fn draw_form(frame: &mut Frame, area: Rect, app: &App) {
    let [ip_area, _gap, dns_area] = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Length(3),
        ])
        .areas(area);

    draw_field(frame, ip_area, app, SetupField::LocalIp);
    draw_field(frame, dns_area, app, SetupField::UpstreamDns);
}

fn draw_field(frame: &mut Frame, area: Rect, app: &App, field: SetupField) {
    let focused = app.setup.focused == field;

    let border_style = if focused {
        Style::default().fg(Color::White)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let text_style = if focused {
        Style::default().fg(Color::White)
    } else {
        Style::default().fg(Color::Gray)
    };

    let value = app.setup.field(field);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(Span::styled(field.label(), Style::default().fg(Color::Gray)));

    let paragraph = Paragraph::new(Line::from(Span::styled(value, text_style))).block(block);
    frame.render_widget(paragraph, area);

    if focused {
        frame.set_cursor_position((area.x + 1 + value.chars().count() as u16, area.y + 1));
    }
}

fn draw_footer(frame: &mut Frame, area: Rect) {
    let footer = Paragraph::new("tab: switch field    enter: continue    esc: quit")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(footer, area);
}
