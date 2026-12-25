//! Port of `hooks/install.js`.
//! Patches Claude Code (`~/.claude/settings.json`), Antigravity (`~/.gemini/config/hooks.json`),
//! and Cursor (`~/.cursor/hooks.json`) to invoke `<exe> hook <agent> <event>`.
//! Features: safe one-time `.imew-backup`, atomic writes, zero panics, stale hook cleanup,
//! and status verification (`check_hooks_status`).

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::monitors::home_dir;

pub const CLAUDE_HOOK_EVENTS: &[&str] = &[
    "SessionStart",
    "SessionEnd",
    "UserPromptSubmit",
    "PreToolUse",
    "PermissionRequest",
    "PostToolUse",
    "PostToolUseFailure",
    "Stop",
    "StopFailure",
    "Notification",
    "Elicitation",
];

pub const ANTIGRAVITY_HOOK_EVENTS: &[&str] = &[
    "PreInvocation",
    "PostInvocation",
    "PostToolUse",
    "Stop",
];

pub const CURSOR_HOOK_EVENTS: &[&str] = &[
    "beforeShellExecution",
    "beforeMCPExecution",
];

const CLAUDE_LEGACY_MARKER: &str = "comnyang-claude-hook.js";
const ANTIGRAVITY_LEGACY_MARKER: &str = "comnyang-antigravity-hook.js";
const CURSOR_LEGACY_MARKER: &str = "comnyang-cursor-hook.js";

#[derive(Debug, Default)]
pub struct InstallReport {
    pub claude_added: usize,
    pub claude_updated: usize,
    pub antigravity_added: usize,
    pub antigravity_updated: usize,
    pub cursor_added: usize,
    pub cursor_updated: usize,
    pub errors: Vec<String>,
}

impl InstallReport {
    pub fn summary(&self) -> String {
        let base = format!(
            "Hooks synced (Claude +{} ~{}, Antigravity +{} ~{}, Cursor +{} ~{})",
            self.claude_added,
            self.claude_updated,
            self.antigravity_added,
            self.antigravity_updated,
            self.cursor_added,
            self.cursor_updated,
        );
        if self.errors.is_empty() {
            base
        } else {
            format!("{base} | warnings: {}", self.errors.join("; "))
        }
    }
}

#[derive(Debug, Default)]
pub struct HooksCheckReport {
    pub claude_installed: usize,
    pub claude_total: usize,
    pub antigravity_installed: usize,
    pub antigravity_total: usize,
    pub cursor_installed: usize,
    pub cursor_total: usize,
}

impl HooksCheckReport {
    pub fn summary(&self) -> String {
        format!(
            "Hooks: Claude {}/{}, Antigravity {}/{}, Cursor {}/{}",
            self.claude_installed,
            self.claude_total,
            self.antigravity_installed,
            self.antigravity_total,
            self.cursor_installed,
            self.cursor_total,
        )
    }
}

pub fn install_all_hooks() -> InstallReport {
    let exe = std::env::current_exe()
        .unwrap_or_else(|_| PathBuf::from("imew"))
        .to_string_lossy()
        .into_owned();
    let mut report = InstallReport::default();

    match register_claude_hooks(&exe) {
        Ok((a, u)) => {
            report.claude_added = a;
            report.claude_updated = u;
        }
        Err(err) => report.errors.push(format!("Claude: {err}")),
    }
    match register_antigravity_hooks(&exe) {
        Ok((a, u)) => {
            report.antigravity_added = a;
            report.antigravity_updated = u;
        }
        Err(err) => report.errors.push(format!("Antigravity: {err}")),
    }
    match register_cursor_hooks(&exe) {
        Ok((a, u)) => {
            report.cursor_added = a;
            report.cursor_updated = u;
        }
        Err(err) => report.errors.push(format!("Cursor: {err}")),
    }
    report
}

