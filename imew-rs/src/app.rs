//! Main `eframe::App` loop managing the transparent, click-through Cat overlay viewport
//! plus secondary native viewports for the Pattern Editor and License window.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::{unbounded, Receiver, Sender};
use eframe::egui;

use crate::audio::AudioEngine;
use crate::hooks::installer::{check_hooks_status, install_all_hooks};
use crate::hooks::server::HookServer;
use crate::input::{GlobalInputEvent, GlobalInputHook, WakeCallback};
use crate::monitors::MonitorManager;
use crate::recorder::{start_share_recording, CaptureRegion};
use crate::state::{AppEvent, AppState};
use crate::tray::TrayController;
use crate::ui::cat_window::CatWindowUi;
use crate::ui::editor_window::EditorWindowUi;
use crate::ui::license_window::LicenseWindowUi;

pub struct ImewApp {
    state: AppState,
    audio: AudioEngine,
    event_tx: Sender<AppEvent>,
    event_rx: Receiver<AppEvent>,
    wake: WakeCallback,
    _hook_server: Option<HookServer>,
    _monitors: MonitorManager,
    _input_hook: GlobalInputHook,
    tray: Option<TrayController>,
    cat_ui: CatWindowUi,
    editor_ui: EditorWindowUi,
    license_ui: LicenseWindowUi,
    started_at: Instant,
    last_frame: Instant,
    initialized_passthrough: bool,
    last_focused: bool,
    next_topmost_refresh: Instant,
}

