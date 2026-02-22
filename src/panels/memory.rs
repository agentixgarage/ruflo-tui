use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::app::{App, Panel};

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let focused = app.focused == Panel::Memory;
    let border_style = if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let cfg = &app.config.memory;
    let db = &app.memory_stats;
    let sl = &app.statusline.agentdb;

    let backend = cfg.backend.as_deref().unwrap_or("unknown");

    // Prefer statusline live data for HNSW/vectors
    let hnsw_on = cfg.enable_hnsw || sl.has_hnsw;
    let hnsw_str = if hnsw_on { "ON" } else { "OFF" };
    let hnsw_color = if hnsw_on { Color::Green } else { Color::DarkGray };

    // Use statusline vector count if available, else SQLite
    let vector_count = if sl.vector_count > 0 {
        sl.vector_count as u64
    } else {
        db.entry_count
    };
    let db_size = if sl.db_size_kb > 0 {
        format!("{}KB", sl.db_size_kb)
    } else {
        "—".to_string()
    };

    let lines = vec![
        Line::from(vec![
            Span::styled(" Backend:  ", Style::default().fg(Color::Gray)),
            Span::styled(backend, Style::default().fg(Color::Yellow)),
            Span::raw("  HNSW: "),
            Span::styled(hnsw_str, Style::default().fg(hnsw_color)),
        ]),
        Line::from(vec![
            Span::styled(" Vectors:  ", Style::default().fg(Color::Gray)),
            Span::styled(
                vector_count.to_string(),
                Style::default().fg(Color::White),
            ),
            Span::styled("  Size: ", Style::default().fg(Color::Gray)),
            Span::styled(db_size, Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled(" Patterns: ", Style::default().fg(Color::Gray)),
            Span::styled(
                db.pattern_count.to_string(),
                Style::default().fg(Color::White),
            ),
            Span::styled("  Trajectories: ", Style::default().fg(Color::Gray)),
            Span::styled(
                db.trajectory_count.to_string(),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(vec![
            Span::styled(" Sessions: ", Style::default().fg(Color::Gray)),
            Span::styled(
                db.session_count.to_string(),
                Style::default().fg(Color::White),
            ),
            Span::styled("  Cache: ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{} slots", cfg.cache_size),
                Style::default().fg(Color::White),
            ),
            Span::styled("  NS: ", Style::default().fg(Color::Gray)),
            Span::styled(
                sl.namespaces.to_string(),
                Style::default().fg(Color::White),
            ),
        ]),
    ];

    let block = Block::default()
        .title(Span::styled(
            " Memory / AgentDB ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style);

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);
}