pub fn check_hooks_status() -> HooksCheckReport {
    let mut report = HooksCheckReport {
        claude_total: CLAUDE_HOOK_EVENTS.len(),
        antigravity_total: ANTIGRAVITY_HOOK_EVENTS.len(),
        cursor_total: CURSOR_HOOK_EVENTS.len(),
        ..Default::default()
    };

    if let Ok(settings) = read_json_or_empty(&home_dir().join(".claude").join("settings.json")) {
        if let Some(hooks) = settings.get("hooks").and_then(|v| v.as_object()) {
            for ev in CLAUDE_HOOK_EVENTS {
                if event_has_marker(hooks.get(*ev), &[CLAUDE_LEGACY_MARKER, "hook claude"]) {
                    report.claude_installed += 1;
                }
            }
        }
    }
    if let Ok(settings) =
        read_json_or_empty(&home_dir().join(".gemini").join("config").join("hooks.json"))
    {
        if let Some(hooks) = settings.get("comnyang").and_then(|v| v.as_object()) {
            for ev in ANTIGRAVITY_HOOK_EVENTS {
                if event_has_marker(hooks.get(*ev), &[ANTIGRAVITY_LEGACY_MARKER, "hook antigravity"])
                {
                    report.antigravity_installed += 1;
                }
            }
        }
    }
    if let Ok(settings) = read_json_or_empty(&home_dir().join(".cursor").join("hooks.json")) {
        if let Some(hooks) = settings.get("hooks").and_then(|v| v.as_object()) {
            for ev in CURSOR_HOOK_EVENTS {
                if event_has_marker(hooks.get(*ev), &[CURSOR_LEGACY_MARKER, "hook cursor"]) {
                    report.cursor_installed += 1;
                }
            }
        }
    }

    report
}

fn event_has_marker(val: Option<&Value>, markers: &[&str]) -> bool {
    let Some(text) = val.map(|v| v.to_string()) else {
        return false;
    };
    markers.iter().any(|m| text.contains(m))
}

fn read_json_or_empty(path: &Path) -> std::io::Result<Value> {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(e),
    }
}

fn backup_once(path: &Path) {
    if !path.exists() {
        return;
    }
    let backup = path.with_extension("json.imew-backup");
    if !backup.exists() {
        if let Err(err) = fs::copy(path, &backup) {
            log::warn!("could not create backup {}: {err}", backup.display());
        }
    }
}

fn write_json_atomic(path: &Path, value: &Value) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    backup_once(path);
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    let content = format!(
        "{}\n",
        serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".into())
    );
    fs::write(&tmp, content)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn sync_command_list(entries: &mut [Value], expected: &str, markers: &[&str]) -> (bool, bool) {
    let mut found = false;
    let mut changed = false;
    for entry in entries.iter_mut() {
        if let Some(cmd) = entry
            .get("command")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
        {
            if markers.iter().any(|m| cmd.contains(m)) {
                found = true;
                if cmd != expected {
                    entry["command"] = Value::String(expected.to_string());
                    changed = true;
                }
            }
        }
        if let Some(hooks) = entry.get_mut("hooks").and_then(|v| v.as_array_mut()) {
            for hook in hooks.iter_mut() {
                if let Some(cmd) = hook
                    .get("command")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                {
                    if markers.iter().any(|m| cmd.contains(m)) {
                        found = true;
                        if cmd != expected {
                            hook["command"] = Value::String(expected.to_string());
                            changed = true;
                        }
                    }
                }
            }
        }
    }
    (found, changed)
}

pub fn register_claude_hooks(exe: &str) -> std::io::Result<(usize, usize)> {
    let path = home_dir().join(".claude").join("settings.json");
    let mut settings = read_json_or_empty(&path)?;
    if !settings.get("hooks").map(|v| v.is_object()).unwrap_or(false) {
        settings["hooks"] = json!({});
    }
    let Some(hooks_obj) = settings.get_mut("hooks").and_then(|v| v.as_object_mut()) else {
        return Ok((0, 0));
    };

    let mut added = 0;
    let mut updated = 0;
    let mut changed = false;

    for event in CLAUDE_HOOK_EVENTS {
        let expected = format!("\"{exe}\" hook claude {event}");
        let arr = hooks_obj.entry(*event).or_insert_with(|| json!([]));
        if !arr.is_array() {
            let prev = arr.clone();
            *arr = if prev.is_object() {
                json!([prev])
            } else {
                json!([])
            };
            changed = true;
        }
        let Some(entries) = arr.as_array_mut() else {
            continue;
        };
        let (found, was_updated) =
            sync_command_list(entries, &expected, &[CLAUDE_LEGACY_MARKER, "hook claude"]);
        if found {
            if was_updated {
                updated += 1;
                changed = true;
            }
            continue;
        }
        entries.push(json!({
            "matcher": "",
            "hooks": [{ "type": "command", "command": expected }]
        }));
        added += 1;
        changed = true;
    }

    if changed {
        write_json_atomic(&path, &settings)?;
    }
    Ok((added, updated))
}