impl ImewApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (event_tx, event_rx) = unbounded::<AppEvent>();
        let ctx_wake = cc.egui_ctx.clone();
        let wake: WakeCallback = Arc::new(move || {
            ctx_wake.request_repaint();
        });

        let state = AppState::new();
        let audio = AudioEngine::spawn();
        let hook_server = HookServer::start(event_tx.clone(), wake.clone());
        let monitors = MonitorManager::start_all(event_tx.clone(), wake.clone());
        let input_hook = GlobalInputHook::start(event_tx.clone(), wake.clone());
        let tray = TrayController::try_create(
            event_tx.clone(),
            wake.clone(),
            state.cat_visible,
            state.settings.click_through_enabled,
        );

        let now = Instant::now();
        let mut app = Self {
            state,
            audio,
            event_tx,
            event_rx,
            wake,
            _hook_server: hook_server,
            _monitors: monitors,
            _input_hook: input_hook,
            tray,
            cat_ui: CatWindowUi::new(),
            editor_ui: EditorWindowUi::new(),
            license_ui: LicenseWindowUi::new(),
            started_at: now,
            last_frame: now,
            initialized_passthrough: false,
            last_focused: true,
            // Re-apply after the window is mapped: Xfwm4 ignores the pre-map
            // always-on-top message sent during window creation.
            next_topmost_refresh: now + Duration::from_millis(350),
        };

        if !app._input_hook.status().active {
            app.state
                .show_toast(app._input_hook.status().diagnostic.clone());
        }
        app
    }

    fn drain_events(&mut self, ctx: &egui::Context) {
        let mut sync_tray = false;

        while let Ok(event) = self.event_rx.try_recv() {
            match event {
                AppEvent::AgentState(payload) => {
                    let (complete, alert) = self.state.handle_agent_event(payload);
                    if complete {
                        self.audio
                            .play_completion_meow(self.state.settings.task_complete_sound_volume);
                    }
                    if alert {
                        self.audio
                            .play_reminder_alert(self.state.settings.task_complete_sound_volume);
                    }
                }
                AppEvent::GlobalInput(ev) => match ev {
                    GlobalInputEvent::KeyPress => {
                        if !self.state.editing_cat_name
                            && !self.state.editing_user_name
                            && !self.state.editing_fixed_message
                        {
                            self.state.trigger_key_press();
                        }
                    }
                    GlobalInputEvent::Wheel { .. } => {
                        if !self.state.editing_cat_name
                            && !self.state.editing_user_name
                            && !self.state.editing_fixed_message
                        {
                            self.state.trigger_scroll();
                        }
                    }
                    GlobalInputEvent::MouseMove { x, y } => {
                        self.state.global_cursor_pos = Some((x, y));
                        self.state.global_mouse_moves =
                            self.state.global_mouse_moves.saturating_add(1);
                        self.state.last_global_move = Some(Instant::now());
                        let ppp = ctx.pixels_per_point().max(1.0);
                        let lx = (x as f32) / ppp;
                        let ly = (y as f32) / ppp;
                        let outer_rect = ctx.input(|i| i.viewport().outer_rect);
                        let eye_rect = outer_rect.or_else(|| ctx.input(|i| i.viewport().inner_rect));
                        if let Some(rect) = eye_rect {
                            let cx = rect.center().x;
                            let cy = rect.top() + rect.height() * 0.42;
                            self.state.cursor_dx = lx - cx;
                            self.state.cursor_dy = ly - cy;
                        }

                        // Immediately unlock click-through from global cursor coords
                        // (never wait for egui's deadlocked hover_pos()).
                        if self.state.mouse_passthrough_active {
                            let should_unlock = if !self.state.settings.click_through_enabled {
                                true
                            } else if let (Some(rect), Some(hit)) =
                                (outer_rect, self.state.last_interactive_rect)
                            {
                                let screen_hit = hit.translate(rect.min.to_vec2());
                                screen_hit.contains(egui::Pos2::new(lx, ly))
                            } else {
                                true
                            };
                            if should_unlock {
                                self.state.mouse_passthrough_active = false;
                                ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(
                                    false,
                                ));
                            }
                        }
                    }
                    GlobalInputEvent::MouseButtonDown { primary } => {
                        if primary {
                            self.state.global_primary_down = true;
                        }
                    }
                    GlobalInputEvent::MouseButtonUp { primary } => {
                        if primary {
                            self.state.global_primary_down = false;
                        }
                    }
                    GlobalInputEvent::KeyRelease => {}
                },
                AppEvent::InputHookLost { diagnostic } => {
                    // Hard failsafe: never allow click-through deadlock or stuck drag if rdev dies.
                    self.state.global_mouse_moves = 0;
                    self.state.last_global_move = None;
                    self.state.global_primary_down = false;
                    if self.state.mouse_passthrough_active {
                        self.state.mouse_passthrough_active = false;
                        ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
                    }
                    self.state.show_toast(diagnostic);
                }
                AppEvent::ToggleCatVisibility => {
                    self.state.cat_visible = !self.state.cat_visible;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.state.cat_visible));
                    sync_tray = true;
                }
                AppEvent::ToggleClickThrough => {
                    self.state.settings.click_through_enabled =
                        !self.state.settings.click_through_enabled;
                    self.state.save_settings();
                    if !self.state.settings.click_through_enabled {
                        self.state.mouse_passthrough_active = false;
                        ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
                    } else if !self._input_hook.is_active() {
                        self.state.mouse_passthrough_active = false;
                        ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
                        self.state
                            .show_toast("Global mouse hook unavailable; keeping cat clickable.");
                    }
                    sync_tray = true;
                }
                AppEvent::OpenEditor => {
                    self.state.editor_open = true;
                }
                AppEvent::OpenLicense => {
                    self.state.license_open = true;
                }
                AppEvent::InstallHooks => {
                    let report = install_all_hooks();
                    self.state.show_toast(report.summary());
                }
                AppEvent::CheckHooks => {
                    let report = check_hooks_status();
                    self.state.show_toast(report.summary());
                }
                AppEvent::TriggerStretch => {
                    self.state.trigger_stretch();
                }
                AppEvent::TriggerJump => {
                    self.state.trigger_jump();
                }
                AppEvent::StartRecording { duration_sec, gif } => {
                    if self.state.recording_active {
                        self.state.show_toast("Recording already in progress...");
                        continue;
                    }
                    let outer = ctx.input(|i| i.viewport().outer_rect);
                    let (x, y, width, height) = if let Some(r) = outer {
                        (
                            r.left().round() as i32,
                            r.top().round() as i32,
                            r.width().round().max(120.0) as u32,
                            r.height().round().max(120.0) as u32,
                        )
                    } else {
                        (0, 0, 380, 420)
                    };
                    self.state.recording_active = true;
                    start_share_recording(
                        CaptureRegion {
                            x,
                            y,
                            width,
                            height,
                        },
                        duration_sec,
                        gif,
                        self.event_tx.clone(),
                        self.wake.clone(),
                    );
                }
                AppEvent::RecorderStatus { ok, message } => {
                    if !ok || message.starts_with("Saved clip:") {
                        self.state.recording_active = false;
                    }
                    self.state.show_toast(message);
                }
                AppEvent::Quit => {
                    if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
                        self.state.settings.pet_position = Some(crate::state::PetPosition {
                            x: outer.left(),
                            y: outer.top(),
                        });
                    }
                    self.state.save_settings();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }

        if sync_tray {
            if let Some(tray) = &self.tray {
                tray.sync_state(
                    self.state.cat_visible,
                    self.state.settings.click_through_enabled,
                );
            }
        }
    }
}

