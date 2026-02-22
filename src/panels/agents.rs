use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::{Block, Borders, Cell, Row, Table};
use ratatui::Frame;

use crate::app::{App, Panel};

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let focused = app.focused == Panel::Agents;
    let border_style = if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let header = Row::new(vec![
        Cell::from("Name").style(Style::default().fg(Color::Yellow)),
        Cell::from("Type").style(Style::default().fg(Color::Yellow)),
        Cell::from("Status").style(Style::default().fg(Color::Yellow)),
    ])
    .height(1);

    let rows: Vec<Row> = if app.agents.is_empty() {
        vec![Row::new(vec![
            Cell::from("—"),
            Cell::from("no agents"),
            Cell::from("—"),
        ])
        .style(Style::default().fg(Color::DarkGray))]
    } else {
        app.agents
            .iter()
            .map(|a| {
                let status = a.status.as_deref().unwrap_or("unknown");
                let color = match status {
                    "running" | "active" => Color::Green,
                    "idle" => Color::Yellow,
                    "error" | "failed" => Color::Red,
                    _ => Color::DarkGray,
                };
                Row::new(vec![
                    Cell::from(a.name.as_deref().unwrap_or("?")),
                    Cell::from(a.agent_type.as_deref().unwrap_or("?")),
                    Cell::from(status).style(Style::default().fg(color)),
                ])
            })
            .collect()
    };

    let widths = [
        ratatui::layout::Constraint::Percentage(40),
        ratatui::layout::Constraint::Percentage(30),
        ratatui::layout::Constraint::Percentage(30),
    ];

    let block = Block::default()
        .title(Span::styled(
            " Agents ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style);

    let table = Table::new(rows, widths).header(header).block(block);
    f.render_widget(table, area);
}
