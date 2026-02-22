# Contributing to ruflo-tui

Thanks for your interest in contributing! Here's how to get started.

## Development Setup

```bash
git clone https://github.com/agentixgarage/ruflo-tui.git
cd ruflo-tui
cargo build
```

### Prerequisites

- Rust 1.77+
- A project with claude-flow initialized (for testing)

## Running Locally

```bash
# Point at a claude-flow project
cargo run -- -d /path/to/project

# With faster ticks
cargo run -- -d /path/to/project -t 1
```

## Project Structure

```
src/
  main.rs       # CLI args, event loop, terminal setup
  app.rs        # App state, tier-based refresh logic
  data.rs       # All data structs (serde models)
  source.rs     # DataSource — file reads, SQLite, CLI subprocess calls
  ui.rs         # Layout grid (3 rows x 2 columns + status bar)
  panels/
    swarm.rs        # Swarm Topology panel
    agents.rs       # Agents table
    tasks.rs        # Tasks table
    memory.rs       # Memory / AgentDB panel
    performance.rs  # Performance metrics panel
    daemon.rs       # Daemon Workers table
    status_bar.rs   # Bottom status bar
```

## How It Works

ruflo-tui reads from three tiers of data sources:

1. **Tier 1 (files)** — JSON/YAML in `.claude-flow/` (refreshed every 2s)
2. **Tier 2 (SQLite)** — `.swarm/memory.db` for AgentDB stats (refreshed every 4s)
3. **Tier 3 (CLI)** — `npx @claude-flow/cli agent list`, `task list`, and `statusline.cjs` (refreshed every 10s)

## Making Changes

1. Fork the repo and create a branch
2. Make your changes
3. Run `cargo build` and `cargo clippy` to check for issues
4. Test against a real claude-flow project
5. Open a PR with a clear description

## Code Style

- Follow standard Rust conventions (`cargo fmt`)
- Keep panel rendering functions focused — one file per panel
- Data structs go in `data.rs`, data fetching in `source.rs`
- Use `serde(default)` on all fields to handle missing/optional JSON keys gracefully

## Reporting Issues

Open an issue at [github.com/agentixgarage/ruflo-tui/issues](https://github.com/agentixgarage/ruflo-tui/issues) with:
- What you expected
- What happened
- Your `ruflo-tui --version` and `npx @claude-flow/cli@latest --version`
