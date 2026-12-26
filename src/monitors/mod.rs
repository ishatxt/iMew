//! Unified OS-native log monitor subsystem for Codex, Cursor, and Kiro.

pub mod codex;
pub mod cursor;
pub mod kiro;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crossbeam_channel::Sender;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};

use crate::input::WakeCallback;
use crate::state::AppEvent;

pub const MAX_PARTIAL_BYTES: usize = 65_536;

pub trait LogMonitor: Send + 'static {
    fn name(&self) -> &'static str;
    fn base_dir(&self) -> PathBuf;
    fn poll(&mut self, tx: &Sender<AppEvent>, wake: &WakeCallback);
}

pub struct MonitorManager {
    stop_flag: Arc<AtomicBool>,
    handles: Vec<JoinHandle<()>>,
}

impl MonitorManager {
    pub fn start_all(tx: Sender<AppEvent>, wake: WakeCallback) -> Self {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let monitors: Vec<Box<dyn LogMonitor>> = vec![
            Box::new(codex::CodexLogMonitor::new()),
            Box::new(cursor::CursorLogMonitor::new()),
            Box::new(kiro::KiroLogMonitor::new()),
        ];
        let mut handles = Vec::with_capacity(monitors.len());

        for mut monitor in monitors {
            let flag = stop_flag.clone();
            let sender = tx.clone();
            let wake_cb = wake.clone();
            let label = monitor.name();
            let spawned = thread::Builder::new()
                .name(format!("imew-mon-{label}"))
                .spawn(move || {
                    let base = monitor.base_dir();
                    let (notify_tx, notify_rx) = crossbeam_channel::unbounded::<()>();
                    let _watcher: Option<RecommendedWatcher> = if base.exists() {
                        notify::recommended_watcher(move |res: notify::Result<Event>| {
                            if res.is_ok() {
                                let _ = notify_tx.try_send(());
                            }
                        })
                        .ok()
                        .and_then(|mut w| {
                            if w.watch(&base, RecursiveMode::Recursive).is_ok() {
                                Some(w)
                            } else {
                                None
                            }
                        })
                    } else {
                        None
                    };

                    monitor.poll(&sender, &wake_cb);
                    while !flag.load(Ordering::Relaxed) {
                        let _ = notify_rx.recv_timeout(Duration::from_millis(1500));
                        if flag.load(Ordering::Relaxed) {
                            break;
                        }
                        monitor.poll(&sender, &wake_cb);
                    }
                });

            match spawned {
                Ok(handle) => handles.push(handle),
                Err(err) => log::warn!("failed to spawn {label} log monitor thread: {err}"),
            }
        }

        Self { stop_flag, handles }
    }

    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        for h in self.handles.drain(..) {
            let _ = h.join();
        }
    }
}

impl Drop for MonitorManager {
    fn drop(&mut self) {
        self.stop();
    }
}

pub(crate) fn home_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(p) = std::env::var("USERPROFILE") {
            if !p.trim().is_empty() {
                return PathBuf::from(p);
            }
        }
    }
    if let Ok(h) = std::env::var("HOME") {
        if !h.trim().is_empty() {
            return PathBuf::from(h);
        }
    }
    PathBuf::from(".")
}

pub(crate) fn cross_platform_app_support_dir(app_name: &str) -> PathBuf {
    let home = home_dir();
    #[cfg(target_os = "macos")]
    {
        home.join("Library")
            .join("Application Support")
            .join(app_name)
            .join("logs")
    }
    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| home.join("AppData").join("Roaming"));
        appdata.join(app_name).join("logs")
    }
    #[cfg(target_os = "linux")]
    {
        let xdg = std::env::var("XDG_CONFIG_HOME")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"));
        xdg.join(app_name).join("logs")
    }
}
