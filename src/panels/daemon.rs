use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::{Block, Borders, Cell, Row, Table};
use ratatui::Frame;

use crate::app::{App, Panel};

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let focused = app.focused == Panel::Daemon;
    let border_style = if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let header = Row::new(vec![
        Cell::from("Worker").style(Style::default().fg(Color::Yellow)),
        Cell::from("Runs").style(Style::default().fg(Color::Yellow)),
        Cell::from("OK").style(Style::default().fg(Color::Yellow)),
        Cell::from("Fail").style(Style::default().fg(Color::Yellow)),
        Cell::from("Avg ms").style(Style::default().fg(Color::Yellow)),
        Cell::from("Next").style(Style::default().fg(Color::Yellow)),
    ])
    .height(1);

    let mut workers: Vec<(&String, &crate::data::WorkerState)> =
        app.daemon_state.workers.iter().collect();
    workers.sort_by_key(|(name, _)| name.to_string());

    let rows: Vec<Row> = if workers.is_empty() {
        vec![Row::new(vec![
            Cell::from("—"),
            Cell::from("daemon not running"),
            Cell::from(""),
            Cell::from(""),
            Cell::from(""),
            Cell::from(""),
        ])
        .style(Style::default().fg(Color::DarkGray))]
    } else {
        workers
            .iter()
            .map(|(name, w)| {
                let running_indicator = if w.is_running { "*" } else { "" };
                let fail_color = if w.failure_count > 0 {
                    Color::Red
                } else {
                    Color::Green
                };
                let next = w
                    .next_run
                    .as_deref()
                    .and_then(|s| s.split('T').nth(1))
                    .map(|t| t.trim_end_matches('Z'))
                    .map(|t| &t[..std::cmp::min(t.len(), 8)])
                    .unwrap_or("—");

                Row::new(vec![
                    Cell::from(format!("{}{}", name, running_indicator)),
                    Cell::from(w.run_count.to_string()),
                    Cell::from(w.success_count.to_string())
                        .style(Style::default().fg(Color::Green)),
                    Cell::from(w.failure_count.to_string())
                        .style(Style::default().fg(fail_color)),
                    Cell::from(format!("{:.0}", w.average_duration_ms)),
                    Cell::from(next.to_string())
                        .style(Style::default().fg(Color::DarkGray)),
                ])
            })
            .collect()
    };

    let widths = [
        ratatui::layout::Constraint::Length(12),
        ratatui::layout::Constraint::Length(5),
        ratatui::layout::Constraint::Length(5),
        ratatui::layout::Constraint::Length(5),
        ratatui::layout::Constraint::Length(7),
        ratatui::layout::Constraint::Min(8),
    ];

    let block = Block::default()
        .title(Span::styled(
            " Daemon Workers ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style);

    let table = Table::new(rows, widths).header(header).block(block);
    f.render_widget(table, area);
}
