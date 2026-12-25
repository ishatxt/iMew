//! Linux global keyboard, mouse, and wheel capture using `rdev` (X11 / XWayland).
//!
//! Gracefully handles Wayland-only sessions and restricted X11/input permissions:
//! never panics or crashes the app, logs clear diagnostics, and falls back to
//! focused-window input inside `cat_window.rs`.

use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crossbeam_channel::Sender;
use rdev::{listen, Event, EventType};

use super::{GlobalInputEvent, InputHookStatus, WakeCallback};
use crate::state::AppEvent;

const MOUSE_MOVE_THROTTLE: Duration = Duration::from_millis(16);

pub fn is_wayland_session() -> bool {
    let backend = std::env::var("WINIT_UNIX_BACKEND").unwrap_or_default();
    if backend.eq_ignore_ascii_case("x11") {
        return false;
    }
    let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
    if session.eq_ignore_ascii_case("wayland") {
        return true;
    }
    std::env::var("WAYLAND_DISPLAY").map(|v| !v.is_empty()).unwrap_or(false)
        && std::env::var("DISPLAY").map(|v| v.is_empty()).unwrap_or(true)
}

pub struct GlobalInputHook {
    status: InputHookStatus,
    _alive: Arc<AtomicBool>,
}

impl GlobalInputHook {
    pub fn start(tx: Sender<AppEvent>, wake: WakeCallback) -> Self {
        let alive = Arc::new(AtomicBool::new(true));
        let has_display = std::env::var("DISPLAY").map(|d| !d.is_empty()).unwrap_or(false);
        let wayland = is_wayland_session();

        if !has_display {
            let diagnostic = if wayland {
                "Wayland session detected without X11 DISPLAY; global hooks disabled (launch with WINIT_UNIX_BACKEND=x11 on XWayland for global typing/cursor reactions).".to_string()
            } else {
                "No X11 DISPLAY found; global input hooks disabled.".to_string()
            };
            log::warn!("{diagnostic}");
            return Self {
                status: InputHookStatus {
                    active: false,
                    diagnostic,
                },
                _alive: alive,
            };
        }

        if wayland {
            log::warn!(
                "Wayland session detected with XWayland DISPLAY. Global input hooks may only observe X11 windows; for full Linux Mint Cinnamon support use WINIT_UNIX_BACKEND=x11 or an X11 session."
            );
        }

        let alive_flag = alive.clone();
        let spawn_res = thread::Builder::new()
            .name("imew-input-linux".into())
            .spawn(move || {
                let mut last_move = Instant::now() - MOUSE_MOVE_THROTTLE;
                let mut last_pos: (f64, f64) = (f64::NAN, f64::NAN);

                let result = panic::catch_unwind(AssertUnwindSafe(|| {
                    listen(move |event: Event| {
                        if !alive_flag.load(Ordering::Relaxed) {
                            return;
                        }
                        let mapped = match event.event_type {
                            EventType::KeyPress(_) => Some(GlobalInputEvent::KeyPress),
                            EventType::KeyRelease(_) => Some(GlobalInputEvent::KeyRelease),
                            EventType::ButtonPress(_) => Some(GlobalInputEvent::MouseButtonDown),
                            EventType::ButtonRelease(_) => Some(GlobalInputEvent::MouseButtonUp),
                            EventType::Wheel { delta_y, .. } => {
                                if delta_y != 0 {
                                    Some(GlobalInputEvent::Wheel { delta_y })
                                } else {
                                    None
                                }
                            }
                            EventType::MouseMove { x, y } => {
                                let now = Instant::now();
                                let dx = (x - last_pos.0).abs();
                                let dy = (y - last_pos.1).abs();
                                if now.duration_since(last_move) >= MOUSE_MOVE_THROTTLE
                                    && (last_pos.0.is_nan() || dx >= 1.0 || dy >= 1.0)
                                {
                                    last_move = now;
                                    last_pos = (x, y);
                                    Some(GlobalInputEvent::MouseMove { x, y })
                                } else {
                                    None
                                }
                            }
                        };

                        if let Some(ev) = mapped {
                            let should_wake = matches!(
                                ev,
                                GlobalInputEvent::KeyPress
                                    | GlobalInputEvent::MouseButtonDown
                                    | GlobalInputEvent::Wheel { .. }
                                    | GlobalInputEvent::MouseMove { .. }
                            );
                            if tx.send(AppEvent::GlobalInput(ev)).is_ok() && should_wake {
                                wake();
                            }
                        }
                    })
                }));

                match result {
                    Ok(Ok(())) => log::info!("global input hook listener exited"),
                    Ok(Err(err)) => {
                        log::warn!(
                            "global input hook unavailable ({err:?}); falling back to focused-window input"
                        );
                    }
                    Err(_) => {
                        log::warn!(
                            "global input hook panicked in platform backend; recovered safely and falling back to focused-window input"
                        );
                    }
                }
            });

        match spawn_res {
            Ok(_) => {
                let diagnostic = if wayland {
                    "Global input hook running (XWayland; X11 windows only)".to_string()
                } else {
                    "Global input hook active (X11)".to_string()
                };
                log::info!("{diagnostic}");
                Self {
                    status: InputHookStatus {
                        active: true,
                        diagnostic,
                    },
                    _alive: alive,
                }
            }
            Err(err) => {
                let diagnostic = format!("Could not spawn global input hook thread: {err}");
                log::warn!("{diagnostic}");
                Self {
                    status: InputHookStatus {
                        active: false,
                        diagnostic,
                    },
                    _alive: alive,
                }
            }
        }
    }

    pub fn status(&self) -> &InputHookStatus {
        &self.status
    }
}

impl Drop for GlobalInputHook {
    fn drop(&mut self) {
        self._alive.store(false, Ordering::Relaxed);
    }
}
