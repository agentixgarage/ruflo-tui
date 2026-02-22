use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::Frame;

use crate::app::App;
use crate::panels;

pub fn draw(f: &mut Frame, app: &App) {
    let size = f.area();

    // Main vertical split: 3 rows + status bar
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(40), // Row 1: Swarm + Agents
            Constraint::Percentage(35), // Row 2: Tasks + Memory
            Constraint::Percentage(22), // Row 3: Performance + Daemon
            Constraint::Length(1),      // Status bar
        ])
        .split(size);

    // Row 1: Swarm | Agents
    let row1 = split_horizontal(rows[0]);
    panels::swarm::render(f, row1[0], app);
    panels::agents::render(f, row1[1], app);

    // Row 2: Tasks | Memory
    let row2 = split_horizontal(rows[1]);
    panels::tasks::render(f, row2[0], app);
    panels::memory::render(f, row2[1], app);

    // Row 3: Performance | Daemon
    let row3 = split_horizontal(rows[2]);
    panels::performance::render(f, row3[0], app);
    panels::daemon::render(f, row3[1], app);

    // Status bar
    panels::status_bar::render(f, rows[3], app);
}

fn split_horizontal(area: Rect) -> Vec<Rect> {
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area)
        .to_vec()
}
