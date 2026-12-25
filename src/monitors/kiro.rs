//! Port of `agents/kiro-log-monitor.js`.
//! Watches `Kiro Logs.log` and `q-client.log` across macOS, Linux, and Windows.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossbeam_channel::Sender;

use crate::input::WakeCallback;
use crate::monitors::{cross_platform_app_support_dir, home_dir, LogMonitor, MAX_PARTIAL_BYTES};
use crate::state::{AgentStatePayload, AppEvent};

const MAX_TRACKED_FILES: usize = 50;

const APPROVAL_PATTERNS: &[&str] = &[
    "action required",
    "approval required",
    "waiting for approval",
    "awaiting approval",
    "needs approval",
    "requires approval",
    "accept/reject",
    "accept or reject",
    "supervised mode",
    "permission required",
    "needs permission",
    "requires permission",
    "confirm tool",
    "confirm command",
];

struct TrackedKiroFile {
    offset: u64,
    partial: String,
    last_event_time: Instant,
}

pub struct KiroLogMonitor {
    base_dir: PathBuf,
    tracked: HashMap<PathBuf, TrackedKiroFile>,
    started_at_ms: i64,
    last_state: Option<String>,
    last_event_time: Instant,
    last_notification_line: String,
    active_agent: bool,
}

impl KiroLogMonitor {
    pub fn new() -> Self {
        Self {
            base_dir: cross_platform_app_support_dir("Kiro"),
            tracked: HashMap::new(),
            started_at_ms: now_ms(),
            last_state: None,
            last_event_time: Instant::now() - Duration::from_secs(10),
            last_notification_line: String::new(),
            active_agent: false,
        }
    }

    fn collect_log_files(&self) -> Vec<PathBuf> {
        let mut files = Vec::new();
        let cutoff = now_ms() - 10 * 60 * 1000;
        self.visit(&self.base_dir, 0, cutoff, &mut files);
        let alt_dir = home_dir().join(".kiro").join("logs");
        if alt_dir != self.base_dir && alt_dir.exists() {
            self.visit(&alt_dir, 0, cutoff, &mut files);
        }
        files
    }

    fn visit(&self, dir: &Path, depth: usize, cutoff_ms: i64, out: &mut Vec<PathBuf>) {
        if depth > 5 || out.len() >= MAX_TRACKED_FILES {
            return;
        }
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                self.visit(&path, depth + 1, cutoff_ms, out);
                continue;
            }
            let name = entry.file_name();
            if name != "Kiro Logs.log" && name != "q-client.log" {
                continue;
            }
            let recent = fs::metadata(&path)
                .ok()
                .and_then(|m| m.modified().ok())
                .map(|t| sys_ms(t) >= cutoff_ms)
                .unwrap_or(false);
            if recent {
                out.push(path);
            }
        }
    }

    fn poll_file(&mut self, file_path: &Path, tx: &Sender<AppEvent>, wake: &WakeCallback) {
        let Ok(meta) = fs::metadata(file_path) else {
            return;
        };
        let file_len = meta.len();
        let mtime_ms = meta.modified().ok().map(sys_ms).unwrap_or(0);

        let tracked = self.tracked.entry(file_path.to_path_buf()).or_insert_with(|| {
            let initial_offset = if mtime_ms < self.started_at_ms - 1500 {
                file_len
            } else {
                0
            };
            TrackedKiroFile {
                offset: initial_offset,
                partial: String::new(),
                last_event_time: Instant::now(),
            }
        });

        if file_len < tracked.offset {
            tracked.offset = 0;
        }
        if file_len <= tracked.offset {
            return;
        }

        let Ok(mut file) = File::open(file_path) else {
            return;
        };
        if file.seek(SeekFrom::Start(tracked.offset)).is_err() {
            return;
        }
        let mut buf = Vec::with_capacity((file_len - tracked.offset) as usize);
        if file.read_to_end(&mut buf).is_err() {
            return;
        }
        tracked.offset = file_len;

        let combined = format!("{}{}", tracked.partial, String::from_utf8_lossy(&buf));
        let mut lines: Vec<&str> = combined.split('\n').collect();
        let remainder = lines.pop().unwrap_or("");
        tracked.partial = if remainder.len() > MAX_PARTIAL_BYTES {
            String::new()
        } else {
            remainder.to_string()
        };

        for line in lines {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some((state, event)) = self.event_for_line(trimmed) {
                if state == "complete" && !self.active_agent {
                    continue;
                }
                if let Some(t) = self.tracked.get_mut(file_path) {
                    t.last_event_time = Instant::now();
                }
                self.emit(state, event, tx, wake);
                match state {
                    "thinking" | "working" => self.active_agent = true,
                    "complete" | "idle" | "error" => self.active_agent = false,
                    _ => {}
                }
            }
        }
    }

    fn event_for_line(&mut self, line: &str) -> Option<(&'static str, &'static str)> {
        if self.is_approval_line(line) {
            return Some(("notification", "approval-required"));
        }
        if line.contains("[agent-controller] Triggered new agent") {
            return Some(("thinking", "agent-start"));
        }
        if line.contains("[Execution] Completed with abort")
            || line.contains("[AgentExecution] Abort triggered")
        {
            return Some(("idle", "agent-abort"));
        }
        if line.contains("[Execution] Completed")
            || line.contains("\"generateAssistantResponseResponse\"")
        {
            return Some(("complete", "agent-complete"));
        }
        if line.contains("[AgentIterator] Parallel invoking agent")
            || line.contains("[AgentIterator] Detecting intent")
            || line.contains("\"commandName\":\"GenerateAssistantResponseCommand\"")
        {
            return Some(("working", "agent-working"));
        }
        None
    }

    fn is_approval_line(&mut self, line: &str) -> bool {
        let lower = line.to_lowercase();
        if lower.is_empty() {
            return false;
        }
        if self.last_notification_line == line
            && self.last_event_time.elapsed() < Duration::from_secs(5)
        {
            return false;
        }
        let matched = APPROVAL_PATTERNS.iter().any(|p| lower.contains(p));
        if matched {
            self.last_notification_line = line.to_string();
        }
        matched
    }

    fn emit(&mut self, state: &str, event: &str, tx: &Sender<AppEvent>, wake: &WakeCallback) {
        if self.last_state.as_deref() == Some(state)
            && self.last_event_time.elapsed() < Duration::from_secs(1)
        {
            return;
        }
        self.last_state = Some(state.to_string());
        self.last_event_time = Instant::now();
        if tx
            .send(AppEvent::AgentState(AgentStatePayload {
                agent_id: "kiro".to_string(),
                session_id: "kiro".to_string(),
                state: state.to_string(),
                event: event.to_string(),
                cwd: String::new(),
            }))
            .is_ok()
        {
            wake();
        }
    }

    fn clean_stale_files(&mut self) {
        let max_age = Duration::from_secs(600);
        self.tracked.retain(|_, t| t.last_event_time.elapsed() <= max_age);
        if self.tracked.len() > MAX_TRACKED_FILES {
            self.tracked.clear();
        }
    }
}

impl LogMonitor for KiroLogMonitor {
    fn name(&self) -> &'static str {
        "kiro"
    }

    fn base_dir(&self) -> PathBuf {
        self.base_dir.clone()
    }

    fn poll(&mut self, tx: &Sender<AppEvent>, wake: &WakeCallback) {
        for path in self.collect_log_files() {
            self.poll_file(&path, tx, wake);
        }
        self.clean_stale_files();
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn sys_ms(t: SystemTime) -> i64 {
    t.duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
