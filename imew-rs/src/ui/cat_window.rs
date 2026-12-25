//! Port of `renderer/index.html` + `renderer/styles.css` + `renderer/renderer.js`.
//! Renders the pixel cat directly via `egui::Painter` using the exact silhouette masks,
//! patch coordinates, 4-layer cursor tracking, animations, steam, hearts, speech bubbles,
//! reminders panel, and right-click context menu from the original app.

use std::time::Duration;

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};

use crate::audio::AudioEngine;
use crate::presets::{parse_hex_rgb, PartKind};
use crate::state::{
    AppEvent, AppState, CatPose, Language, PetPosition, PomodoroMode, SpeechKind, PET_SIZE_OPTIONS,
};

#[derive(Default)]
pub struct CatWindowUi {
    new_rem_time: String,
    new_rem_msg: String,
    new_rem_repeat_custom: bool,
    new_rem_days: [bool; 7],
    dragging_cat: bool,
}

impl CatWindowUi {
    pub fn new() -> Self {
        Self {
            new_rem_time: "14:00".to_string(),
            ..Default::default()
        }
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        state: &mut AppState,
        audio: &AudioEngine,
        event_tx: &crossbeam_channel::Sender<AppEvent>,
        time_sec: f64,
    ) {
        // Global input events when this window has focus
        ctx.input(|i| {
            if !state.editing_cat_name && !state.editing_user_name && !state.editing_fixed_message {
                if i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. })) {
                    state.trigger_key_press();
                }
                if i.raw_scroll_delta.y.abs() > 0.5 {
                    state.trigger_scroll();
                }
            }
            if let Some(pos) = i.pointer.hover_pos() {
                let rect = ctx.screen_rect();
                let center = Pos2::new(rect.center().x, rect.top() + rect.height() * 0.45);
                state.cursor_dx = pos.x - center.x;
                state.cursor_dy = pos.y - center.y;
            }
        });

        let panel_frame = egui::Frame::none().fill(Color32::TRANSPARENT);
        egui::CentralPanel::default().frame(panel_frame).show(ctx, |ui| {
            let avail = ui.available_rect_before_wrap();
            let cat_size = state.settings.pet_size.clamp(60.0, 240.0);
            let cat_top = avail.top() + avail.height() * 0.25;
            let cat_rect = Rect::from_center_size(
                Pos2::new(avail.center().x, cat_top + cat_size * 0.5),
                Vec2::splat(cat_size),
            );

            // Interactive hit area for dragging, petting/purring, and right-click menu
            let cat_resp = ui.allocate_rect(cat_rect, Sense::click_and_drag());
            if cat_resp.drag_started_by(egui::PointerButton::Primary) {
                self.dragging_cat = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if cat_resp.drag_stopped() {
                self.dragging_cat = false;
                state.drag_stretch_t = 0.0;
                if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
                    state.settings.pet_position = Some(PetPosition {
                        x: outer.left(),
                        y: outer.top(),
                    });
                    state.save_settings();
                }
            }

            // Head-petting purr detection
            let pointer_hover = cat_resp.hovered() && !self.dragging_cat && state.pose == CatPose::Idle;
            if pointer_hover {
                let moving = ctx.input(|i| i.pointer.delta().length() > 1.2);
                if moving {
                    if !state.purring {
                        state.purring = true;
                        audio.set_purring(true);
                    }
                }
            } else if state.purring {
                state.purring = false;
                audio.set_purring(false);
            }

            // Draw pixel cat using exact SVG coordinate system (-8..-10..42..40 -> 50x50)
            draw_pixel_cat(ui.painter(), cat_rect, state, time_sec);

            // Thinking dots (AI agent active)
            if state.agent_thinking {
                let dots_pos = Pos2::new(cat_rect.left() - 10.0, cat_rect.top() + 18.0);
                let dots_rect = Rect::from_center_size(dots_pos, Vec2::new(28.0, 14.0));
                ui.painter().rect_filled(dots_rect, 0.0, Color32::WHITE);
                ui.painter().rect_stroke(dots_rect, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
                let phase = ((time_sec * 3.0) as usize) % 3;
                for idx in 0..3 {
                    let active = idx == phase;
                    let alpha = if active { 255 } else { 75 };
                    let p = Pos2::new(dots_rect.left() + 5.0 + idx as f32 * 7.0, dots_rect.center().y - if active { 1.5 } else { 0.0 });
                    ui.painter().rect_filled(
                        Rect::from_center_size(p, Vec2::splat(4.0)),
                        0.0,
                        Color32::from_rgba_unmultiplied(17, 17, 17, alpha),
                    );
                }
            }

            // Speech bubble / Pomodoro timer / Fixed message
            draw_speech_bubble(ui, cat_rect, state);

            // Name badge below cat
            if state.settings.show_cat_name && !state.editing_cat_name {
                let badge_pos = Pos2::new(cat_rect.center().x, cat_rect.bottom() + 6.0);
                let galley = ui.painter().layout_no_wrap(
                    state.settings.cat_name.clone(),
                    FontId::monospace(11.0),
                    Color32::from_rgb(23, 23, 23),
                );
                let bg = Rect::from_center_size(badge_pos + Vec2::new(0.0, 6.0), galley.size() + Vec2::new(14.0, 6.0));
                ui.painter().rect_filled(bg, 0.0, Color32::WHITE);
                ui.painter().rect_stroke(bg, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
                ui.painter().galley(bg.center() - galley.size() * 0.5, galley, Color32::BLACK);
            }

            // Toast notification (e.g. after hook install)
            if let Some((msg, _)) = &state.toast_message {
                let toast_pos = Pos2::new(avail.center().x, avail.bottom() - 18.0);
                let galley = ui.painter().layout_no_wrap(msg.clone(), FontId::monospace(10.0), Color32::WHITE);
                let bg = Rect::from_center_size(toast_pos, galley.size() + Vec2::new(14.0, 8.0));
                ui.painter().rect_filled(bg, 0.0, Color32::from_rgb(23, 23, 23));
                ui.painter().galley(bg.center() - galley.size() * 0.5, galley, Color32::WHITE);
            }

            // Optional floating reminder clock button
            if state.settings.show_reminder_button_outside {
                let btn_rect = Rect::from_min_size(
                    Pos2::new(cat_rect.right() - 8.0, cat_rect.top() - 4.0),
                    Vec2::splat(22.0),
                );
                let btn_resp = ui.allocate_rect(btn_rect, Sense::click());
                ui.painter().rect_filled(btn_rect, 0.0, Color32::WHITE);
                ui.painter().rect_stroke(btn_rect, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
                ui.painter().text(
                    btn_rect.center(),
                    Align2::CENTER_CENTER,
                    "⏰",
                    FontId::proportional(11.0),
                    Color32::BLACK,
                );
                if btn_resp.clicked() {
                    state.reminder_panel_open = !state.reminder_panel_open;
                }
            }

            // Context menu on right-click
            cat_resp.context_menu(|ui| {
                self.build_context_menu(ui, state, event_tx);
            });

            // Dynamic click-through: transparent pixels pass clicks to windows beneath.
            // Re-enable mouse input whenever hovering the cat/controls, dragging, editing, or menu open.
            let menu_or_dialog_open = state.editing_cat_name
                || state.editing_user_name
                || state.editing_fixed_message
                || state.reminder_panel_open
                || ctx.memory(|m| m.any_popup_open());
            let mut interactive = cat_rect.expand(20.0);
            if state.settings.show_reminder_button_outside {
                let btn_rect = Rect::from_min_size(
                    Pos2::new(cat_rect.right() - 8.0, cat_rect.top() - 4.0),
                    Vec2::splat(22.0),
                );
                interactive = interactive.union(btn_rect.expand(8.0));
            }
            if state.speech.is_some()
                || state.pomodoro.visible
                || !state.settings.fixed_message.is_empty()
            {
                let bubble_zone = Rect::from_min_max(
                    Pos2::new(cat_rect.left() - 48.0, cat_rect.top() - 56.0),
                    Pos2::new(cat_rect.right() + 48.0, cat_rect.top() + 8.0),
                );
                interactive = interactive.union(bubble_zone);
            }

            let pointer_local = state
                .global_cursor_pos
                .and_then(|(gx, gy)| {
                    ctx.input(|i| i.viewport().inner_rect)
                        .map(|r| Pos2::new(gx as f32 - r.left(), gy as f32 - r.top()))
                })
                .or_else(|| ctx.input(|i| i.pointer.hover_pos()));

            let want_passthrough = state.settings.click_through_enabled
                && !self.dragging_cat
                && !menu_or_dialog_open
                && pointer_local.map(|p| !interactive.contains(p)).unwrap_or(false);

            if want_passthrough != state.mouse_passthrough_active {
                state.mouse_passthrough_active = want_passthrough;
                ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(want_passthrough));
            }
        });

        // Inline editors & Reminder Panel
        self.show_inline_dialogs(ctx, state, audio);
    }

    fn build_context_menu(
        &self,
        ui: &mut egui::Ui,
        state: &mut AppState,
        event_tx: &crossbeam_channel::Sender<AppEvent>,
    ) {
        ui.label(format!("Comnyang v{}", crate::state::APP_VERSION));
        ui.separator();

        if ui.button("Fixed message").clicked() {
            state.fixed_message_draft = state.settings.fixed_message.clone();
            state.editing_fixed_message = true;
            ui.close_menu();
        }
        ui.menu_button("Reminders", |ui| {
            if ui.button("Open reminders").clicked() {
                state.reminder_panel_open = true;
                ui.close_menu();
            }
            if ui
                .checkbox(&mut state.settings.show_reminder_button_outside, "Show button outside")
                .changed()
            {
                state.save_settings();
            }
        });
        ui.menu_button("Pomodoro", |ui| {
            let label = if state.pomodoro.running { "Pause" } else { "Start" };
            if ui.button(label).clicked() {
                if state.pomodoro.running {
                    state.pause_pomodoro();
                } else {
                    state.start_pomodoro();
                }
                ui.close_menu();
            }
            if ui.button("Reset").clicked() {
                state.reset_pomodoro();
                ui.close_menu();
            }
            ui.separator();
            ui.menu_button("Focus time", |ui| {
                for min in [15u32, 20, 25, 30, 40, 45, 50, 60] {
                    if ui.selectable_label(state.settings.pomodoro_focus_min == min, format!("{min} min")).clicked() {
                        state.settings.pomodoro_focus_min = min;
                        if !state.pomodoro.running && state.pomodoro.mode == PomodoroMode::Focus {
                            state.pomodoro.remaining_sec = min * 60;
                        }
                        state.save_settings();
                        ui.close_menu();
                    }
                }
            });
            ui.menu_button("Break time", |ui| {
                for min in [5u32, 10, 15] {
                    if ui.selectable_label(state.settings.pomodoro_rest_sec == min * 60, format!("{min} min")).clicked() {
                        state.settings.pomodoro_rest_sec = min * 60;
                        if !state.pomodoro.running && state.pomodoro.mode == PomodoroMode::Rest {
                            state.pomodoro.remaining_sec = min * 60;
                        }
                        state.save_settings();
                        ui.close_menu();
                    }
                }
            });
        });
        ui.menu_button("Break Stretch", |ui| {
            if ui.button("Start break stretch now").clicked() {
                state.trigger_stretch();
                ui.close_menu();
            }
            ui.separator();
            for min in [0u32, 10, 15, 20, 30, 45, 60, 90, 120] {
                let text = if min == 0 {
                    "Off".to_string()
                } else {
                    format!("Every {min} min")
                };
                if ui.selectable_label(state.settings.stretch_interval_min == min, text).clicked() {
                    state.settings.stretch_interval_min = min;
                    state.save_settings();
                    ui.close_menu();
                }
            }
        });
        if ui.button("Jump now").clicked() {
            state.trigger_jump();
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Tell my name").clicked() {
            state.user_name_draft = state.settings.user_name.clone();
            state.editing_user_name = true;
            ui.close_menu();
        }
        if ui.button("Set Comnyang name").clicked() {
            state.cat_name_draft = state.settings.cat_name.clone();
            state.editing_cat_name = true;
            ui.close_menu();
        }
        if ui.checkbox(&mut state.settings.show_cat_name, "Show Comnyang name").changed() {
            state.save_settings();
        }
        ui.separator();
        if ui.button("Pattern Editor").clicked() {
            let _ = event_tx.send(AppEvent::OpenEditor);
            ui.close_menu();
        }
        if ui
            .checkbox(
                &mut state.settings.click_through_enabled,
                "Auto click-through",
            )
            .changed()
        {
            state.save_settings();
            if !state.settings.click_through_enabled {
                state.mouse_passthrough_active = false;
            }
        }
        ui.menu_button("Record share clip", |ui| {
            if ui.button("Record 5s MP4").clicked() {
                let _ = event_tx.send(AppEvent::StartRecording {
                    duration_sec: 5,
                    gif: false,
                });
                ui.close_menu();
            }
            if ui.button("Record 10s MP4").clicked() {
                let _ = event_tx.send(AppEvent::StartRecording {
                    duration_sec: 10,
                    gif: false,
                });
                ui.close_menu();
            }
            if ui.button("Record 5s GIF").clicked() {
                let _ = event_tx.send(AppEvent::StartRecording {
                    duration_sec: 5,
                    gif: true,
                });
                ui.close_menu();
            }
        });
        ui.menu_button("AI Agent Hooks", |ui| {
            if ui.button("Install AI Agent Hooks").clicked() {
                let _ = event_tx.send(AppEvent::InstallHooks);
                ui.close_menu();
            }
            if ui.button("Check AI Agent Hooks").clicked() {
                let _ = event_tx.send(AppEvent::CheckHooks);
                ui.close_menu();
            }
        });
        ui.menu_button("Task complete sound", |ui| {
            for (label, vol) in [("Off", 0.0_f32), ("Low", 0.1), ("Normal", 0.6), ("High", 0.9)] {
                let active = (state.settings.task_complete_sound_volume - vol).abs() < 0.02;
                if ui.selectable_label(active, label).clicked() {
                    state.settings.task_complete_sound_volume = vol;
                    state.save_settings();
                    ui.close_menu();
                }
            }
        });
        ui.menu_button("Size", |ui| {
            for &sz in PET_SIZE_OPTIONS {
                if ui
                    .selectable_label((state.settings.pet_size - sz).abs() < 1.0, format!("{sz:.0} × {sz:.0}"))
                    .clicked()
                {
                    state.settings.pet_size = sz;
                    state.save_settings();
                    ui.close_menu();
                }
            }
        });
        ui.menu_button("Language", |ui| {
            for (label, lang) in [
                ("English", Language::En),
                ("한국어", Language::Ko),
                ("日本語", Language::Ja),
            ] {
                if ui.selectable_label(state.settings.language == lang, label).clicked() {
                    state.set_language(lang);
                    ui.close_menu();
                }
            }
        });
        ui.separator();
        if ui.button("License").clicked() {
            let _ = event_tx.send(AppEvent::OpenLicense);
            ui.close_menu();
        }
        if ui.button("Quit").clicked() {
            let _ = event_tx.send(AppEvent::Quit);
            ui.close_menu();
        }
    }

    fn show_inline_dialogs(
        &mut self,
        ctx: &egui::Context,
        state: &mut AppState,
        audio: &AudioEngine,
    ) {
        if state.editing_cat_name {
            egui::Window::new("Set Comnyang name")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.text_edit_singleline(&mut state.cat_name_draft);
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            let name = state.cat_name_draft.trim();
                            state.settings.cat_name = if name.is_empty() {
                                "Comnyang".to_string()
                            } else {
                                name.chars().take(24).collect()
                            };
                            state.save_settings();
                            state.editing_cat_name = false;
                        }
                        if ui.button("Cancel").clicked() {
                            state.editing_cat_name = false;
                        }
                    });
                });
        }

        if state.editing_user_name {
            egui::Window::new("Tell my name")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("Comnyang will call you for reminders and breaks.");
                    ui.text_edit_singleline(&mut state.user_name_draft);
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            state.settings.user_name = state.user_name_draft.trim().chars().take(24).collect();
                            state.save_settings();
                            state.editing_user_name = false;
                            if !state.settings.user_name.is_empty() {
                                state.trigger_jump();
                                audio.play_completion_meow(state.settings.task_complete_sound_volume);
                                let greeting = format!("Hi, {}!", state.settings.user_name);
                                state.show_speech(greeting, SpeechKind::Notice, Some(Duration::from_millis(2200)));
                            }
                        }
                        if ui.button("Cancel").clicked() {
                            state.editing_user_name = false;
                        }
                    });
                });
        }

        if state.editing_fixed_message {
            egui::Window::new("Fixed message")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.text_edit_singleline(&mut state.fixed_message_draft);
                    ui.horizontal(|ui| {
                        if ui.button("OK").clicked() {
                            state.settings.fixed_message = state.fixed_message_draft.trim().chars().take(80).collect();
                            state.save_settings();
                            state.editing_fixed_message = false;
                        }
                        if ui.button("Clear").clicked() {
                            state.settings.fixed_message.clear();
                            state.save_settings();
                            state.editing_fixed_message = false;
                        }
                        if ui.button("Cancel").clicked() {
                            state.editing_fixed_message = false;
                        }
                    });
                });
        }

        if state.reminder_panel_open {
            let mut open = state.reminder_panel_open;
            egui::Window::new("Reminders")
                .open(&mut open)
                .resizable(false)
                .default_width(280.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("HH:MM");
                        ui.add(egui::TextEdit::singleline(&mut self.new_rem_time).desired_width(54.0));
                        ui.checkbox(&mut self.new_rem_repeat_custom, "Days");
                    });
                    if self.new_rem_repeat_custom {
                        ui.horizontal(|ui| {
                            for (i, d) in ["S", "M", "T", "W", "T", "F", "S"].iter().enumerate() {
                                ui.checkbox(&mut self.new_rem_days[i], *d);
                            }
                        });
                    }
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.new_rem_msg)
                                .hint_text("What should Comnyang remind you?")
                                .desired_width(190.0),
                        );
                        if ui.button("Add").clicked() {
                            let days: Vec<u8> = self
                                .new_rem_days
                                .iter()
                                .enumerate()
                                .filter_map(|(i, &on)| if on { Some(i as u8) } else { None })
                                .collect();
                            let repeat = if self.new_rem_repeat_custom { "custom" } else { "none" };
                            if state.add_reminder(
                                self.new_rem_time.trim().to_string(),
                                self.new_rem_msg.clone(),
                                repeat.to_string(),
                                days,
                            ) {
                                self.new_rem_msg.clear();
                            }
                        }
                    });
                    ui.separator();
                    let list = state.settings.reminders.clone();
                    if list.is_empty() {
                        ui.label("Add a reminder and Comnyang will tell you on time.");
                    } else {
                        for r in list {
                            ui.horizontal(|ui| {
                                ui.monospace(&r.time);
                                ui.label(&r.message);
                                if ui.small_button("×").clicked() {
                                    state.delete_reminder(&r.id);
                                }
                            });
                        }
                    }
                });
            state.reminder_panel_open = open;
        }
    }
}

