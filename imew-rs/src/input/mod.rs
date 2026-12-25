//! Cross-platform global keyboard, mouse, and wheel input hook interface.
//! Replaces `uiohook-napi` from the original Electron app.
//!
//! Linux Mint (X11 / XWayland) is implemented in `src/input/linux.rs`.
//! Windows and macOS can plug in cleanly behind `#[cfg(target_os = "...")]` later.

use std::sync::Arc;

#[cfg(not(target_os = "linux"))]
use crossbeam_channel::Sender;

#[cfg(not(target_os = "linux"))]
use crate::state::AppEvent;

pub type WakeCallback = Arc<dyn Fn() + Send + Sync>;

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub enum GlobalInputEvent {
    KeyPress,
    KeyRelease,
    MouseMove { x: f64, y: f64 },
    MouseButtonDown { primary: bool },
    MouseButtonUp { primary: bool },
    Wheel { delta_y: i64 },
}

#[derive(Debug, Clone)]
pub struct InputHookStatus {
    pub active: bool,
    pub diagnostic: String,
}

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::{is_wayland_session, GlobalInputHook};

#[cfg(not(target_os = "linux"))]
pub fn is_wayland_session() -> bool {
    false
}

#[cfg(not(target_os = "linux"))]
pub struct GlobalInputHook {
    status: InputHookStatus,
}

#[cfg(not(target_os = "linux"))]
impl GlobalInputHook {
    pub fn start(_tx: Sender<AppEvent>, _wake: WakeCallback) -> Self {
        Self {
            status: InputHookStatus {
                active: false,
                diagnostic: "Global input hooks are currently implemented for Linux only.".into(),
            },
        }
    }

    pub fn status(&self) -> &InputHookStatus {
        &self.status
    }

    pub fn is_active(&self) -> bool {
        false
    }
}