impl eframe::App for ImewApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = now
            .duration_since(self.last_frame)
            .as_secs_f32()
            .clamp(0.001, 0.1);
        self.last_frame = now;
        let time_sec = now.duration_since(self.started_at).as_secs_f64();

        self.drain_events(ctx);

        // Keep the overlay above normal windows even when another app is active.
        // Re-assert after mapping, on focus loss, and periodically as a safety net.
        let focused = ctx.input(|i| i.viewport().focused).unwrap_or(true);
        let focus_lost = self.last_focused && !focused;
        self.last_focused = focused;
        if now >= self.next_topmost_refresh || focus_lost {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                egui::viewport::WindowLevel::AlwaysOnTop,
            ));
            self.next_topmost_refresh = now + Duration::from_millis(1500);
        }

        let (play_complete, play_alert) = self.state.tick(dt);
        if play_complete {
            self.audio
                .play_completion_meow(self.state.settings.task_complete_sound_volume);
        }
        if play_alert {
            self.audio
                .play_reminder_alert(self.state.settings.task_complete_sound_volume);
        }

        if !self.initialized_passthrough {
            self.initialized_passthrough = true;
            self.state.mouse_passthrough_active = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
        }

        // Primary frameless, transparent, dynamically click-through Cat overlay viewport
        let input_hook_active = self._input_hook.is_active();
        if (!self.state.settings.click_through_enabled
            || !input_hook_active
            || self.state.global_mouse_moves < 2)
            && self.state.mouse_passthrough_active
        {
            self.state.mouse_passthrough_active = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
        }
        self.cat_ui.show(
            ctx,
            &mut self.state,
            &self.audio,
            &self.event_tx,
            time_sec,
            dt,
            input_hook_active,
        );

        if let Some(tray) = &self.tray {
            tray.sync_state(
                self.state.cat_visible,
                self.state.settings.click_through_enabled,
            );
        }

        // Secondary Pattern Editor viewport
        if self.state.editor_open {
            let editor_id = egui::ViewportId::from_hash_of("imew-pattern-editor");
            let builder = egui::ViewportBuilder::default()
                .with_title("Comnyang Pattern Editor")
                .with_inner_size([920.0, 620.0])
                .with_min_inner_size([720.0, 480.0]);
            ctx.show_viewport_immediate(editor_id, builder, |ctx, _class| {
                self.editor_ui.show(ctx, &mut self.state);
                if ctx.input(|i| i.viewport().close_requested()) {
                    self.state.editor_open = false;
                }
            });
        }

        // Secondary License viewport
        if self.state.license_open {
            let license_id = egui::ViewportId::from_hash_of("imew-license");
            let builder = egui::ViewportBuilder::default()
                .with_title("Comnyang License")
                .with_inner_size([400.0, 380.0])
                .with_resizable(false);
            ctx.show_viewport_immediate(license_id, builder, |ctx, _class| {
                self.license_ui.show(ctx, &mut self.state);
                if ctx.input(|i| i.viewport().close_requested()) {
                    self.state.license_open = false;
                }
            });
        }

        // Keep smooth 60 FPS whenever visible or any animation/interaction is active;
        // drop to low-power 250ms polling only while completely hidden and idle.
        let active_anim = self.state.cat_visible
            || self.state.purring
            || self.state.drag_stretch_t > 0.001
            || self.state.stretch_started_at.is_some()
            || self.state.jump_started_at.is_some()
            || self.state.press_until.is_some()
            || self.state.scroll_until.is_some()
            || self.state.hunting_until.is_some()
            || self.state.agent_thinking
            || self.state.pomodoro.running;
        let interval = if active_anim {
            Duration::from_millis(16)
        } else {
            Duration::from_millis(250)
        };
        ctx.request_repaint_after(interval);
    }
}
