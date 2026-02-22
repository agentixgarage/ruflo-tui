use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::app::{App, Panel};

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let focused = app.focused == Panel::Performance;
    let border_style = if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let sess = &app.session;
    let lm = &app.learning_metrics;
    let sl = &app.statusline;

    // Prefer statusline CVE data over stale file
    let cves_fixed = if sl.security.total_cves > 0 {
        sl.security.cves_fixed
    } else {
        app.audit_status.cves_fixed
    };
    let cves_total = if sl.security.total_cves > 0 {
        sl.security.total_cves
    } else {
        app.audit_status.total_cves
    };
    let sec_status = sl
        .security
        .status
        .as_deref()
        .or(app.audit_status.status.as_deref())
        .unwrap_or("—");

    let sess_id = sess.id.as_deref().unwrap_or("none");

    let accuracy_pct = (lm.routing.accuracy * 100.0) as u32;
    let accuracy_color = if accuracy_pct >= 80 {
        Color::Green
    } else if accuracy_pct >= 50 {
        Color::Yellow
    } else {
        Color::Red
    };

    let cve_color = if cves_fixed >= cves_total {
        Color::Green
    } else {
        Color::Red
    };

    let mut lines = vec![
        Line::from(vec![
            Span::styled(" Session:  ", Style::default().fg(Color::Gray)),
            Span::styled(sess_id, Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled(" Edits: ", Style::default().fg(Color::Gray)),
            Span::styled(
                sess.metrics.edits.to_string(),
                Style::default().fg(Color::White),
            ),
            Span::raw("  Cmds: "),
            Span::styled(
                sess.metrics.commands.to_string(),
                Style::default().fg(Color::White),
            ),
            Span::raw("  Errs: "),
            Span::styled(
                sess.metrics.errors.to_string(),
                Style::default().fg(if sess.metrics.errors > 0 {
                    Color::Red
                } else {
                    Color::Green
                }),
            ),
        ]),
        Line::from(vec![
            Span::styled(" Routing:  ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{}%", accuracy_pct),
                Style::default().fg(accuracy_color),
            ),
            Span::styled(
                format!(" ({} decisions)", lm.routing.decisions),
                Style::default().fg(Color::DarkGray),
            ),
        ]),
        Line::from(vec![
            Span::styled(" CVEs:     ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{}/{} fixed", cves_fixed, cves_total),
                Style::default().fg(cve_color),
            ),
            Span::raw("  "),
            Span::styled(sec_status, Style::default().fg(Color::DarkGray)),
        ]),
    ];

    // System stats from statusline
    if sl.system.memory_mb > 0 {
        lines.push(Line::from(vec![
            Span::styled(" Memory:   ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{}MB", sl.system.memory_mb),
                Style::default().fg(Color::White),
            ),
            Span::styled("  Intel: ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{}%", sl.system.intelligence_pct),
                Style::default().fg(Color::Cyan),
            ),
            Span::styled("  Tests: ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!(
                    "{} files/{} cases",
                    sl.tests.test_files, sl.tests.test_cases
                ),
                Style::default().fg(Color::White),
            ),
        ]));
    }

    let block = Block::default()
        .title(Span::styled(
            " Performance ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style);

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);
}
