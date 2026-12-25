//! Ultra-fast (<5ms) native CLI hook handlers replacing:
//! - `hooks/comnyang-claude-hook.js`
//! - `hooks/comnyang-cursor-hook.js`
//! - `hooks/comnyang-antigravity-hook.js`

use std::io::{self, Read, Write};
use std::time::Duration;

use serde_json::{json, Value};

use crate::hooks::{DEFAULT_AGENT_PORT, STATE_PATH};

fn read_stdin_json() -> Value {
    let mut buf = String::new();
    let _ = io::stdin().take(65_536).read_to_string(&mut buf);
    serde_json::from_str(&buf).unwrap_or_else(|_| json!({}))
}

fn post_agent_state(payload: Value) {
    let url = format!("http://127.0.0.1:{DEFAULT_AGENT_PORT}{STATE_PATH}");
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_millis(60))
        .timeout(Duration::from_millis(120))
        .build();
    let _ = agent
        .post(&url)
        .set("Content-Type", "application/json")
        .send_json(payload);
}

fn write_stdout_json(value: &Value) {
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "{value}");
    let _ = out.flush();
}

pub fn handle_hook_cli(agent: &str, event_arg: Option<&str>) -> i32 {
    let payload = read_stdin_json();
    match agent {
        "claude" | "claude-code" => {
            let event = event_arg
                .or_else(|| payload.get("hook_event_name").and_then(|v| v.as_str()))
                .unwrap_or("");
            let state = match event {
                "SessionStart" | "SessionEnd" => Some("idle"),
                "UserPromptSubmit" => Some("thinking"),
                "PreToolUse" | "PostToolUse" => Some("working"),
                "PermissionRequest" | "Notification" | "Elicitation" => Some("notification"),
                "PostToolUseFailure" | "StopFailure" => Some("error"),
                "Stop" => Some("complete"),
                _ => None,
            };
            if let Some(st) = state {
                post_agent_state(json!({
                    "agentId": "claude-code",
                    "event": event,
                    "state": st,
                    "sessionId": payload.get("session_id").and_then(|v| v.as_str()).unwrap_or("claude-code"),
                    "cwd": payload.get("cwd").and_then(|v| v.as_str()).unwrap_or(""),
                }));
            }
            0
        }
        "cursor" => {
            let event = event_arg
                .or_else(|| payload.get("hook_event_name").and_then(|v| v.as_str()))
                .unwrap_or("");
            let cwd = payload
                .get("cwd")
                .and_then(|v| v.as_str())
                .or_else(|| {
                    payload
                        .get("workspace_roots")
                        .and_then(|v| v.as_array())
                        .and_then(|a| a.first())
                        .and_then(|v| v.as_str())
                })
                .unwrap_or("");
            if event == "beforeShellExecution" || event == "beforeMCPExecution" {
                let session_id = payload
                    .get("conversation_id")
                    .or_else(|| payload.get("session_id"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("cursor");
                post_agent_state(json!({
                    "agentId": "cursor",
                    "event": event,
                    "state": "notification",
                    "sessionId": session_id,
                    "cwd": cwd,
                }));
            }
            let response = match event {
                "beforeShellExecution" => json!({
                    "permission": "ask",
                    "user_message": "Comnyang noticed a Cursor shell command needs your approval.",
                    "agent_message": "Wait for the user to approve or deny this shell command.",
                }),
                "beforeMCPExecution" => json!({
                    "permission": "ask",
                    "user_message": "Comnyang noticed a Cursor MCP tool needs your approval.",
                    "agent_message": "Wait for the user to approve or deny this MCP tool call.",
                }),
                _ => json!({}),
            };
            write_stdout_json(&response);
            0
        }
        "antigravity" => {
            let event = event_arg.unwrap_or("");
            let state = match event {
                "PreInvocation" => Some("thinking"),
                "PostInvocation" => Some("complete"),
                "PostToolUse" => {
                    if payload.get("error").is_some() {
                        Some("error")
                    } else {
                        Some("working")
                    }
                }
                "Stop" => {
                    let is_error = payload.get("error").is_some()
                        || payload.get("terminationReason").and_then(|v| v.as_str()) == Some("error");
                    if is_error {
                        Some("error")
                    } else if payload.get("fullyIdle").and_then(|v| v.as_bool()) == Some(false) {
                        Some("working")
                    } else {
                        Some("complete")
                    }
                }
                _ => None,
            };
            if let Some(st) = state {
                let cwd = payload
                    .get("workspacePaths")
                    .and_then(|v| v.as_array())
                    .and_then(|a| a.first())
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                post_agent_state(json!({
                    "agentId": "antigravity",
                    "event": event,
                    "state": st,
                    "sessionId": payload.get("conversationId").and_then(|v| v.as_str()).unwrap_or("antigravity"),
                    "cwd": cwd,
                }));
            }
            let response = match event {
                "PreToolUse" => json!({
                    "decision": "ask",
                    "reason": "Comnyang does not approve Antigravity tool calls automatically."
                }),
                "Stop" => json!({ "decision": "allow" }),
                "PostInvocation" => json!({ "injectSteps": [], "terminationBehavior": "" }),
                _ => json!({}),
            };
            write_stdout_json(&response);
            0
        }
        _ => 1,
    }
}
