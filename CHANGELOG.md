# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.1] - 2026-02-22

### Fixed
- Agent names and types now display correctly (map `agentId`/`agentType` from CLI)
- Tasks panel now parses the `{"tasks": [...]}` wrapper from `claude-flow task list`
- Task IDs shortened for readability, long descriptions truncated
- `assignedTo` array field properly deserialized as comma-separated string
- Swarm agent count reflects actual agent list when `swarm-activity.json` is stale

### Changed
- Agents panel derives from in-progress tasks in the store when CLI returns no agents

## [0.1.0] - 2026-02-22

### Added
- Initial release
- 6-panel dashboard: Swarm Topology, Agents, Tasks, Memory/AgentDB, Performance, Daemon Workers
- 3-tier data refresh: files (2s), SQLite (4s), CLI + statusline (10s)
- Keyboard navigation: Tab/Shift-Tab, 1-6 panel jump, r to refresh, q to quit
- `--no-cli` mode for offline/low-overhead operation
- Reads from `.claude-flow/`, `.swarm/memory.db`, and `statusline.cjs`