pub fn register_antigravity_hooks(exe: &str) -> std::io::Result<(usize, usize)> {
    let path = home_dir().join(".gemini").join("config").join("hooks.json");
    let mut settings = read_json_or_empty(&path)?;
    if !settings
        .get("comnyang")
        .map(|v| v.is_object())
        .unwrap_or(false)
    {
        settings["comnyang"] = json!({});
    }
    let Some(hook_cfg) = settings.get_mut("comnyang").and_then(|v| v.as_object_mut()) else {
        return Ok((0, 0));
    };
    if hook_cfg.get("enabled").is_none() {
        hook_cfg.insert("enabled".to_string(), Value::Bool(true));
    }

    let mut added = 0;
    let mut updated = 0;
    let mut changed = false;

    let mut remove_pre = false;
    if let Some(pre_arr) = hook_cfg.get_mut("PreToolUse").and_then(|v| v.as_array_mut()) {
        let before = pre_arr.len();
        pre_arr.retain(|entry| {
            let entry_str = entry.to_string();
            !entry_str.contains(ANTIGRAVITY_LEGACY_MARKER)
                && !entry_str.contains("hook antigravity")
        });
        if pre_arr.len() != before {
            changed = true;
            remove_pre = pre_arr.is_empty();
        }
    }
    if remove_pre {
        hook_cfg.remove("PreToolUse");
    }

    for event in ANTIGRAVITY_HOOK_EVENTS {
        let expected = format!("\"{exe}\" hook antigravity {event}");
        let arr = hook_cfg.entry(*event).or_insert_with(|| json!([]));
        if !arr.is_array() {
            let prev = arr.clone();
            *arr = if prev.is_object() {
                json!([prev])
            } else {
                json!([])
            };
            changed = true;
        }
        let Some(entries) = arr.as_array_mut() else {
            continue;
        };
        let (found, was_updated) = sync_command_list(
            entries,
            &expected,
            &[ANTIGRAVITY_LEGACY_MARKER, "hook antigravity"],
        );
        if found {
            if was_updated {
                updated += 1;
                changed = true;
            }
            continue;
        }
        if *event == "PostToolUse" {
            entries.push(json!({
                "matcher": "",
                "hooks": [{ "type": "command", "command": expected, "timeout": 1 }]
            }));
        } else {
            entries.push(json!({
                "type": "command",
                "command": expected,
                "timeout": 1
            }));
        }
        added += 1;
        changed = true;
    }

    if changed {
        write_json_atomic(&path, &settings)?;
    }
    Ok((added, updated))
}

pub fn register_cursor_hooks(exe: &str) -> std::io::Result<(usize, usize)> {
    let path = home_dir().join(".cursor").join("hooks.json");
    let mut settings = read_json_or_empty(&path)?;
    if settings.get("version").is_none() {
        settings["version"] = json!(1);
    }
    if !settings.get("hooks").map(|v| v.is_object()).unwrap_or(false) {
        settings["hooks"] = json!({});
    }
    let Some(hooks_obj) = settings.get_mut("hooks").and_then(|v| v.as_object_mut()) else {
        return Ok((0, 0));
    };

    let mut added = 0;
    let mut updated = 0;
    let mut changed = false;

    for event in CURSOR_HOOK_EVENTS {
        let expected = format!("\"{exe}\" hook cursor {event}");
        let arr = hooks_obj.entry(*event).or_insert_with(|| json!([]));
        if !arr.is_array() {
            let prev = arr.clone();
            *arr = if prev.is_object() {
                json!([prev])
            } else {
                json!([])
            };
            changed = true;
        }
        let Some(entries) = arr.as_array_mut() else {
            continue;
        };
        let (found, was_updated) =
            sync_command_list(entries, &expected, &[CURSOR_LEGACY_MARKER, "hook cursor"]);
        if found {
            if was_updated {
                updated += 1;
                changed = true;
            }
            continue;
        }
        entries.push(json!({ "command": expected }));
        added += 1;
        changed = true;
    }

    if changed {
        write_json_atomic(&path, &settings)?;
    }
    Ok((added, updated))
}
