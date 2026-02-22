use std::path::PathBuf;
use std::time::Instant;

use crate::data::*;
use crate::source::DataSource;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Swarm,
    Agents,
    Tasks,
    Memory,
    Performance,
    Daemon,
}

impl Panel {
    pub const ALL: [Panel; 6] = [
        Panel::Swarm,
        Panel::Agents,
        Panel::Tasks,
        Panel::Memory,
        Panel::Performance,
        Panel::Daemon,
    ];

    pub fn index(self) -> usize {
        match self {
            Panel::Swarm => 0,
            Panel::Agents => 1,
            Panel::Tasks => 2,
            Panel::Memory => 3,
            Panel::Performance => 4,
            Panel::Daemon => 5,
        }
    }

    pub fn from_index(i: usize) -> Self {
        Panel::ALL[i % Panel::ALL.len()]
    }

    pub fn next(self) -> Self {
        Panel::from_index(self.index() + 1)
    }

    pub fn prev(self) -> Self {
        Panel::from_index((self.index() + Panel::ALL.len() - 1) % Panel::ALL.len())
    }
}

pub struct App {
    pub source: DataSource,
    pub focused: Panel,
    pub no_cli: bool,

    // Tier 1 data (files)
    pub daemon_state: DaemonState,
    pub config: Config,
    pub session: Session,
    pub v3_progress: V3Progress,
    pub learning_metrics: LearningMetrics,
    pub swarm_activity: SwarmActivity,
    pub audit_status: AuditStatus,

    // Tier 2 data (SQLite)
    pub memory_stats: MemoryDbStats,

    // Tier 3 data (CLI + statusline)
    pub agents: Vec<AgentInfo>,
    pub tasks: Vec<TaskInfo>,
    pub statusline: StatuslineData,

    // Timing
    pub last_tier1: Instant,
    pub last_tier2: Instant,
    pub last_tier3: Instant,
    pub last_refresh: String,
}

impl App {
    pub fn new(root: PathBuf, no_cli: bool) -> Self {
        Self {
            source: DataSource::new(root),
            focused: Panel::Swarm,
            no_cli,
            daemon_state: DaemonState::default(),
            config: Config::default(),
            session: Session::default(),
            v3_progress: V3Progress::default(),
            learning_metrics: LearningMetrics::default(),
            swarm_activity: SwarmActivity::default(),
            audit_status: AuditStatus::default(),
            memory_stats: MemoryDbStats::default(),
            agents: Vec::new(),
            tasks: Vec::new(),
            statusline: StatuslineData::default(),
            last_tier1: Instant::now(),
            last_tier2: Instant::now(),
            last_tier3: Instant::now(),
            last_refresh: String::new(),
        }
    }

    pub fn refresh_all(&mut self) {
        self.refresh_tier1();
        self.refresh_tier2();
        self.refresh_tier3();
    }

    pub fn refresh_tier1(&mut self) {
        if let Ok(d) = self.source.load_daemon_state() {
            self.daemon_state = d;
        }
        if let Ok(c) = self.source.load_config() {
            self.config = c;
        }
        if let Ok(s) = self.source.load_session() {
            self.session = s;
        }
        if let Ok(v) = self.source.load_v3_progress() {
            self.v3_progress = v;
        }
        if let Ok(l) = self.source.load_learning_metrics() {
            self.learning_metrics = l;
        }
        if let Ok(s) = self.source.load_swarm_activity() {
            self.swarm_activity = s;
        }
        if let Ok(a) = self.source.load_audit_status() {
            self.audit_status = a;
        }
        self.last_tier1 = Instant::now();
        self.update_refresh_time();
    }

    pub fn refresh_tier2(&mut self) {
        if let Ok(m) = self.source.load_memory_stats() {
            self.memory_stats = m;
        }
        self.last_tier2 = Instant::now();
        self.update_refresh_time();
    }

    pub fn refresh_tier3(&mut self) {
        if let Ok(s) = self.source.load_statusline(self.no_cli) {
            self.statusline = s;
        }
        if let Ok(a) = self.source.load_agents_cli(self.no_cli) {
            self.agents = a;
        }
        // When CLI reports no registered agents, derive agents from
        // in-progress tasks in the task store (file-based, session-accurate).
        if self.agents.is_empty() {
            let store_agents = self.source.load_task_store_agents();
            if !store_agents.is_empty() {
                self.agents = store_agents;
            }
        }
        if let Ok(t) = self.source.load_tasks_cli(self.no_cli) {
            self.tasks = t;
        }
        self.last_tier3 = Instant::now();
        self.update_refresh_time();
    }

    /// Check intervals and refresh stale tiers.
    pub fn tick_refresh(&mut self, tier1_secs: u64, tier2_secs: u64, tier3_secs: u64) {
        let now = Instant::now();
        if now.duration_since(self.last_tier1).as_secs() >= tier1_secs {
            self.refresh_tier1();
        }
        if now.duration_since(self.last_tier2).as_secs() >= tier2_secs {
            self.refresh_tier2();
        }
        if now.duration_since(self.last_tier3).as_secs() >= tier3_secs {
            self.refresh_tier3();
        }
    }

    fn update_refresh_time(&mut self) {
        self.last_refresh = chrono::Local::now().format("%H:%M:%S").to_string();
    }
}
