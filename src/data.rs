use serde::Deserialize;
use std::collections::HashMap;

// ── daemon-state.json ──

#[derive(Debug, Default, Deserialize)]
pub struct DaemonState {
    #[serde(default)]
    pub running: bool,
    #[serde(default, rename = "startedAt")]
    pub started_at: Option<String>,
    #[serde(default)]
    pub workers: HashMap<String, WorkerState>,
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct WorkerState {
    #[serde(default, rename = "runCount")]
    pub run_count: u64,
    #[serde(default, rename = "successCount")]
    pub success_count: u64,
    #[serde(default, rename = "failureCount")]
    pub failure_count: u64,
    #[serde(default, rename = "averageDurationMs")]
    pub average_duration_ms: f64,
    #[serde(default, rename = "isRunning")]
    pub is_running: bool,
    #[serde(default, rename = "nextRun")]
    pub next_run: Option<String>,
}

// ── config.yaml ──

#[derive(Debug, Default, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub swarm: SwarmConfig,
    #[serde(default)]
    pub memory: MemoryConfig,
    #[serde(default)]
    pub neural: NeuralConfig,
}

#[derive(Debug, Default, Deserialize)]
pub struct SwarmConfig {
    #[serde(default)]
    pub topology: Option<String>,
    #[serde(default, rename = "maxAgents")]
    pub max_agents: u32,
    #[serde(default, rename = "autoScale")]
    pub auto_scale: bool,
    #[serde(default, rename = "coordinationStrategy")]
    pub coordination_strategy: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct MemoryConfig {
    #[serde(default)]
    pub backend: Option<String>,
    #[serde(default, rename = "enableHNSW")]
    pub enable_hnsw: bool,
    #[serde(default, rename = "cacheSize")]
    pub cache_size: u32,
}

#[derive(Debug, Default, Deserialize)]
pub struct NeuralConfig {
    #[serde(default)]
    pub enabled: bool,
}

// ── sessions/current.json ──

#[derive(Debug, Default, Deserialize)]
pub struct Session {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, rename = "startedAt")]
    pub started_at: Option<String>,
    #[serde(default)]
    pub metrics: SessionMetrics,
}

#[derive(Debug, Default, Deserialize)]
pub struct SessionMetrics {
    #[serde(default)]
    pub edits: u64,
    #[serde(default)]
    pub commands: u64,
    #[serde(default)]
    pub tasks: u64,
    #[serde(default)]
    pub errors: u64,
}

// ── metrics/v3-progress.json ──

#[derive(Debug, Default, Deserialize)]
pub struct V3Progress {
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub domains: DomainProgress,
    #[serde(default)]
    pub ddd: DddProgress,
    #[serde(default)]
    pub swarm: SwarmProgress,
    #[serde(default)]
    pub learning: LearningProgress,
}

#[derive(Debug, Default, Deserialize)]
pub struct DomainProgress {
    #[serde(default)]
    pub completed: u32,
    #[serde(default)]
    pub total: u32,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct DddProgress {
    #[serde(default)]
    pub progress: u32,
    #[serde(default)]
    pub modules: u32,
    #[serde(default, rename = "totalFiles")]
    pub total_files: u32,
    #[serde(default, rename = "totalLines")]
    pub total_lines: u64,
}

#[derive(Debug, Default, Deserialize)]
pub struct SwarmProgress {
    #[serde(default, rename = "activeAgents")]
    pub active_agents: u32,
    #[serde(default, rename = "maxAgents")]
    pub max_agents: u32,
    #[serde(default)]
    pub topology: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LearningProgress {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default, rename = "patternsLearned")]
    pub patterns_learned: u32,
    #[serde(default, rename = "sessionsCompleted")]
    pub sessions_completed: u32,
}

// ── metrics/learning.json ──

#[derive(Debug, Default, Deserialize)]
pub struct LearningMetrics {
    #[serde(default)]
    pub routing: RoutingMetrics,
    #[serde(default)]
    pub patterns: PatternMetrics,
    #[serde(default)]
    pub sessions: LearningSessionMetrics,
}

#[derive(Debug, Default, Deserialize)]
pub struct RoutingMetrics {
    #[serde(default)]
    pub accuracy: f64,
    #[serde(default)]
    pub decisions: u64,
}

#[derive(Debug, Default, Deserialize)]
pub struct PatternMetrics {
    #[serde(default, rename = "shortTerm")]
    pub short_term: u32,
    #[serde(default, rename = "longTerm")]
    pub long_term: u32,
    #[serde(default)]
    pub quality: f64,
}

#[derive(Debug, Default, Deserialize)]
pub struct LearningSessionMetrics {
    #[serde(default)]
    pub total: u32,
}

// ── metrics/swarm-activity.json ──

#[derive(Debug, Default, Deserialize)]
pub struct SwarmActivity {
    #[serde(default)]
    pub swarm: SwarmActivityInner,
}

#[derive(Debug, Default, Deserialize)]
pub struct SwarmActivityInner {
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub agent_count: u32,
    #[serde(default)]
    pub coordination_active: bool,
}

// ── security/audit-status.json ──

