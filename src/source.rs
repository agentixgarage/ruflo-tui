use anyhow::Result;
use std::path::PathBuf;
use std::process::Command;

use crate::data::*;

/// All data sources for the TUI, rooted at a project directory.
pub struct DataSource {
    root: PathBuf,
}

impl DataSource {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn cf_path(&self, rel: &str) -> PathBuf {
        self.root.join(".claude-flow").join(rel)
    }

    fn swarm_path(&self, rel: &str) -> PathBuf {
        self.root.join(".swarm").join(rel)
    }

    // ── Tier 1: file reads ──

    pub fn load_daemon_state(&self) -> Result<DaemonState> {
        let text = std::fs::read_to_string(self.cf_path("daemon-state.json"))?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn load_config(&self) -> Result<Config> {
        let text = std::fs::read_to_string(self.cf_path("config.yaml"))?;
        Ok(serde_yaml::from_str(&text)?)
    }

    pub fn load_session(&self) -> Result<Session> {
        let text = std::fs::read_to_string(self.cf_path("sessions/current.json"))?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn load_v3_progress(&self) -> Result<V3Progress> {
        let text = std::fs::read_to_string(self.cf_path("metrics/v3-progress.json"))?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn load_learning_metrics(&self) -> Result<LearningMetrics> {
        let text = std::fs::read_to_string(self.cf_path("metrics/learning.json"))?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn load_swarm_activity(&self) -> Result<SwarmActivity> {
        let text = std::fs::read_to_string(self.cf_path("metrics/swarm-activity.json"))?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn load_audit_status(&self) -> Result<AuditStatus> {
        let text = std::fs::read_to_string(self.cf_path("security/audit-status.json"))?;
        Ok(serde_json::from_str(&text)?)
    }

    // ── Tier 2: SQLite ──

    pub fn load_memory_stats(&self) -> Result<MemoryDbStats> {
        let db_path = self.swarm_path("memory.db");
        if !db_path.exists() {
            return Ok(MemoryDbStats::default());
        }

        let conn = rusqlite::Connection::open_with_flags(
            &db_path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;

        let entry_count = table_count(&conn, "memory_entries");
        let pattern_count = table_count(&conn, "patterns");
        let trajectory_count = table_count(&conn, "trajectories");
        let session_count = table_count(&conn, "memory_sessions");

        let has_vectors = conn
            .query_row(
                "SELECT COUNT(*) FROM memory_entries WHERE embedding IS NOT NULL",
                [],
                |r| r.get::<_, u64>(0),
            )
            .unwrap_or(0)
            > 0;

        Ok(MemoryDbStats {
            entry_count,
            pattern_count,
            trajectory_count,
            session_count,
            has_vectors,
        })
    }

    // ── Tier 3: CLI subprocess ──

    pub fn load_agents_cli(&self, no_cli: bool) -> Result<Vec<AgentInfo>> {
        if no_cli {
            return Ok(Vec::new());
        }
        let output = Command::new("npx")
            .args([
                "@claude-flow/cli@latest",
                "agent",
                "list",
                "--format",
                "json",
            ])
            .current_dir(&self.root)
            .output();

        match output {
            Ok(o) if o.status.success() => {
                let text = String::from_utf8_lossy(&o.stdout);
                // CLI returns {"agents": [...], "total": N} wrapper
                if let Ok(resp) = serde_json::from_str::<AgentListResponse>(&text) {
                    Ok(resp.agents)
                } else {
                    // Fallback: try flat array for older CLI versions
                    Ok(serde_json::from_str(&text).unwrap_or_default())
                }
            }
            _ => Ok(Vec::new()),
        }
    }

    /// Load live stats from statusline.cjs --json (the same source as the status bar)
    pub fn load_statusline(&self, no_cli: bool) -> Result<StatuslineData> {
        if no_cli {
            return Ok(StatuslineData::default());
        }
        let helper = self.root.join(".claude/helpers/statusline.cjs");
        if !helper.exists() {
            return Ok(StatuslineData::default());
        }
        let output = Command::new("node")
            .args([helper.to_string_lossy().as_ref(), "--json"])
            .current_dir(&self.root)
            .output();

        match output {
            Ok(o) if o.status.success() => {
                let text = String::from_utf8_lossy(&o.stdout);
                Ok(serde_json::from_str(&text).unwrap_or_default())
            }
            _ => Ok(StatuslineData::default()),
        }
    }

    /// Read tasks from the file-based store (.claude-flow/tasks/store.json)
    /// and derive active agent count from in-progress tasks.
    pub fn load_task_store_agents(&self) -> Vec<AgentInfo> {
        let path = self.cf_path("tasks/store.json");
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => return Vec::new(),
        };
        let store: serde_json::Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(_) => return Vec::new(),
        };
        let mut agents = Vec::new();
        if let Some(tasks) = store.get("tasks").and_then(|t| t.as_object()) {
            for (_id, task) in tasks {
                let status = task.get("status").and_then(|s| s.as_str()).unwrap_or("");
                if status == "in_progress" || status == "running" {
                    let task_type = task.get("type").and_then(|s| s.as_str()).unwrap_or("task");
                    let desc = task
                        .get("description")
                        .and_then(|s| s.as_str())
                        .unwrap_or("agent");
                    // Use first 30 chars of description as agent name
                    let name = if desc.len() > 30 { &desc[..30] } else { desc };
                    agents.push(AgentInfo {
                        name: Some(name.to_string()),
                        agent_type: Some(task_type.to_string()),
                        status: Some("running".into()),
                    });
                }
            }
        }
        agents
    }

    pub fn load_tasks_cli(&self, no_cli: bool) -> Result<Vec<TaskInfo>> {
        if no_cli {
            return Ok(Vec::new());
        }
        let output = Command::new("npx")
            .args([
                "@claude-flow/cli@latest",
                "task",
                "list",
                "--format",
                "json",
            ])
            .current_dir(&self.root)
            .output();

        match output {
            Ok(o) if o.status.success() => {
                let text = String::from_utf8_lossy(&o.stdout);
                // CLI returns {"tasks": [...], ...} wrapper
                if let Ok(resp) = serde_json::from_str::<TaskListResponse>(&text) {
                    Ok(resp.tasks)
                } else {
                    // Fallback: try flat array for older CLI versions
                    Ok(serde_json::from_str(&text).unwrap_or_default())
                }
            }
            _ => Ok(Vec::new()),
        }
    }
}

fn table_count(conn: &rusqlite::Connection, table: &str) -> u64 {
    // Validate table name to prevent SQL injection (only allow alphanumeric + underscore)
    if !table.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return 0;
    }
    let query = format!("SELECT COUNT(*) FROM {table}");
    conn.query_row(&query, [], |r| r.get::<_, u64>(0))
        .unwrap_or(0)
}
