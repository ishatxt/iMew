//! Port of `agents/cursor-log-monitor.js`.
//! Watches Cursor logs for approval-required notifications across macOS, Linux, and Windows.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossbeam_channel::Sender;

use crate::input::WakeCallback;
use crate::monitors::{cross_platform_app_support_dir, LogMonitor, MAX_PARTIAL_BYTES};
use crate::state::{AgentStatePayload, AppEvent};

const MAX_TRACKED_FILES: usize = 80;

const AGENT_KEYWORDS: &[&str] = &[
    "agent", "composer", "chat", "tool", "terminal", "command", "mcp", "apply",
];

const APPROVAL_PATTERNS: &[&str] = &[
    "action required",
    "approval required",
    "waiting for approval",
    "awaiting approval",
    "needs approval",
    "requires approval",
    "approve command",
    "approve tool",
    "confirm command",
    "confirm tool",
    "permission required",
    "needs permission",
    "requires permission",
    "waiting for user",
    "requires user confirmation",
];

struct TrackedCursorFile {
    offset: u64,
    partial: String,
    last_event_time: Instant,
}

pub struct CursorLogMonitor {
    base_dir: PathBuf,
    tracked: HashMap<PathBuf, TrackedCursorFile>,
    started_at_ms: i64,
    last_notification_at: Option<Instant>,
    last_notification_line: String,
}

impl CursorLogMonitor {
    pub fn new() -> Self {
        Self {
            base_dir: cross_platform_app_support_dir("Cursor"),
            tracked: HashMap::new(),
            started_at_ms: now_ms(),
            last_notification_at: None,
            last_notification_line: String::new(),
        }
    }

    fn collect_log_files(&self) -> Vec<PathBuf> {
        let mut files = Vec::new();
        let cutoff = now_ms() - 10 * 60 * 1000;
        self.visit(&self.base_dir, 0, cutoff, &mut files);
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
            if path.extension().and_then(|s| s.to_str()) != Some("log") {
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
            TrackedCursorFile {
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
            if self.is_approval_line(trimmed) {
                if let Some(t) = self.tracked.get_mut(file_path) {
                    t.last_event_time = Instant::now();
                }
                if tx
                    .send(AppEvent::AgentState(AgentStatePayload {
                        agent_id: "cursor".to_string(),
                        session_id: "cursor".to_string(),
                        state: "notification".to_string(),
                        event: "approval-required".to_string(),
                        cwd: String::new(),
                    }))
                    .is_ok()
                {
                    wake();
                }
            }
        }
    }

    fn is_approval_line(&mut self, line: &str) -> bool {
        let lower = line.to_lowercase();
        if lower.is_empty() {
            return false;
        }
        if self.last_notification_line == line
            && self
                .last_notification_at
                .map(|t| t.elapsed() < Duration::from_secs(5))
                .unwrap_or(false)
        {
            return false;
        }
        if !AGENT_KEYWORDS.iter().any(|k| lower.contains(k)) {
            return false;
        }
        let matched = APPROVAL_PATTERNS.iter().any(|p| lower.contains(p));
        if matched {
            self.last_notification_line = line.to_string();
            self.last_notification_at = Some(Instant::now());
        }
        matched
    }

    fn clean_stale_files(&mut self) {
        let max_age = Duration::from_secs(600);
        self.tracked.retain(|_, t| t.last_event_time.elapsed() <= max_age);
        if self.tracked.len() > MAX_TRACKED_FILES {
            self.tracked.clear();
        }
    }
}

impl LogMonitor for CursorLogMonitor {
    fn name(&self) -> &'static str {
        "cursor"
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
