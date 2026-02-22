# ruflo-tui

Real-time TUI dashboard for [claude-flow](https://github.com/ruvnet/claude-flow) — **htop for your AI swarm**.

Monitor agents, tasks, memory, daemon workers, and performance metrics from your terminal while claude-flow orchestrates your development workflow.

```
┌─ Swarm Topology ──────────────────┬─ Agents ──────────────────────────┐
│ Topology: hierarchical-mesh       │ Name              Type     Status │
│ Status:   ACTIVE  4/15 agents     │ sresquad-lead     coord    idle   │
│ Domains:  3/5  DDD: 60%          │ sresquad-coder-1  coder    idle   │
│ Learning: 142 patterns  14 sess   │ sresquad-tester   tester   idle   │
│ ADRs 6/6 (100%)  Hooks 10/17     │ sresquad-research researcher busy │
├─ Tasks ───────────────────────────┼─ Memory / AgentDB ────────────────┤
│ ID     Title         Status  Asgn │ Backend: hybrid  HNSW: ON        │
│ m11r3  Phase 3 re..  pending sre  │ Vectors: 3104  Size: 284KB       │
│ uchjpu Phase 3 re..  pending sre  │ Patterns: 0  Trajectories: 0     │
│                                   │ Sessions: 0  Cache: 100  NS: 1   │
├─ Performance ─────────────────────┼─ Daemon Workers ──────────────────┤
│ Session:  session-177174...       │ Worker       Runs OK Fail Avg ms  │
│ Edits: 41  Cmds: 0  Errs: 0      │ audit           0  0    0    0    │
│ Routing: 0% (0 decisions)        │ consolidate     0  0    0    0    │
│ CVEs: 0/3 fixed  PENDING         │ map             0  0    0    0    │
│ Memory: 750MB  Intel: 31%        │ optimize        0  0    0    0    │
└───────────────────────────────────┴───────────────────────────────────┘
 Daemon: RUNNING | Session: session-... | Refresh: 19:51:03
```

## Requirements

- **Rust** 1.77+ (for building from source)
- **claude-flow** daemon running in the target project (`npx @claude-flow/cli@latest daemon start`)
- **Node.js** 18+ (used by claude-flow CLI and statusline helper)

## Installation

### From source

```bash
git clone https://github.com/agentixgarage/ruflo-tui.git
cd ruflo-tui
cargo install --path .
```

### Build without installing

```bash
git clone https://github.com/agentixgarage/ruflo-tui.git
cd ruflo-tui
cargo build --release
# Binary at ./target/release/ruflo-tui
```

## Usage

Point ruflo-tui at any project directory that has claude-flow initialized:

```bash
# Monitor current directory
ruflo-tui

# Monitor a specific project
ruflo-tui -d /path/to/your/project

# Faster refresh (500ms tick)
ruflo-tui -d /path/to/project -t 1

# Offline mode — skip CLI calls, only read local files + SQLite
ruflo-tui -d /path/to/project --no-cli
```

### CLI Options

| Flag | Description | Default |
|------|-------------|---------|
| `-d, --dir <PATH>` | Project root directory | `.` (current dir) |
| `-t, --tick <SECS>` | Tick rate in seconds | `1` |
| `--no-cli` | Skip CLI subprocess calls (tier 3 data) | `false` |

### Keyboard Controls

| Key | Action |
|-----|--------|
| `q` / `Esc` | Quit |
| `Tab` | Focus next panel |
| `Shift+Tab` | Focus previous panel |
| `r` | Force refresh all data |
| `1`-`6` | Jump to panel (Swarm, Agents, Tasks, Memory, Performance, Daemon) |

## Dashboard Panels

### Swarm Topology
Swarm configuration, coordination status, DDD domain progress, learning patterns/sessions, ADR compliance, and hooks status.

### Agents
Live agent list from claude-flow's agent registry showing name, type (coordinator/coder/tester/researcher), and status (idle/running/busy/error).

### Tasks
Active and pending tasks from claude-flow's task system with ID, description, status, and assignee.

### Memory / AgentDB
Memory backend configuration (hybrid/sqlite), HNSW index status, vector count, DB size, patterns, trajectories, sessions, cache slots, and namespace count.

### Performance
Current session metrics (edits, commands, errors), 3-tier model routing accuracy, CVE security status, system memory, intelligence score, and test coverage.

### Daemon Workers
Status of all background daemon workers (audit, consolidate, document, map, optimize, predict, testgaps) with run counts, success/failure rates, average duration, and next scheduled run.

## Data Architecture

ruflo-tui uses a **3-tier refresh strategy** to balance freshness with performance:

| Tier | Source | Refresh | Data |
|------|--------|---------|------|
| **1** | Local files (`.claude-flow/*.json`, `.yaml`) | 2s | Daemon state, config, session, progress, learning, security |
| **2** | SQLite (`.swarm/memory.db`) | 4s | Vector counts, patterns, trajectories, sessions |
| **3** | CLI subprocesses + statusline.cjs | 10s | Agents, tasks, live system stats |

### Project Structure Expected

ruflo-tui reads from a standard claude-flow project layout:

```
your-project/
├── .claude-flow/
│   ├── config.yaml              # Swarm + memory + neural config
│   ├── daemon-state.json        # Worker run counts and schedules
│   ├── daemon.pid               # Daemon process ID
│   ├── tasks/store.json         # Task store
│   ├── sessions/current.json    # Active session metrics
│   ├── metrics/
│   │   ├── v3-progress.json     # Domain + DDD + learning progress
│   │   ├── learning.json        # Routing accuracy, pattern stats
│   │   └── swarm-activity.json  # Swarm coordination state
│   └── security/
│       └── audit-status.json    # CVE scan results
├── .swarm/
│   ├── memory.db                # AgentDB SQLite database
│   └── hnsw.index               # HNSW vector index
└── .claude/
    └── helpers/
        └── statusline.cjs       # Live stats helper (optional)
```

## Quick Start

```bash
# 1. In your project, initialize and start claude-flow
cd /path/to/your/project
npx @claude-flow/cli@latest init --wizard
npx @claude-flow/cli@latest daemon start

# 2. In another terminal, launch the TUI
ruflo-tui -d /path/to/your/project
```

## Troubleshooting

### "no agents" even though claude-flow is running agents

- Ensure agents are spawned via `claude-flow agent spawn` or `claude-flow swarm init`, not just Claude Code's Task tool (those are internal to Claude Code and not visible to the CLI).
- Press `r` to force refresh.

### "no tasks" in the Tasks panel

- Verify tasks exist: `npx @claude-flow/cli@latest task list --format json`
- The CLI returns a `{"tasks": [...]}` wrapper — ruflo-tui handles both wrapped and flat formats.

### Daemon Workers all show 0 runs

- Workers run on scheduled intervals. Check the "Next" column for upcoming run times.
- Ensure the daemon is running: `npx @claude-flow/cli@latest daemon start`

### Panels show stale data

- Tier 3 data (agents, tasks, statusline) refreshes every 10 seconds. Press `r` for immediate refresh.
- Use `-t 1` for faster tick rate (but note Tier 3 still uses its own 10s interval).

### `--no-cli` mode

If the CLI is slow or unavailable, use `--no-cli` to disable Tier 3 subprocess calls. The dashboard will still show data from local files and SQLite.

## License

MIT
