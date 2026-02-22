use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::app::App;

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let daemon_status = if app.daemon_state.running {
        Span::styled("RUNNING", Style::default().fg(Color::Green))
    } else {
        Span::styled("STOPPED", Style::default().fg(Color::Red))
    };

    let session_id = app
        .session
        .id
        .as_deref()
        .unwrap_or("no session");

    let line = Line::from(vec![
        Span::styled(" Daemon: ", Style::default().fg(Color::Gray)),
        daemon_status,
        Span::styled("  |  Session: ", Style::default().fg(Color::Gray)),
        Span::styled(session_id, Style::default().fg(Color::White)),
        Span::styled("  |  Refresh: ", Style::default().fg(Color::Gray)),
        Span::styled(&app.last_refresh, Style::default().fg(Color::White)),
        Span::styled(
            "  |  Tab:cycle  1-6:jump  r:refresh  q:quit",
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::DIM),
        ),
    ]);

    let paragraph = Paragraph::new(line);
    f.render_widget(paragraph, area);
}
