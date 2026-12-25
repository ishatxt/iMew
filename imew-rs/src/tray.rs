//! Cross-platform system tray controller.
//!
//! On Linux Mint Cinnamon (X11 & Wayland), uses `ksni` (pure-Rust D-Bus
//! StatusNotifierItem supported natively by `xapp-sn-watcher`) so there is
//! zero GTK event-loop conflict or deadlock with `eframe`/`winit`.
//! Non-Linux targets have a clean stub ready for Windows/macOS backends.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crossbeam_channel::Sender;

use crate::input::WakeCallback;
use crate::state::AppEvent;

#[cfg(target_os = "linux")]
mod linux_ksni {
    use super::*;
    use crate::assets::APP_ICON_PNG;
    use ksni::menu::{CheckmarkItem, StandardItem};
    use ksni::{Handle, Icon, MenuItem, Tray, TrayService};

    fn load_argb_icon() -> Vec<Icon> {
        let Ok(img) = image::load_from_memory(APP_ICON_PNG) else {
            return Vec::new();
        };
        let rgba = img.into_rgba8();
        let (w, h) = rgba.dimensions();
        let mut argb = Vec::with_capacity((w * h * 4) as usize);
        for px in rgba.pixels() {
            // StatusNotifierItem expects ARGB32 in network (big-endian) byte order.
            argb.push(px[3]);
            argb.push(px[0]);
            argb.push(px[1]);
            argb.push(px[2]);
        }
        vec![Icon {
            width: w as i32,
            height: h as i32,
            data: argb,
        }]
    }

    pub struct ImewTray {
        tx: Sender<AppEvent>,
        wake: WakeCallback,
        icon_pixmap: Vec<Icon>,
        cat_visible: Arc<AtomicBool>,
        click_through_enabled: Arc<AtomicBool>,
    }

    impl ImewTray {
        fn send(&self, ev: AppEvent) {
            if self.tx.send(ev).is_ok() {
                (self.wake)();
            }
        }
    }

    impl Tray for ImewTray {
        fn id(&self) -> String {
            "imew-comnyang".into()
        }

        fn title(&self) -> String {
            "Comnyang".into()
        }

        fn icon_pixmap(&self) -> Vec<Icon> {
            self.icon_pixmap.clone()
        }

        fn activate(&mut self, _x: i32, _y: i32) {
            self.send(AppEvent::ToggleCatVisibility);
        }

        fn menu(&self) -> Vec<MenuItem<Self>> {
            let visible = self.cat_visible.load(Ordering::Relaxed);
            let click_through = self.click_through_enabled.load(Ordering::Relaxed);

            vec![
                StandardItem {
                    label: if visible {
                        "Hide Comnyang".into()
                    } else {
                        "Show Comnyang".into()
                    },
                    activate: Box::new(|this: &mut Self| {
                        this.send(AppEvent::ToggleCatVisibility);
                    }),
                    ..Default::default()
                }
                .into(),
                CheckmarkItem {
                    label: "Auto Click-Through".into(),
                    checked: click_through,
                    activate: Box::new(|this: &mut Self| {
                        this.send(AppEvent::ToggleClickThrough);
                    }),
                    ..Default::default()
                }
                .into(),
                MenuItem::Separator,
                StandardItem {
                    label: "Pattern Editor".into(),
                    activate: Box::new(|this: &mut Self| {
                        this.send(AppEvent::OpenEditor);
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: "Break Stretch Now".into(),
                    activate: Box::new(|this: &mut Self| {
                        this.send(AppEvent::TriggerStretch);
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: "Jump Now".into(),
                    activate: Box::new(|this: &mut Self| {
                        this.send(AppEvent::TriggerJump);
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: "Record Share Clip (5s)".into(),
                    activate: Box::new(|this: &mut Self| {
                        this.send(AppEvent::StartRecording {
                            duration_sec: 5,
                            gif: false,
                        });
                    }),
                    ..Default::default()
                }
                .into(),
                MenuItem::Separator,
                StandardItem {
                    label: "Install AI Agent Hooks".into(),
                    activate: Box::new(|this: &mut Self| {
                        this.send(AppEvent::InstallHooks);
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: "Check AI Agent Hooks".into(),
                    activate: Box::new(|this: &mut Self| {
                        this.send(AppEvent::CheckHooks);
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: "License".into(),
                    activate: Box::new(|this: &mut Self| {
                        this.send(AppEvent::OpenLicense);
                    }),
                    ..Default::default()
                }
                .into(),
                MenuItem::Separator,
                StandardItem {
                    label: "Quit".into(),
                    activate: Box::new(|this: &mut Self| {
                        this.send(AppEvent::Quit);
                    }),
                    ..Default::default()
                }
                .into(),
            ]
        }
    }

    pub struct TrayController {
        handle: Handle<ImewTray>,
        cat_visible: Arc<AtomicBool>,
        click_through_enabled: Arc<AtomicBool>,
    }

    impl TrayController {
        pub fn try_create(
            event_tx: Sender<AppEvent>,
            wake: WakeCallback,
            initial_visible: bool,
            initial_click_through: bool,
        ) -> Option<Self> {
            let cat_visible = Arc::new(AtomicBool::new(initial_visible));
            let click_through_enabled = Arc::new(AtomicBool::new(initial_click_through));

            let tray = ImewTray {
                tx: event_tx,
                wake,
                icon_pixmap: load_argb_icon(),
                cat_visible: cat_visible.clone(),
                click_through_enabled: click_through_enabled.clone(),
            };

            let service = TrayService::new(tray);
            let handle = service.handle();
            service.spawn();
            log::info!("D-Bus StatusNotifierItem tray started (ksni)");

            Some(Self {
                handle,
                cat_visible,
                click_through_enabled,
            })
        }

        pub fn sync_state(&self, visible: bool, click_through: bool) {
            let prev_vis = self.cat_visible.swap(visible, Ordering::Relaxed);
            let prev_ct = self
                .click_through_enabled
                .swap(click_through, Ordering::Relaxed);
            if prev_vis != visible || prev_ct != click_through {
                self.handle.update(|_| {});
            }
        }
    }

    impl Drop for TrayController {
        fn drop(&mut self) {
            self.handle.shutdown();
        }
    }
}

#[cfg(target_os = "linux")]
pub use linux_ksni::TrayController;

#[cfg(not(target_os = "linux"))]
pub struct TrayController;

#[cfg(not(target_os = "linux"))]
impl TrayController {
    pub fn try_create(
        _event_tx: Sender<AppEvent>,
        _wake: WakeCallback,
        _initial_visible: bool,
        _initial_click_through: bool,
    ) -> Option<Self> {
        log::info!("native system tray backend not yet wired for this OS");
        None
    }

    pub fn sync_state(&self, _visible: bool, _click_through: bool) {}
}