#[derive(Debug, Default, Deserialize)]
pub struct AuditStatus {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default, rename = "cvesFixed")]
    pub cves_fixed: u32,
    #[serde(default, rename = "totalCves")]
    pub total_cves: u32,
    #[serde(default, rename = "lastScan")]
    pub last_scan: Option<String>,
}

// ── SQLite memory stats ──

#[derive(Debug, Default)]
pub struct MemoryDbStats {
    pub entry_count: u64,
    pub pattern_count: u64,
    pub trajectory_count: u64,
    pub session_count: u64,
    pub has_vectors: bool,
}

// ── statusline.cjs --json (live computed stats) ──

#[derive(Debug, Default, Deserialize)]
pub struct StatuslineData {
    #[serde(default, rename = "v3Progress")]
    pub v3_progress: StatuslineV3,
    #[serde(default)]
    pub security: StatuslineSecurity,
    #[serde(default)]
    pub swarm: StatuslineSwarm,
    #[serde(default)]
    pub system: StatuslineSystem,
    #[serde(default)]
    pub adrs: StatuslineAdrs,
    #[serde(default)]
    pub hooks: StatuslineHooks,
    #[serde(default)]
    pub agentdb: StatuslineAgentDb,
    #[serde(default)]
    pub tests: StatuslineTests,
}

#[derive(Debug, Default, Deserialize)]
pub struct StatuslineV3 {
    #[serde(default, rename = "domainsCompleted")]
    pub domains_completed: u32,
    #[serde(default, rename = "totalDomains")]
    pub total_domains: u32,
    #[serde(default, rename = "dddProgress")]
    pub ddd_progress: u32,
    #[serde(default, rename = "patternsLearned")]
    pub patterns_learned: u32,
    #[serde(default, rename = "sessionsCompleted")]
    pub sessions_completed: u32,
}

#[derive(Debug, Default, Deserialize)]
pub struct StatuslineSecurity {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default, rename = "cvesFixed")]
    pub cves_fixed: u32,
    #[serde(default, rename = "totalCves")]
    pub total_cves: u32,
}

#[derive(Debug, Default, Deserialize)]
pub struct StatuslineSwarm {
    #[serde(default, rename = "activeAgents")]
    pub active_agents: u32,
    #[serde(default, rename = "maxAgents")]
    pub max_agents: u32,
    #[serde(default, rename = "coordinationActive")]
    pub coordination_active: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct StatuslineSystem {
    #[serde(default, rename = "memoryMB")]
    pub memory_mb: u32,
    #[serde(default, rename = "contextPct")]
    pub context_pct: u32,
    #[serde(default, rename = "intelligencePct")]
    pub intelligence_pct: u32,
    #[serde(default, rename = "subAgents")]
    pub sub_agents: u32,
}

#[derive(Debug, Default, Deserialize)]
pub struct StatuslineAdrs {
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub implemented: u32,
    #[serde(default)]
    pub compliance: u32,
}

#[derive(Debug, Default, Deserialize)]
pub struct StatuslineHooks {
    #[serde(default)]
    pub enabled: u32,
    #[serde(default)]
    pub total: u32,
}

#[derive(Debug, Default, Deserialize)]
pub struct StatuslineAgentDb {
    #[serde(default, rename = "vectorCount")]
    pub vector_count: u32,
    #[serde(default, rename = "dbSizeKB")]
    pub db_size_kb: u32,
    #[serde(default)]
    pub namespaces: u32,
    #[serde(default, rename = "hasHnsw")]
    pub has_hnsw: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct StatuslineTests {
    #[serde(default, rename = "testFiles")]
    pub test_files: u32,
    #[serde(default, rename = "testCases")]
    pub test_cases: u32,
}

// ── CLI agent/task data ──

#[derive(Debug, Default, Clone, Deserialize)]
pub struct AgentInfo {
    #[serde(default, alias = "agentId")]
    pub name: Option<String>,
    #[serde(default, alias = "agentType", rename = "type")]
    pub agent_type: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
}

/// Wrapper for `npx @claude-flow/cli agent list --format json`
/// which returns `{"agents": [...], "total": N, ...}`
#[derive(Debug, Default, Deserialize)]
pub struct AgentListResponse {
    #[serde(default)]
    pub agents: Vec<AgentInfo>,
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct TaskInfo {
    #[serde(default, alias = "taskId")]
    pub id: Option<String>,
    #[serde(default, alias = "description")]
    pub title: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(
        default,
        alias = "assignedTo",
        deserialize_with = "deserialize_assignee"
    )]
    pub assignee: Option<String>,
}

/// Handle assignee as either a string or an array of strings (CLI returns `assignedTo: []`)
fn deserialize_assignee<'de, D>(deserializer: D) -> std::result::Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StringOrVec {
        Str(String),
        Vec(Vec<String>),
    }

    match Option::<StringOrVec>::deserialize(deserializer)? {
        Some(StringOrVec::Str(s)) => Ok(Some(s)),
        Some(StringOrVec::Vec(v)) if !v.is_empty() => Ok(Some(v.join(", "))),
        _ => Ok(None),
    }
}

/// Wrapper for `npx @claude-flow/cli task list --format json`
/// which returns `{"tasks": [...], ...}`
#[derive(Debug, Default, Deserialize)]
pub struct TaskListResponse {
    #[serde(default)]
    pub tasks: Vec<TaskInfo>,
}
