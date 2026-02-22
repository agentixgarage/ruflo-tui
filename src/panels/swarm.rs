use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::app::{App, Panel};

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let focused = app.focused == Panel::Swarm;
    let border_style = if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let sl = &app.statusline;
    let cfg = &app.config;

    let topology = cfg.swarm.topology.as_deref().unwrap_or("hierarchical-mesh");

    // Prefer statusline live data, fall back to file data.
    // Include sub-agents (Claude Code Task agents) when swarm reports 0.
    let registered = if sl.swarm.max_agents > 0 {
        sl.swarm.active_agents
    } else {
        app.v3_progress.swarm.active_agents
    };
    let active_agents = if registered > 0 {
        registered
    } else {
        // Fall back to actual agents list (which may include synthesized sub-agents)
        app.agents.len() as u32
    };
    let max_agents = if sl.swarm.max_agents > 0 {
        sl.swarm.max_agents
    } else {
        app.v3_progress.swarm.max_agents
    };
    let coordination = sl.swarm.coordination_active;

    let active_str = if coordination { "ACTIVE" } else { "idle" };
    let active_color = if coordination {
        Color::Green
    } else {
        Color::DarkGray
    };

    let domains_done = if sl.v3_progress.total_domains > 0 {
        sl.v3_progress.domains_completed
    } else {
        app.v3_progress.domains.completed
    };
    let domains_total = if sl.v3_progress.total_domains > 0 {
        sl.v3_progress.total_domains
    } else {
        app.v3_progress.domains.total
    };
    let ddd_pct = if sl.v3_progress.total_domains > 0 {
        sl.v3_progress.ddd_progress
    } else {
        app.v3_progress.ddd.progress
    };
    let patterns = if sl.v3_progress.total_domains > 0 {
        sl.v3_progress.patterns_learned
    } else {
        app.v3_progress.learning.patterns_learned
    };
    let sessions = if sl.v3_progress.total_domains > 0 {
        sl.v3_progress.sessions_completed
    } else {
        app.v3_progress.learning.sessions_completed
    };

    // ADR + hooks info from statusline
    let adr_line = if sl.adrs.count > 0 {
        format!(
            "ADRs {}/{} ({}%)  Hooks {}/{}",
            sl.adrs.implemented,
            sl.adrs.count,
            sl.adrs.compliance,
            sl.hooks.enabled,
            sl.hooks.total
        )
    } else {
        String::new()
    };

    let mut lines = vec![
        Line::from(vec![
            Span::styled(" Topology: ", Style::default().fg(Color::Gray)),
            Span::styled(topology, Style::default().fg(Color::Yellow)),
        ]),
        Line::from(vec![
            Span::styled(" Status:   ", Style::default().fg(Color::Gray)),
            Span::styled(active_str, Style::default().fg(active_color)),
            Span::raw("  "),
            Span::styled(
                format!("{}/{} agents", active_agents, max_agents),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(vec![
            Span::styled(" Domains:  ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{}/{}", domains_done, domains_total),
                Style::default().fg(Color::Cyan),
            ),
            Span::styled(
                format!("  DDD: {}%", ddd_pct),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(vec![
            Span::styled(" Learning: ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{} patterns", patterns),
                Style::default().fg(Color::Magenta),
            ),
            Span::styled(
                format!("  {} sessions", sessions),
                Style::default().fg(Color::White),
            ),
        ]),
    ];

    if !adr_line.is_empty() {
        lines.push(Line::from(vec![
            Span::styled(" ", Style::default()),
            Span::styled(adr_line, Style::default().fg(Color::Green)),
        ]));
    }

    let block = Block::default()
        .title(Span::styled(
            " Swarm Topology ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style);

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);
}