fn draw_speech_bubble(ui: &mut egui::Ui, cat_rect: Rect, state: &mut AppState) {
    let (text, bg, fg, show_pomo_controls) = if let Some(b) = &state.speech {
        let (bg, fg) = match b.kind {
            SpeechKind::Complete => (Color32::from_rgb(35, 163, 91), Color32::WHITE),
            SpeechKind::Reminder | SpeechKind::Focus => (Color32::from_rgb(227, 59, 59), Color32::WHITE),
            SpeechKind::Break => (Color32::WHITE, Color32::from_rgb(13, 61, 34)),
            _ => (Color32::WHITE, Color32::from_rgb(17, 17, 17)),
        };
        (b.text.clone(), bg, fg, false)
    } else if state.pomodoro.visible {
        let m = state.pomodoro.remaining_sec / 60;
        let s = state.pomodoro.remaining_sec % 60;
        let bg = match state.pomodoro.mode {
            PomodoroMode::Focus => Color32::from_rgb(227, 59, 59),
            PomodoroMode::Rest => Color32::from_rgb(35, 163, 91),
        };
        (format!("{m:02}:{s:02}"), bg, Color32::WHITE, true)
    } else if !state.settings.fixed_message.is_empty() {
        (state.settings.fixed_message.clone(), Color32::WHITE, Color32::from_rgb(17, 17, 17), false)
    } else {
        return;
    };

    let extra_w = if show_pomo_controls { 48.0 } else { 0.0 };
    let galley = ui.painter().layout_no_wrap(text, FontId::monospace(12.0), fg);
    let bubble_size = Vec2::new(galley.size().x + 16.0 + extra_w, galley.size().y + 10.0);
    let bubble_rect = Rect::from_center_size(
        Pos2::new(cat_rect.center().x, cat_rect.top() - bubble_size.y * 0.5 - 10.0),
        bubble_size,
    );

    ui.painter().rect_filled(bubble_rect, 0.0, bg);
    ui.painter().rect_stroke(bubble_rect, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
    ui.painter().galley(
        Pos2::new(bubble_rect.left() + 8.0, bubble_rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );

    if show_pomo_controls {
        let btn_y = bubble_rect.center().y;
        let pause_rect = Rect::from_center_size(Pos2::new(bubble_rect.right() - 32.0, btn_y), Vec2::splat(16.0));
        let reset_rect = Rect::from_center_size(Pos2::new(bubble_rect.right() - 12.0, btn_y), Vec2::splat(16.0));
        let p_resp = ui.allocate_rect(pause_rect, Sense::click());
        let r_resp = ui.allocate_rect(reset_rect, Sense::click());
        ui.painter().rect_filled(pause_rect, 0.0, Color32::WHITE);
        ui.painter().rect_filled(reset_rect, 0.0, Color32::WHITE);
        ui.painter().text(
            pause_rect.center(),
            Align2::CENTER_CENTER,
            if state.pomodoro.running { "||" } else { "▶" },
            FontId::monospace(8.0),
            Color32::BLACK,
        );
        ui.painter().text(
            reset_rect.center(),
            Align2::CENTER_CENTER,
            "×",
            FontId::monospace(10.0),
            Color32::BLACK,
        );
        if p_resp.clicked() {
            if state.pomodoro.running {
                state.pause_pomodoro();
            } else {
                state.start_pomodoro();
            }
        }
        if r_resp.clicked() {
            state.reset_pomodoro();
        }
    }
}

/// Rasterizes the authentic pixel cat from `svg/cat-idle-follow-v2.svg` coordinates
/// and `PartKind` silhouette masks + user spots + 4-layer tracking + heat/steam/hearts.
fn draw_pixel_cat(painter: &egui::Painter, rect: Rect, state: &AppState, time_sec: f64) {
    let base_rgb = parse_hex_rgb(&state.pattern.base_color);
    let base_color = Color32::from_rgb(base_rgb[0], base_rgb[1], base_rgb[2]);
    let lum = (0.299 * base_rgb[0] as f32 + 0.587 * base_rgb[1] as f32 + 0.114 * base_rgb[2] as f32) / 255.0;
    let outline_color = if lum > 0.5 { Color32::BLACK } else { Color32::WHITE };

    let eye_bg_rgb = parse_hex_rgb(&state.pattern.eye_bg_color);
    let eye_bg = Color32::from_rgb(eye_bg_rgb[0], eye_bg_rgb[1], eye_bg_rgb[2]);
    let common_eye = parse_hex_rgb(&state.pattern.eye_color);
    let eye_l_rgb = if state.pattern.odd_eye {
        parse_hex_rgb(&state.pattern.eye_color_left)
    } else {
        common_eye
    };
    let eye_r_rgb = if state.pattern.odd_eye {
        parse_hex_rgb(&state.pattern.eye_color_right)
    } else {
        common_eye
    };
    let eye_l = Color32::from_rgb(eye_l_rgb[0], eye_l_rgb[1], eye_l_rgb[2]);
    let eye_r = Color32::from_rgb(eye_r_rgb[0], eye_r_rgb[1], eye_r_rgb[2]);

    // Map 40x40 pixel space inside rect
    let scale = rect.width() / 40.0;
    let jump_y = match state.pose {
        CatPose::JumpIng => -18.0,
        CatPose::JumpStart => -2.0,
        _ => 0.0,
    };
    let breathe = (time_sec * 1.8).sin() as f32 * 0.35;
    let origin = Pos2::new(rect.left() + 6.0 * scale, rect.top() + 3.0 * scale + jump_y + breathe);

    let body_off = Vec2::new(state.tracking_body.0, state.tracking_body.1);
    let face_off = Vec2::new(state.tracking_face.0, state.tracking_face.1);
    let eye_off = Vec2::new(state.tracking_eyes.0, state.tracking_eyes.1);
    let pupil_off = Vec2::new(state.tracking_pupil.0, state.tracking_pupil.1);

    let tail_wag = ((time_sec * 1.6).sin() as f32) * if state.purring { 2.2 } else { 0.8 };
    let paw_l_dy = if state.pose == CatPose::PressLeft { 2.0 } else { 0.0 };
    let paw_r_dy = if state.pose == CatPose::PressRight { 2.0 } else { 0.0 };
    let stretch_dy = if state.pose == CatPose::StretchPose { -2.0 } else { 0.0 };

    // Helper: draw a silhouette part with optional 1px outline pass
    let draw_part = |part: PartKind, ox: f32, oy: f32, fill_override: Option<Color32>| {
        let (w, h) = part.cells();
        if let Some(ov) = fill_override {
            for y in 0..h {
                for x in 0..w {
                    if !part.in_silhouette(x, y) {
                        continue;
                    }
                    let px = origin.x + (ox + x as f32) * scale;
                    let py = origin.y + (oy + y as f32) * scale;
                    painter.rect_filled(Rect::from_min_size(Pos2::new(px, py), Vec2::splat(scale + 0.5)), 0.0, ov);
                }
            }
            return;
        }
        // Outline halo
        for y in 0..h {
            for x in 0..w {
                if !part.in_silhouette(x, y) {
                    continue;
                }
                let px = origin.x + (ox + x as f32) * scale;
                let py = origin.y + (oy + y as f32) * scale;
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(px - scale * 0.6, py - scale * 0.6), Vec2::splat(scale * 2.2)),
                    0.0,
                    outline_color,
                );
            }
        }
        // Base fill
        for y in 0..h {
            for x in 0..w {
                if !part.in_silhouette(x, y) {
                    continue;
                }
                let px = origin.x + (ox + x as f32) * scale;
                let py = origin.y + (oy + y as f32) * scale;
                painter.rect_filled(Rect::from_min_size(Pos2::new(px, py), Vec2::splat(scale + 0.4)), 0.0, base_color);
            }
        }
        // Pattern spots
        for spot in state.pattern.spots(part) {
            if !part.in_silhouette(spot.x, spot.y) {
                continue;
            }
            let srgb = parse_hex_rgb(&spot.color);
            let px = origin.x + (ox + spot.x as f32) * scale;
            let py = origin.y + (oy + spot.y as f32) * scale;
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(px, py), Vec2::splat(scale + 0.4)),
                0.0,
                Color32::from_rgb(srgb[0], srgb[1], srgb[2]),
            );
        }
    };

    // Draw back-to-front matching SVG layer order
    draw_part(PartKind::Tail, 20.0 + body_off.x + tail_wag, 24.0 + body_off.y, None);
    draw_part(PartKind::Body, 3.0 + body_off.x, 19.0 + body_off.y + stretch_dy, None);
    draw_part(PartKind::LegFl, 6.0 + body_off.x, 25.0 + body_off.y + paw_l_dy, None);
    draw_part(PartKind::LegFr, 15.0 + body_off.x, 25.0 + body_off.y + paw_r_dy, None);
    draw_part(PartKind::EarL, 5.0 + face_off.x, 2.0 + face_off.y, None);
    draw_part(PartKind::EarR, 17.0 + face_off.x, 2.0 + face_off.y, None);
    draw_part(PartKind::Head, 3.0 + face_off.x, 4.0 + face_off.y, None);

    // Heat / Stretch tint overlay
    let (overlay_rgb, overlay_alpha) = if state.stretching_heat > 0.01 {
        ([60, 180, 90], (state.stretching_heat * 0.42).clamp(0.0, 0.42))
    } else if state.current_heat > 0.01 {
        ([220, 40, 40], (state.current_heat * 0.7).clamp(0.0, 0.7))
    } else {
        ([0, 0, 0], 0.0)
    };
    if overlay_alpha > 0.01 {
        let ov = Color32::from_rgba_unmultiplied(
            overlay_rgb[0],
            overlay_rgb[1],
            overlay_rgb[2],
            (overlay_alpha * 255.0) as u8,
        );
        draw_part(PartKind::Body, 3.0 + body_off.x, 19.0 + body_off.y + stretch_dy, Some(ov));
        draw_part(PartKind::Head, 3.0 + face_off.x, 4.0 + face_off.y, Some(ov));
    }

    // Whiskers
    for (wx, wy, ww) in [(0.0, 14.0, 5.0), (23.0, 14.0, 5.0), (0.0, 17.0, 6.0), (23.0, 17.0, 6.0)] {
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(origin.x + (wx + face_off.x) * scale, origin.y + (wy + face_off.y) * scale),
                Vec2::new(ww * scale, scale),
            ),
            0.0,
            base_color,
        );
    }

    // Eyes (blinking every ~4s or closed when purring)
    let blink = (time_sec % 4.0) > 3.85;
    if state.purring || blink {
        for ex in [7.0_f32, 16.0_f32] {
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(origin.x + (ex + face_off.x + eye_off.x) * scale, origin.y + (12.0 + face_off.y + eye_off.y) * scale),
                    Vec2::new(5.0 * scale, scale),
                ),
                0.0,
                outline_color,
            );
        }
    } else {
        for (ex, pupil_col) in [(7.0_f32, eye_l), (16.0_f32, eye_r)] {
            let bx = origin.x + (ex + face_off.x + eye_off.x) * scale;
            let by = origin.y + (10.0 + face_off.y + eye_off.y) * scale;
            painter.rect_filled(Rect::from_min_size(Pos2::new(bx, by + scale), Vec2::new(5.0 * scale, 3.0 * scale)), 0.0, eye_bg);
            painter.rect_filled(Rect::from_min_size(Pos2::new(bx + scale, by), Vec2::new(3.0 * scale, 5.0 * scale)), 0.0, eye_bg);
            let px = bx + scale + pupil_off.x * scale * 0.5;
            let py = by + scale + pupil_off.y * scale * 0.5;
            painter.rect_filled(Rect::from_min_size(Pos2::new(px, py), Vec2::splat(3.0 * scale)), 0.0, pupil_col);
        }
    }

    // Scroll unroll paper visual
    if state.pose == CatPose::Scroll {
        let paper = Rect::from_min_size(
            Pos2::new(origin.x + 8.0 * scale, origin.y + 24.0 * scale),
            Vec2::new(12.0 * scale, 10.0 * scale),
        );
        painter.rect_filled(paper, 0.0, Color32::WHITE);
        painter.rect_stroke(paper, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
    }

    // Purring pixel hearts
    if state.purring {
        for i in 0..3 {
            let t = ((time_sec * 1.1 + i as f64 * 0.33) % 1.0) as f32;
            let hx = rect.center().x + (-14.0 + i as f32 * 14.0) + t * 8.0;
            let hy = rect.top() + 8.0 - t * 26.0;
            let alpha = ((1.0 - t) * 255.0) as u8;
            painter.text(
                Pos2::new(hx, hy),
                Align2::CENTER_CENTER,
                "♥",
                FontId::proportional(13.0),
                Color32::from_rgba_unmultiplied(240, 80, 120, alpha),
            );
        }
    }

    // Red heat steam particles (heat > 0.5)
    if state.current_heat > 0.5 {
        let intensity = ((state.current_heat - 0.5) * 2.0).clamp(0.0, 1.0);
        for i in 0..5 {
            let t = ((time_sec * 0.9 + i as f64 * 0.2) % 1.0) as f32;
            let sx = rect.left() + rect.width() * (0.30 + i as f32 * 0.09);
            let sy = rect.top() + rect.height() * 0.12 - t * 24.0;
            let alpha = ((1.0 - t) * intensity * 255.0) as u8;
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(sx, sy), Vec2::new(3.0, 8.0)),
                0.0,
                Color32::from_rgba_unmultiplied(255, 69, 56, alpha),
            );
        }
    }
}
