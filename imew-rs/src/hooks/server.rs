//! Lightweight concurrent local HTTP receiver server on `127.0.0.1:23456/agent-state`.
//! Handles concurrent hook POSTs safely with bounded worker threads, malformed JSON,
//! oversized bodies, `/health` checks, and port-already-in-use without panicking.

use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crossbeam_channel::Sender;
use tiny_http::{Method, Request, Response, Server};

use crate::hooks::{DEFAULT_AGENT_PORT, MAX_BODY_BYTES, STATE_PATH};
use crate::input::WakeCallback;
use crate::state::{AgentStatePayload, AppEvent};

const MAX_CONCURRENT_REQUESTS: usize = 8;

pub struct HookServer {
    stop_flag: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl HookServer {
    pub fn start(tx: Sender<AppEvent>, wake: WakeCallback) -> Option<Self> {
        let addr = format!("127.0.0.1:{DEFAULT_AGENT_PORT}");
        let server = match Server::http(&addr) {
            Ok(s) => s,
            Err(err) => {
                eprintln!("[imew] agent hook server unavailable on {addr}: {err}");
                log::warn!("agent state server unavailable on {addr}: {err}");
                return None;
            }
        };
        log::info!("agent state server listening on {addr}");

        let stop_flag = Arc::new(AtomicBool::new(false));
        let active_workers = Arc::new(AtomicUsize::new(0));
        let flag = stop_flag.clone();

        let handle = thread::Builder::new()
            .name("imew-hook-server".into())
            .spawn(move || {
                while !flag.load(Ordering::Relaxed) {
                    let req = match server.recv_timeout(Duration::from_millis(250)) {
                        Ok(Some(r)) => r,
                        Ok(None) => continue,
                        Err(err) => {
                            log::warn!("hook server receive error: {err}");
                            break;
                        }
                    };

                    if active_workers.load(Ordering::Relaxed) >= MAX_CONCURRENT_REQUESTS {
                        let _ = req.respond(
                            Response::from_string("busy").with_status_code(503),
                        );
                        continue;
                    }

                    active_workers.fetch_add(1, Ordering::Relaxed);
                    let workers = active_workers.clone();
                    let tx_clone = tx.clone();
                    let wake_clone = wake.clone();

                    let spawned = thread::Builder::new()
                        .name("imew-hook-req".into())
                        .spawn(move || {
                            handle_request(req, &tx_clone, &wake_clone);
                            workers.fetch_sub(1, Ordering::Relaxed);
                        });

                    if spawned.is_err() {
                        active_workers.fetch_sub(1, Ordering::Relaxed);
                    }
                }
            })
            .ok()?;

        Some(Self {
            stop_flag,
            handle: Some(handle),
        })
    }

    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn handle_request(mut req: Request, tx: &Sender<AppEvent>, wake: &WakeCallback) {
    if *req.method() == Method::Get && req.url() == "/health" {
        let _ = req.respond(Response::from_string(r#"{"ok":true}"#).with_status_code(200));
        return;
    }

    if *req.method() != Method::Post || req.url() != STATE_PATH {
        let _ = req.respond(Response::from_string("not found").with_status_code(404));
        return;
    }

    let mut body = Vec::new();
    let read_res = {
        let mut reader = req.as_reader().take((MAX_BODY_BYTES + 1) as u64);
        reader.read_to_end(&mut body)
    };
    if read_res.is_err() {
        let _ = req.respond(Response::from_string("read error").with_status_code(400));
        return;
    }
    if body.len() > MAX_BODY_BYTES {
        let _ = req.respond(Response::from_string("too large").with_status_code(413));
        return;
    }
    if body.is_empty() {
        let _ = req.respond(Response::from_string("empty body").with_status_code(400));
        return;
    }

    match serde_json::from_slice::<AgentStatePayload>(&body) {
        Ok(payload) => {
            if tx.send(AppEvent::AgentState(payload)).is_ok() {
                wake();
            }
            let _ = req.respond(Response::from_string("ok").with_status_code(200));
        }
        Err(_) => {
            let _ = req.respond(Response::from_string("bad json").with_status_code(400));
        }
    }
}

impl Drop for HookServer {
    fn drop(&mut self) {
        self.stop();
    }
}
