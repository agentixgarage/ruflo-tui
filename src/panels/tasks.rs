use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::{Block, Borders, Cell, Row, Table};
use ratatui::Frame;

use crate::app::{App, Panel};

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let focused = app.focused == Panel::Tasks;
    let border_style = if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let header = Row::new(vec![
        Cell::from("ID").style(Style::default().fg(Color::Yellow)),
        Cell::from("Title").style(Style::default().fg(Color::Yellow)),
        Cell::from("Status").style(Style::default().fg(Color::Yellow)),
        Cell::from("Assignee").style(Style::default().fg(Color::Yellow)),
    ])
    .height(1);

    let rows: Vec<Row> = if app.tasks.is_empty() {
        vec![Row::new(vec![
            Cell::from("—"),
            Cell::from("no tasks"),
            Cell::from("—"),
            Cell::from("—"),
        ])
        .style(Style::default().fg(Color::DarkGray))]
    } else {
        app.tasks
            .iter()
            .map(|t| {
                let status = t.status.as_deref().unwrap_or("unknown");
                let color = match status {
                    "completed" | "done" => Color::Green,
                    "in_progress" | "running" => Color::Yellow,
                    "pending" => Color::White,
                    "failed" | "error" => Color::Red,
                    _ => Color::DarkGray,
                };
                Row::new(vec![
                    Cell::from(t.id.as_deref().unwrap_or("?")),
                    Cell::from(t.title.as_deref().unwrap_or("?")),
                    Cell::from(status).style(Style::default().fg(color)),
                    Cell::from(t.assignee.as_deref().unwrap_or("—")),
                ])
            })
            .collect()
    };

    let widths = [
        ratatui::layout::Constraint::Length(8),
        ratatui::layout::Constraint::Min(20),
        ratatui::layout::Constraint::Length(12),
        ratatui::layout::Constraint::Length(12),
    ];

    let block = Block::default()
        .title(Span::styled(
            " Tasks ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style);

    let table = Table::new(rows, widths).header(header).block(block);
    f.render_widget(table, area);
}
