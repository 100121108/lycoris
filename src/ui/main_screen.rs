use std::time::Duration;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, List, ListItem, Paragraph, Row, Table},
    Frame,
};

use crate::app::{App, MainFocus, FILTERS, TOGGLES};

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

    let [toggles_area, logs_area] = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .areas(body_area);

    draw_toggles(frame, toggles_area, app);

    let [filters_area, logs_area] = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2 + FILTERS.len() as u16), Constraint::Min(5)])
        .areas(logs_area);

    draw_log_filters(frame, filters_area, app);
    draw_logs(frame, logs_area, app);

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

fn draw_toggles(frame: &mut Frame, area: Rect, app: &App) {
    let [locks_area, connection_area] = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Min(10)])
        .areas(area);

    draw_locks(frame, locks_area, app);
    draw_connection(frame, connection_area, app);
}

fn draw_locks(frame: &mut Frame, area: Rect, app: &App) {
    let focused = app.main_focus == MainFocus::Locks;

    let items: Vec<ListItem> = TOGGLES
        .iter()
        .enumerate()
        .map(|(i, item)| {
            if !item.available {
                return ListItem::new(Line::from(Span::styled(
                    format!("[ ] {} (coming soon)", item.label),
                    Style::default().fg(Color::DarkGray),
                )));
            }

            let enabled = app.toggles.enabled[i];
            let selected = focused && i == app.toggles.selected;
            let marker = if enabled { "[x]" } else { "[ ]" };

            let style = if selected {
                Style::default().add_modifier(Modifier::REVERSED)
            } else if enabled {
                Style::default().fg(Color::White)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            ListItem::new(Line::from(Span::styled(
                format!("{marker} {}", item.label),
                style,
            )))
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(border_style(focused))
            .title(Span::styled("Locks", Style::default().fg(Color::Gray))),
    );

    frame.render_widget(list, area);
}

fn draw_log_filters(frame: &mut Frame, area: Rect, app: &App) {
    let focused = app.main_focus == MainFocus::LogFilters;

    let items: Vec<ListItem> = FILTERS
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let enabled = app.log_filters.enabled[i];
            let selected = focused && i == app.log_filters.selected;
            let marker = if enabled { "[x]" } else { "[ ]" };

            let style = if selected {
                Style::default().add_modifier(Modifier::REVERSED)
            } else if enabled {
                Style::default().fg(Color::White)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            ListItem::new(Line::from(Span::styled(
                format!("{marker} {}", item.label),
                style,
            )))
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(border_style(focused))
            .title(Span::styled("Logging", Style::default().fg(Color::Gray))),
    );

    frame.render_widget(list, area);
}

fn border_style(focused: bool) -> Style {
    if focused {
        Style::default().fg(Color::Gray)
    } else {
        Style::default().fg(Color::DarkGray)
    }
}

fn draw_connection(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(Span::styled("Connection", Style::default().fg(Color::Gray)));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [info_area, _gap, clients_area] = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Length(1), Constraint::Min(0)])
        .areas(inner);

    draw_connection_info(frame, info_area, app);
    draw_client_table(frame, clients_area, app);
}

fn draw_connection_info(frame: &mut Frame, area: Rect, app: &App) {
    let status = if app.clients.is_empty() {
        "waiting for queries"
    } else {
        "active"
    };

    let rows = [
        ("Local IP", app.setup.local_ip.as_str()),
        ("Upstream DNS", app.setup.upstream_dns.as_str()),
        ("Status", status),
    ];

    let lines: Vec<Line> = rows
        .into_iter()
        .map(|(label, value)| {
            Line::from(vec![
                Span::styled(format!("{label:<13}"), Style::default().fg(Color::DarkGray)),
                Span::styled(value, Style::default().fg(Color::Gray)),
            ])
        })
        .collect();

    frame.render_widget(Paragraph::new(lines), area);
}

fn draw_client_table(frame: &mut Frame, area: Rect, app: &App) {
    let header = Row::new(["IP", "Last Seen"])
        .style(Style::default().fg(Color::DarkGray).add_modifier(Modifier::BOLD));

    let rows = app.clients.iter().map(|client| {
        let ago = format_ago(client.last_seen.elapsed().unwrap_or_default());
        Row::new([
            Cell::from(client.ip.clone()).style(Style::default().fg(Color::Gray)),
            Cell::from(ago).style(Style::default().fg(Color::DarkGray)),
        ])
    });

    let widths = [Constraint::Percentage(60), Constraint::Percentage(40)];

    let table = Table::new(rows, widths).header(header);

    frame.render_widget(table, area);
}

fn format_ago(elapsed: Duration) -> String {
    let secs = elapsed.as_secs();
    if secs < 60 {
        format!("{secs}s ago")
    } else if secs < 3600 {
        format!("{}m ago", secs / 60)
    } else {
        format!("{}h ago", secs / 3600)
    }
}

fn draw_logs(frame: &mut Frame, area: Rect, app: &App) {
    let visible = area.height.saturating_sub(2) as usize;

    let filtered: Vec<&str> = app
        .logs
        .iter()
        .filter(|(category, _)| app.log_filters.allows(*category))
        .map(|(_, line)| line.as_str())
        .collect();

    let start = filtered.len().saturating_sub(visible);

    let items: Vec<ListItem> = filtered[start..]
        .iter()
        .map(|line| ListItem::new(*line).style(Style::default().fg(Color::Gray)))
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray))
            .title(Span::styled("Logs", Style::default().fg(Color::Gray))),
    );

    frame.render_widget(list, area);
}

fn draw_footer(frame: &mut Frame, area: Rect) {
    let footer = Paragraph::new("tab: switch panel    up/down: select    enter/space: toggle    q: quit")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(footer, area);
}
