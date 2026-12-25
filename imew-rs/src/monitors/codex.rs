//! Port of `agents/codex-log-monitor.js`.
//! Watches `~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl` across today and the previous 2 days.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use chrono::{Datelike, Duration as ChronoDuration, Local};
use crossbeam_channel::Sender;
use serde_json::Value;

use crate::input::WakeCallback;
use crate::monitors::{home_dir, LogMonitor, MAX_PARTIAL_BYTES};
use crate::state::{AgentStatePayload, AppEvent};

const MAX_TRACKED_FILES: usize = 50;

struct TrackedFile {
    offset: u64,
    partial: String,
    session_id: String,
    cwd: String,
    last_event_time: Instant,
    last_state: Option<String>,
    last_notification_event: String,
    active_turn: bool,
    #[allow(dead_code)]
    had_tool_use: bool,
}

pub struct CodexLogMonitor {
    base_dir: PathBuf,
    tracked: HashMap<PathBuf, TrackedFile>,
    started_at_ms: i64,
}

impl CodexLogMonitor {
    pub fn new() -> Self {
        Self {
            base_dir: home_dir().join(".codex").join("sessions"),
            tracked: HashMap::new(),
            started_at_ms: now_epoch_ms(),
        }
    }

    fn session_dirs(&self) -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        let mut seen = HashSet::new();
        let today = Local::now().date_naive();
        for days_ago in 0..=2 {
            let d = today - ChronoDuration::days(days_ago);
            let dir = self
                .base_dir
                .join(format!("{:04}", d.year()))
                .join(format!("{:02}", d.month()))
                .join(format!("{:02}", d.day()));
            if seen.insert(dir.clone()) {
                dirs.push(dir);
            }
        }
        dirs
    }

    fn extract_session_id(file_name: &str) -> Option<String> {
        let base = file_name.strip_suffix(".jsonl")?;
        let parts: Vec<&str> = base.split('-').collect();
        if parts.len() >= 10 {
            Some(parts[parts.len() - 5..].join("-"))
        } else {
            None
        }
    }

    fn poll_file(
        &mut self,
        file_path: &Path,
        file_name: &str,
        tx: &Sender<AppEvent>,
        wake: &WakeCallback,
    ) {
        let Ok(meta) = fs::metadata(file_path) else {
            return;
        };
        let file_len = meta.len();

        if !self.tracked.contains_key(file_path) {
            let Some(session_id) = Self::extract_session_id(file_name) else {
                return;
            };
            if self.tracked.len() >= MAX_TRACKED_FILES {
                self.clean_stale_files(true);
            }
            self.tracked.insert(
                file_path.to_path_buf(),
                TrackedFile {
                    offset: 0,
                    partial: String::new(),
                    session_id: format!("codex:{session_id}"),
                    cwd: String::new(),
                    last_event_time: Instant::now(),
                    last_state: None,
                    last_notification_event: String::new(),
                    active_turn: false,
                    had_tool_use: false,
                },
            );
        }

        let Some(tracked) = self.tracked.get_mut(file_path) else {
            return;
        };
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
            if !trimmed.is_empty() {
                Self::process_line(trimmed, tracked, self.started_at_ms, tx, wake);
            }
        }
    }

    fn process_line(
        line: &str,
        tracked: &mut TrackedFile,
        started_at_ms: i64,
        tx: &Sender<AppEvent>,
        wake: &WakeCallback,
    ) {
        let Ok(obj) = serde_json::from_str::<Value>(line) else {
            return;
        };
        if let Some(ts_str) = obj.get("timestamp").and_then(|v| v.as_str()) {
            if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(ts_str) {
                if dt.timestamp_millis() < started_at_ms - 1500 {
                    return;
                }
            }
        }

        let ev_type = obj.get("type").and_then(|v| v.as_str()).unwrap_or("");
        let payload = obj.get("payload");
        let subtype = payload
            .and_then(|p| p.get("type"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let key = if subtype.is_empty() {
            ev_type.to_string()
        } else {
            format!("{ev_type}:{subtype}")
        };

        if ev_type == "session_meta" {
            if let Some(p) = payload {
                tracked.cwd = p.get("cwd").and_then(|v| v.as_str()).unwrap_or("").to_string();
                Self::emit(tracked, "idle", &key, tx, wake);
            }
            return;
        }
        if key == "event_msg:task_started" || key == "event_msg:user_message" {
            tracked.active_turn = true;
            tracked.had_tool_use = false;
            Self::emit(tracked, "thinking", &key, tx, wake);
            return;
        }
        if Self::is_user_intervention_request(payload) {
            let now = Instant::now();
            if tracked.last_notification_event == key
                && now.duration_since(tracked.last_event_time) < Duration::from_secs(5)
            {
                return;
            }
            tracked.last_notification_event = key.clone();
            Self::emit(tracked, "notification", &key, tx, wake);
            return;
        }
        if matches!(
            key.as_str(),
            "response_item:function_call"
                | "response_item:custom_tool_call"
                | "response_item:web_search_call"
        ) {
            tracked.had_tool_use = true;
            Self::emit(tracked, "working", &key, tx, wake);
            return;
        }
        if matches!(
            key.as_str(),
            "event_msg:exec_command_end"
                | "event_msg:patch_apply_end"
                | "event_msg:custom_tool_call_output"
        ) {
            Self::emit(tracked, "working", &key, tx, wake);
            return;
        }
        if key == "event_msg:task_complete" {
            if !tracked.active_turn {
                return;
            }
            Self::emit(tracked, "complete", &key, tx, wake);
            tracked.active_turn = false;
            tracked.had_tool_use = false;
            return;
        }
        if key == "event_msg:turn_aborted" {
            tracked.active_turn = false;
            Self::emit(tracked, "idle", &key, tx, wake);
        }
    }

    fn is_user_intervention_request(payload: Option<&Value>) -> bool {
        let Some(p) = payload else {
            return false;
        };
        if p.get("type").and_then(|v| v.as_str()) != Some("function_call") {
            return false;
        }
        let name = p.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if name == "request_user_input" || name == "request_plugin_install" {
            return true;
        }
        if name != "exec_command" {
            return false;
        }
        let raw_args = p.get("arguments").and_then(|v| v.as_str()).unwrap_or("{}");
        let Ok(args) = serde_json::from_str::<Value>(raw_args) else {
            return false;
        };
        args.get("sandbox_permissions").and_then(|v| v.as_str()) == Some("require_escalated")
    }

    fn emit(
        tracked: &mut TrackedFile,
        state: &str,
        event: &str,
        tx: &Sender<AppEvent>,
        wake: &WakeCallback,
    ) {
        if tracked.last_state.as_deref() == Some(state) && state == "working" {
            return;
        }
        tracked.last_state = Some(state.to_string());
        tracked.last_event_time = Instant::now();
        if tx
            .send(AppEvent::AgentState(AgentStatePayload {
                agent_id: "codex".to_string(),
                session_id: tracked.session_id.clone(),
                state: state.to_string(),
                event: event.to_string(),
                cwd: tracked.cwd.clone(),
            }))
            .is_ok()
        {
            wake();
        }
    }

    fn clean_stale_files(&mut self, force: bool) {
        let now = Instant::now();
        if force {
            self.tracked.clear();
            return;
        }
        self.tracked
            .retain(|_, t| now.duration_since(t.last_event_time) <= Duration::from_secs(300));
    }
}

impl LogMonitor for CodexLogMonitor {
    fn name(&self) -> &'static str {
        "codex"
    }

    fn base_dir(&self) -> PathBuf {
        self.base_dir.clone()
    }

    fn poll(&mut self, tx: &Sender<AppEvent>, wake: &WakeCallback) {
        let now_ms = now_epoch_ms();
        for dir in self.session_dirs() {
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let file_name = entry.file_name().to_string_lossy().into_owned();
                if !file_name.starts_with("rollout-") || !file_name.ends_with(".jsonl") {
                    continue;
                }
                let path = entry.path();
                if !self.tracked.contains_key(&path) {
                    let recent = fs::metadata(&path)
                        .ok()
                        .and_then(|m| m.modified().ok())
                        .map(|t| modified_ms(t) >= now_ms - 120_000)
                        .unwrap_or(false);
                    if !recent {
                        continue;
                    }
                }
                self.poll_file(&path, &file_name, tx, wake);
            }
        }
        self.clean_stale_files(false);
    }
}

fn now_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn modified_ms(t: SystemTime) -> i64 {
    t.duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
