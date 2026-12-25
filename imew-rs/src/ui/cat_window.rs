//! 1:1 native port of `renderer/index.html` + `renderer/styles.css` + `renderer/renderer.js`.
//! Renders the exact pixel-grid cat via `cat_renderer` onto a nearest-neighbor `TextureHandle`,
//! with exact pixel speech bubbles (+ triangle tail), thinking dots, name badge, pixel clock
//! reminder button & panel, `heart.svg` purr hearts, `#ff4538` heat steam, smooth drag-stretch,
//! HiDPI-safe dynamic click-through, and the full right-click context menu.

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, TextureHandle, TextureOptions,
    Vec2,
};

use crate::audio::AudioEngine;
use crate::state::{
    AppEvent, AppState, CatPose, Language, PetPosition, PomodoroMode, SpeechKind, PET_SIZE_OPTIONS,
};
use crate::ui::cat_renderer::{build_heart_image, render_cat_frame};

const DRAG_START_THRESHOLD_PX: f32 = 4.0;
const PURR_IDLE_TIMEOUT_MS: u64 = 420;
const PURR_LEAVE_GRACE_MS: u64 = 260;
const CLICK_PURR_DURATION_MS: u64 = 950;
const GLOBAL_CURSOR_STALE_SECS: f32 = 2.0;

struct PendingDrag {
    press_local: Pos2,
    press_global_phys: Option<(f64, f64)>,
    press_win_pos: Option<Pos2>,
}

pub struct CatWindowUi {
    new_rem_time: String,
    new_rem_msg: String,
    new_rem_repeat_custom: bool,
    new_rem_days: [bool; 7],
    pending_drag: Option<PendingDrag>,
    dragging_cat: bool,
    drag_elapsed: f32,
    drag_start_win_pos: Option<Pos2>,
    drag_start_cursor_phys: Option<(f64, f64)>,
    drag_start_local: Option<Pos2>,
    drag_saw_global_down: bool,
    wm_drag_moved: bool,
    last_sent_outer_pos: Option<Pos2>,
    last_pet_size: f32,
    purr_from_click: bool,
    last_pet_cursor: Option<Pos2>,
    last_global_pet_phys: Option<(f64, f64)>,
    cat_texture: Option<TextureHandle>,
    heart_texture: Option<TextureHandle>,
    drag_release_guard: bool,
    drag_stretch_vel: f32,
}

impl Default for CatWindowUi {
    fn default() -> Self {
        Self::new()
    }
}

impl CatWindowUi {
    pub fn new() -> Self {
        Self {
            new_rem_time: "14:00".to_string(),
            new_rem_msg: String::new(),
            new_rem_repeat_custom: false,
            new_rem_days: [false; 7],
            pending_drag: None,
            dragging_cat: false,
            drag_elapsed: 0.0,
            drag_start_win_pos: None,
            drag_start_cursor_phys: None,
            drag_start_local: None,
            drag_saw_global_down: false,
            wm_drag_moved: false,
            last_sent_outer_pos: None,
            last_pet_size: 120.0,
            purr_from_click: false,
            last_pet_cursor: None,
            last_global_pet_phys: None,
            cat_texture: None,
            heart_texture: None,
            drag_release_guard: false,
            drag_stretch_vel: 0.0,
        }
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        state: &mut AppState,
        audio: &AudioEngine,
        event_tx: &crossbeam_channel::Sender<AppEvent>,
        time_sec: f64,
        dt: f32,
        input_hook_active: bool,
    ) {
        let now = Instant::now();
        let mut reset_egui_pointer = false;

        // Keep transparent window tightly sized to the selected pet size + bubble headroom
        let pet_size = state.settings.pet_size.clamp(60.0, 240.0);
        if (self.last_pet_size - pet_size).abs() > 0.5 {
            self.last_pet_size = pet_size;
            let w = (pet_size + 200.0).max(320.0);
            let h = (pet_size + 240.0).max(360.0);
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(w, h)));
        }

        // Focused-window keyboard / scroll fallback (complements global `rdev` hook)
        let screen_rect = ctx.screen_rect();
        ctx.input(|i| {
            if !state.editing_cat_name && !state.editing_user_name && !state.editing_fixed_message {
                if i.events
                    .iter()
                    .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
                {
                    state.trigger_key_press();
                }
                if i.raw_scroll_delta.y.abs() > 0.5 {
                    state.trigger_scroll();
                }
            }
            if let Some(pos) = i.pointer.hover_pos() {
                let center = Pos2::new(
                    screen_rect.center().x,
                    screen_rect.top() + screen_rect.height() * 0.42,
                );
                state.cursor_dx = pos.x - center.x;
                state.cursor_dy = pos.y - center.y;
            }
        });

        // Smooth drag-stretch while held; underdamped spring settle gives a
        // lively little leg/body jiggle after the cat is placed.
        if self.dragging_cat {
            self.drag_elapsed += dt;
            self.drag_stretch_vel = 0.0;
            state.drag_stretch_t = (state.drag_stretch_t + dt * 5.0).min(1.0);
            state.drag_jiggling = true;
        } else {
            self.drag_elapsed = 0.0;
            if state.drag_stretch_t.abs() > 0.001 || self.drag_stretch_vel.abs() > 0.01 {
                let stiffness = 140.0_f32;
                let damping = 11.0_f32;
                let accel =
                    -stiffness * state.drag_stretch_t - damping * self.drag_stretch_vel;
                self.drag_stretch_vel += accel * dt;
                state.drag_stretch_t += self.drag_stretch_vel * dt;
                state.drag_jiggling = true;
                if state.drag_stretch_t.abs() < 0.006
                    && self.drag_stretch_vel.abs() < 0.05
                {
                    state.drag_stretch_t = 0.0;
                    self.drag_stretch_vel = 0.0;
                    state.drag_jiggling = false;
                }
            } else {
                state.drag_stretch_t = 0.0;
                state.drag_jiggling = false;
            }
        }

        // Expire purr timer smoothly so stroking/clicking feels natural (never flickers off in 16ms)
        if state.purring {
            let expired = state.purr_until.map(|u| now >= u).unwrap_or(false);
            if expired || self.dragging_cat || state.pose != CatPose::Idle {
                state.purring = false;
                state.purr_until = None;
                self.purr_from_click = false;
                audio.set_purring(false);
            }
        } else {
            self.purr_from_click = false;
        }

        // Rasterize exact pixel-grid cat frame for the current pose/animation tick
        let frame = render_cat_frame(state, time_sec);
        let tex_id = match &mut self.cat_texture {
            Some(tex) => {
                tex.set(frame.image, TextureOptions::NEAREST);
                tex.id()
            }
            None => {
                let tex = ctx.load_texture("imew-cat-sprite", frame.image, TextureOptions::NEAREST);
                let id = tex.id();
                self.cat_texture = Some(tex);
                id
            }
        };

        let heart_tex_id = match &self.heart_texture {
            Some(tex) => tex.id(),
            None => {
                let tex = ctx.load_texture(
                    "imew-heart-sprite",
                    build_heart_image(),
                    TextureOptions::NEAREST,
                );
                let id = tex.id();
                self.heart_texture = Some(tex);
                id
            }
        };

        let panel_frame = egui::Frame::none().fill(Color32::TRANSPARENT);
        egui::CentralPanel::default().frame(panel_frame).show(ctx, |ui| {
            let avail = ui.available_rect_before_wrap();
            let cat_size = pet_size;
            // Match `renderer/styles.css`: `--cat-top: 22.5%` (leaves steam & speech bubble headroom)
            let cat_top = avail.top() + avail.height() * 0.225;
            let base_cat_rect = Rect::from_center_size(
                Pos2::new(avail.center().x, cat_top + cat_size * 0.5),
                Vec2::splat(cat_size),
            );

            // Compute exact draw rect for the active pose SVG viewBox
            let draw_w = cat_size * frame.width_mult;
            let draw_h = if frame.aspect > 0.01 {
                draw_w / frame.aspect
            } else {
                draw_w
            };
            let draw_top = if frame.is_drag_stretch {
                cat_top
            } else if frame.is_stretch_pose {
                cat_top + (cat_size - draw_h) * 0.5
            } else {
                cat_top + frame.offset_y
            };
            let sprite_rect = Rect::from_min_size(
                Pos2::new(avail.center().x - draw_w * 0.5, draw_top),
                Vec2::new(draw_w, draw_h),
            );

            // Generous interactive hit zone covering the entire visible cat body + padding.
            // Allocated before non-overlapping controls so nothing steals cat events.
            let cat_hit_rect = base_cat_rect.union(sprite_rect).expand(14.0).intersect(avail);
            let cat_resp = ui.allocate_rect(cat_hit_rect, Sense::click_and_drag());

            let ppp = ctx.pixels_per_point().max(1.0);
            let outer_opt = ctx.input(|i| i.viewport().outer_rect);
            let pointer_down = ctx.input(|i| i.pointer.primary_down());
            let pointer_press_origin = ctx.input(|i| i.pointer.press_origin());
            let pointer_pos = ctx.input(|i| i.pointer.interact_pos().or(i.pointer.hover_pos()));

            // Deterministic reminder clock button rect (excluded from drag-start so clicking it never drags the cat)
            let rem_btn_rect = if state.settings.show_reminder_button_outside {
                Some(Rect::from_min_size(
                    Pos2::new(
                        base_cat_rect.center().x + cat_size * 0.28,
                        base_cat_rect.top() + cat_size * 0.04,
                    ),
                    Vec2::splat(24.0),
                ))
            } else {
                None
            };

            let on_rem_hover = rem_btn_rect
                .zip(pointer_pos)
                .map(|(r, p)| r.contains(p))
                .unwrap_or(false);
            let on_rem_press = rem_btn_rect
                .zip(pointer_press_origin)
                .map(|(r, p)| r.contains(p))
                .unwrap_or(false);

            // Clear visual cursor feedback so the user immediately sees the cat is interactive
            if self.dragging_cat {
                ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            } else if on_rem_hover {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            } else if cat_resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::Grab);
            }

            // When the global hook is active, trust its real button state over egui's
            // pointer state, which can lag or be swallowed during a WM compositor drag.
            let physical_primary_down = if input_hook_active {
                state.global_primary_down
            } else {
                pointer_down
            };
            if self.drag_release_guard {
                let guard_expired = state
                    .last_drag_ended_at
                    .map(|t| now.duration_since(t) > Duration::from_millis(120))
                    .unwrap_or(true);
                if (!pointer_down && !state.global_primary_down)
                    || (!state.global_primary_down && guard_expired)
                {
                    self.drag_release_guard = false;
                }
            }

            // ── Drag Threshold (> 4px) + StartDrag + OuterPosition fallback ──
            if !self.dragging_cat {
                if physical_primary_down
                    && !self.drag_release_guard
                    && state.stretch_started_at.is_none()
                    && !on_rem_press
                {
                    if let Some(origin) = pointer_press_origin {
                        if self.pending_drag.is_none() && cat_hit_rect.contains(origin) {
                            self.pending_drag = Some(PendingDrag {
                                press_local: origin,
                                press_global_phys: state.global_cursor_pos,
                                press_win_pos: outer_opt.map(|r| r.min),
                            });
                        }
                    }

                    let mut should_start_drag = cat_resp.drag_started()
                        && pointer_press_origin
                            .map(|o| cat_hit_rect.contains(o))
                            .unwrap_or(true);
                    if let Some(pending) = &self.pending_drag {
                        let moved_local = pointer_pos
                            .map(|p| (p - pending.press_local).length())
                            .unwrap_or(0.0);
                        let moved_global = match (pending.press_global_phys, state.global_cursor_pos)
                        {
                            (Some((sx, sy)), Some((gx, gy))) => {
                                ((gx - sx) as f32 / ppp).hypot((gy - sy) as f32 / ppp)
                            }
                            _ => 0.0,
                        };
                        if moved_local.max(moved_global) > DRAG_START_THRESHOLD_PX {
                            should_start_drag = true;
                        }
                    }

                    if should_start_drag {
                        let (press_local, press_global, press_win) = match self.pending_drag.take()
                        {
                            Some(p) => (p.press_local, p.press_global_phys, p.press_win_pos),
                            None => (
                                pointer_press_origin
                                    .or(pointer_pos)
                                    .unwrap_or(cat_hit_rect.center()),
                                state.global_cursor_pos,
                                outer_opt.map(|r| r.min),
                            ),
                        };
                        self.dragging_cat = true;
                        self.drag_elapsed = 0.0;
                        self.drag_stretch_vel = 0.0;
                        state.drag_jiggling = true;
                        self.drag_start_win_pos = press_win.or_else(|| outer_opt.map(|r| r.min));
                        self.drag_start_cursor_phys = press_global.or(state.global_cursor_pos);
                        self.drag_start_local = Some(press_local);
                        self.drag_saw_global_down = state.global_primary_down;
                        self.wm_drag_moved = false;
                        self.last_sent_outer_pos = None;
                        self.last_pet_cursor = None;
                        self.last_global_pet_phys = None;

                        // Stop purring immediately when picked up
                        state.purring = false;
                        state.purr_until = None;
                        self.purr_from_click = false;
                        audio.set_purring(false);
                        state.pose = CatPose::DragStretch;
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                } else {
                    self.pending_drag = None;
                }
            } else {
                if state.global_primary_down {
                    self.drag_saw_global_down = true;
                }

                // Detect whether the Linux WM accepted StartDrag by observing outer_rect delta
                if let (Some(start_win), Some(cur_outer)) = (self.drag_start_win_pos, outer_opt) {
                    if self.last_sent_outer_pos.is_none()
                        && (cur_outer.min - start_win).length() > 1.5
                    {
                        self.wm_drag_moved = true;
                    }
                }

                // Smooth OuterPosition fallback if compositor ignored StartDrag (common on Cinnamon/XWayland)
                if !self.wm_drag_moved && self.drag_elapsed > 0.055 {
                    let target_pos = match (
                        self.drag_start_win_pos,
                        self.drag_start_cursor_phys,
                        state.global_cursor_pos,
                    ) {
                        (Some(start_win), Some((sx, sy)), Some((gx, gy))) => {
                            let dx = (gx - sx) as f32 / ppp;
                            let dy = (gy - sy) as f32 / ppp;
                            if dx.abs() > 1.0 || dy.abs() > 1.0 {
                                Some(Pos2::new(start_win.x + dx, start_win.y + dy))
                            } else {
                                None
                            }
                        }
                        _ => match (outer_opt, pointer_pos, self.drag_start_local) {
                            (Some(cur_outer), Some(cur_local), Some(start_local)) => {
                                let delta = cur_local - start_local;
                                if delta.length() > 1.0 {
                                    Some(cur_outer.min + delta)
                                } else {
                                    None
                                }
                            }
                            _ => None,
                        },
                    };
                    if let Some(target) = target_pos {
                        let moved = self
                            .last_sent_outer_pos
                            .map(|prev| (target - prev).length() > 0.5)
                            .unwrap_or(true);
                        if moved {
                            self.last_sent_outer_pos = Some(target);
                            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(target));
                        }
                    }
                }

                let released = if state.global_primary_down {
                    false
                } else if self.drag_saw_global_down {
                    // When rdev sees the real hardware button state, trust it over synthetic
                    // X11 WM-grab LeaveNotify/ButtonRelease events emitted during StartDrag.
                    true
                } else if input_hook_active {
                    // Wait briefly for a delayed rdev press before considering an egui-only end.
                    self.drag_elapsed > 0.2 && (cat_resp.drag_stopped() || !pointer_down)
                } else {
                    cat_resp.drag_stopped() || (self.drag_elapsed > 0.12 && !pointer_down)
                };
                if released {
                    self.dragging_cat = false;
                    self.pending_drag = None;
                    self.drag_release_guard = true;
                    if pointer_down {
                        // Xfwm4/Cinnamon compositor drags can swallow the X11 button
                        // release, leaving egui stuck in `primary_down` forever.
                        reset_egui_pointer = true;
                    }
                    self.drag_elapsed = 0.0;
                    self.drag_saw_global_down = false;
                    self.wm_drag_moved = false;
                    let save_pos = self.last_sent_outer_pos.or_else(|| outer_opt.map(|r| r.min));
                    self.last_sent_outer_pos = None;
                    state.last_drag_ended_at = Some(now);
                    if let Some(pos) = save_pos {
                        state.settings.pet_position = Some(PetPosition { x: pos.x, y: pos.y });
                        state.save_settings();
                    }
                }
            }

            // ── Primary Click & Double-Click Reactions (only when not dragging) ──
            let post_drag_guard = state
                .last_drag_ended_at
                .map(|t| now.duration_since(t) < Duration::from_millis(350))
                .unwrap_or(false);
            if !self.dragging_cat
                && !on_rem_press
                && state.stretch_started_at.is_none()
                && !post_drag_guard
            {
                let vol = state.settings.task_complete_sound_volume;
                if cat_resp.double_clicked() {
                    state.purring = false;
                    state.purr_until = None;
                    self.purr_from_click = false;
                    audio.set_purring(false);
                    state.drag_stretch_t = 0.0;
                    state.drag_jiggling = false;
                    self.drag_stretch_vel = 0.0;
                    state.trigger_jump();
                    if vol > 0.0 {
                        audio.play_completion_meow(vol);
                    }
                    state.show_speech(
                        state.tr_click_meow(),
                        SpeechKind::Notice,
                        Some(Duration::from_millis(1800)),
                    );
                } else if cat_resp.clicked() {
                    state.press_until = None;
                    state.scroll_until = None;
                    state.hunting_until = None;
                    state.drag_stretch_t = 0.0;
                    state.drag_jiggling = false;
                    self.drag_stretch_vel = 0.0;
                    state.pose = CatPose::Idle;
                    state.purring = true;
                    self.purr_from_click = true;
                    state.purr_until = Some(now + Duration::from_millis(CLICK_PURR_DURATION_MS));
                    audio.set_purring(true);
                    if vol > 0.0 {
                        audio.play_completion_meow((vol * 0.65).clamp(0.05, 1.0));
                    }
                    state.show_speech(
                        state.tr_pet_purr(),
                        SpeechKind::Notice,
                        Some(Duration::from_millis(1600)),
                    );
                }
            }

            // ── Head/Body Petting & Stroking (works focused & unfocused) ──
            let global_cursor_fresh = state
                .last_global_move
                .map(|t| now.duration_since(t).as_secs_f32() < GLOBAL_CURSOR_STALE_SECS)
                .unwrap_or(false);

            let can_pet = !self.dragging_cat
                && self.pending_drag.is_none()
                && state.pose == CatPose::Idle;

            let in_pet_ellipse = |p: Pos2| {
                let nx = (p.x - base_cat_rect.left()) / base_cat_rect.width().max(1.0);
                let ny = (p.y - base_cat_rect.top()) / base_cat_rect.height().max(1.0);
                let dx = (nx - 0.50) / 0.48;
                let dy = (ny - 0.45) / 0.44;
                dx * dx + dy * dy <= 1.0
            };

            let global_local_pos = if input_hook_active && global_cursor_fresh {
                match (state.global_cursor_pos, outer_opt) {
                    (Some((gx, gy)), Some(win)) => Some(Pos2::new(
                        gx as f32 / ppp - win.min.x,
                        gy as f32 / ppp - win.min.y,
                    )),
                    _ => None,
                }
            } else {
                None
            };

            let local_pet_pos = if cat_resp.hovered() && !on_rem_hover {
                pointer_pos
            } else {
                None
            };

            let mut pet_moved = false;
            if can_pet {
                if let Some(p) = local_pet_pos.filter(|p| in_pet_ellipse(*p)) {
                    let prev_delta = self
                        .last_pet_cursor
                        .map(|prev| (p - prev).length())
                        .unwrap_or(0.0);
                    let egui_delta = ctx.input(|i| i.pointer.delta().length());
                    if prev_delta >= 0.2 || egui_delta >= 0.2 {
                        pet_moved = true;
                    }
                    self.last_pet_cursor = Some(p);
                } else {
                    self.last_pet_cursor = None;
                }

                if let (Some(_), Some(gphys)) = (
                    global_local_pos.filter(|p| in_pet_ellipse(*p)),
                    state.global_cursor_pos,
                ) {
                    let gdelta = self
                        .last_global_pet_phys
                        .map(|(px, py)| (gphys.0 - px).hypot(gphys.1 - py))
                        .unwrap_or(0.0);
                    if gdelta >= 0.5 {
                        pet_moved = true;
                    }
                    self.last_global_pet_phys = Some(gphys);
                } else {
                    self.last_global_pet_phys = None;
                }
            } else {
                self.last_pet_cursor = None;
                self.last_global_pet_phys = None;
            }

            if can_pet && pet_moved {
                if !state.purring {
                    state.purring = true;
                    audio.set_purring(true);
                }
                let next_until = now + Duration::from_millis(PURR_IDLE_TIMEOUT_MS);
                if !self.purr_from_click
                    || state.purr_until.map(|u| next_until > u).unwrap_or(true)
                {
                    state.purr_until = Some(next_until);
                }
            } else if state.purring && !can_pet {
                state.purring = false;
                state.purr_until = None;
                self.purr_from_click = false;
                audio.set_purring(false);
            } else if state.purring && !self.purr_from_click {
                // Short leave grace so gentle strokes don't flicker off when cursor grazes edge
                let grace = now + Duration::from_millis(PURR_LEAVE_GRACE_MS);
                match state.purr_until {
                    Some(cur) if cur > grace => {
                        state.purr_until = Some(grace);
                    }
                    None => {
                        state.purr_until = Some(grace);
                    }
                    _ => {}
                }
            }

            // Paint the crisp pixel cat sprite (nearest-neighbor, zero blur)
            ui.painter().image(
                tex_id,
                sprite_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );

            // Purring pixel hearts (`#purr-hearts`, exact heart.svg geometry)
            if state.purring && !self.dragging_cat && state.pose == CatPose::Idle {
                draw_purr_hearts(ui.painter(), heart_tex_id, base_cat_rect, time_sec);
            }

            // Typing heat steam bars (`#heat-steam`, visible when heat > 0.5 and not dragging/stretching)
            if state.current_heat > 0.5
                && !self.dragging_cat
                && state.pose != CatPose::StretchPose
                && state.pose != CatPose::DragStretch
            {
                draw_heat_steam(ui.painter(), base_cat_rect, state.current_heat, time_sec);
            }

            // Thinking dots (`#cat-thinking-dots`, hidden during press/scroll/drag/stretch)
            let show_thinking = state.agent_thinking
                && !self.dragging_cat
                && matches!(state.pose, CatPose::Idle | CatPose::Hunting | CatPose::JumpStart | CatPose::JumpIng);
            if show_thinking {
                draw_thinking_dots(ui.painter(), base_cat_rect, time_sec);
            }

            // Speech bubble / Pomodoro timer / Fixed message (exact CSS colors & triangle tail)
            let bubble_rect = draw_speech_bubble(ui, base_cat_rect, frame.bubble_jump_y, state);

            // Name badge (`#share-name-badge`: sharp borderless white pill below cat)
            if state.settings.show_cat_name
                && !state.editing_cat_name
                && !self.dragging_cat
                && state.pose != CatPose::StretchPose
            {
                let badge_y = base_cat_rect.bottom() + 4.0;
                let galley = ui.painter().layout_no_wrap(
                    state.settings.cat_name.clone(),
                    FontId::monospace(11.0),
                    Color32::from_rgb(23, 23, 23),
                );
                let bg = Rect::from_center_size(
                    Pos2::new(base_cat_rect.center().x, badge_y + galley.size().y * 0.5 + 4.0),
                    galley.size() + Vec2::new(16.0, 8.0),
                );
                ui.painter().rect_filled(bg, 0.0, Color32::WHITE);
                ui.painter()
                    .galley(bg.center() - galley.size() * 0.5, galley, Color32::from_rgb(23, 23, 23));
            }

            // Toast notification (hook install / recorder status)
            if let Some((msg, _)) = &state.toast_message {
                let toast_pos = Pos2::new(avail.center().x, avail.bottom() - 18.0);
                let galley = ui
                    .painter()
                    .layout_no_wrap(msg.clone(), FontId::monospace(10.0), Color32::WHITE);
                let bg = Rect::from_center_size(toast_pos, galley.size() + Vec2::new(14.0, 8.0));
                ui.painter().rect_filled(bg, 0.0, Color32::from_rgb(23, 23, 23));
                ui.painter()
                    .galley(bg.center() - galley.size() * 0.5, galley, Color32::WHITE);
            }

            // Reminder clock button (`#reminder-clock-button`: crisp 24x24 pixel clock icon)
            if let Some(btn_rect) = rem_btn_rect {
                let btn_resp = ui.allocate_rect(btn_rect, Sense::click());
                let fill = if btn_resp.hovered() {
                    Color32::from_rgb(242, 242, 242)
                } else {
                    Color32::WHITE
                };
                ui.painter().rect_filled(btn_rect, 0.0, fill);
                ui.painter()
                    .rect_stroke(btn_rect, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
                draw_pixel_clock_icon(ui.painter(), btn_rect.center());
                if btn_resp.clicked() {
                    state.reminder_panel_open = !state.reminder_panel_open;
                }
            }

            // Context menu on right-click (suppressed right after finishing a drag, matching JS 350ms guard)
            if !self.dragging_cat && !post_drag_guard {
                cat_resp.context_menu(|ui| {
                    self.build_context_menu(ctx, ui, state, event_tx, input_hook_active);
                });
            }

            // ── HiDPI-safe Dynamic Click-Through (Global Cursor + outer_rect) ──
            // Never relies on egui hover_pos() to exit passthrough.
            // Never sends MousePassthrough(true) unless explicitly enabled, rdev is actively
            // delivering live coordinates, AND outer_rect is known.
            let menu_or_dialog_open = state.editing_cat_name
                || state.editing_user_name
                || state.editing_fixed_message
                || state.reminder_panel_open
                || ctx.memory(|m| m.any_popup_open());

            let mut interactive = cat_hit_rect.expand(12.0);
            if let Some(br) = rem_btn_rect {
                interactive = interactive.union(br.expand(6.0));
            }
            if let Some(bub) = bubble_rect {
                interactive = interactive.union(bub.expand(8.0));
            }
            state.last_interactive_rect = Some(interactive);

            let want_passthrough = if state.settings.click_through_enabled
                && input_hook_active
                && state.global_mouse_moves >= 2
                && global_cursor_fresh
                && !self.dragging_cat
                && self.pending_drag.is_none()
                && !menu_or_dialog_open
            {
                match (state.global_cursor_pos, outer_opt) {
                    (Some((gx, gy)), Some(win)) => {
                        let screen_cursor = Pos2::new(gx as f32 / ppp, gy as f32 / ppp);
                        let screen_hit = interactive.translate(win.min.to_vec2());
                        !screen_hit.contains(screen_cursor)
                    }
                    _ => false, // Fail open so the cat is always clickable
                }
            } else {
                false
            };

            if want_passthrough != state.mouse_passthrough_active {
                state.mouse_passthrough_active = want_passthrough;
                ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(want_passthrough));
            }
        });

        // Inline editors & Reminder Panel
        self.show_inline_dialogs(ctx, state, audio);

        if reset_egui_pointer {
            ctx.input_mut(|i| {
                i.pointer = Default::default();
            });
        }
    }

    fn build_context_menu(
        &self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        state: &mut AppState,
        event_tx: &crossbeam_channel::Sender<AppEvent>,
        input_hook_active: bool,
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
                .checkbox(
                    &mut state.settings.show_reminder_button_outside,
                    "Show button outside",
                )
                .changed()
            {
                state.save_settings();
            }
        });
        ui.menu_button("Pomodoro", |ui| {
            let label = if state.pomodoro.running {
                "Pause"
            } else {
                "Start"
            };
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
                    if ui
                        .selectable_label(
                            state.settings.pomodoro_focus_min == min,
                            format!("{min} min"),
                        )
                        .clicked()
                    {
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
                    if ui
                        .selectable_label(
                            state.settings.pomodoro_rest_sec == min * 60,
                            format!("{min} min"),
                        )
                        .clicked()
                    {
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
                if ui
                    .selectable_label(state.settings.stretch_interval_min == min, text)
                    .clicked()
                {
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
        if ui
            .checkbox(&mut state.settings.show_cat_name, "Show Comnyang name")
            .changed()
        {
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
                ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
            } else if !input_hook_active {
                state.mouse_passthrough_active = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
                state.show_toast("Global mouse hook unavailable; keeping cat clickable.");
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
                    .selectable_label(
                        (state.settings.pet_size - sz).abs() < 1.0,
                        format!("{sz:.0} × {sz:.0}"),
                    )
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
                if ui
                    .selectable_label(state.settings.language == lang, label)
                    .clicked()
                {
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
        if ui.button("Hide Comnyang").clicked() {
            let _ = event_tx.send(AppEvent::ToggleCatVisibility);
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
                            state.settings.user_name =
                                state.user_name_draft.trim().chars().take(24).collect();
                            state.save_settings();
                            state.editing_user_name = false;
                            if !state.settings.user_name.is_empty() {
                                state.trigger_jump();
                                audio.play_completion_meow(
                                    state.settings.task_complete_sound_volume,
                                );
                                let greeting = format!("Hi, {}!", state.settings.user_name);
                                state.show_speech(
                                    greeting,
                                    SpeechKind::Notice,
                                    Some(Duration::from_millis(2200)),
                                );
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
                            state.settings.fixed_message =
                                state.fixed_message_draft.trim().chars().take(80).collect();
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
            let frame = egui::Frame::none()
                .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 250))
                .stroke(Stroke::new(2.0_f32, Color32::BLACK))
                .inner_margin(8.0);
            egui::Window::new("Reminders")
                .open(&mut open)
                .resizable(false)
                .frame(frame)
                .default_width(300.0)
                .show(ctx, |ui| {
                    ui.style_mut().visuals = egui::Visuals::light();
                    ui.horizontal(|ui| {
                        ui.label("HH:MM");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.new_rem_time).desired_width(54.0),
                        );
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
                                .desired_width(196.0),
                        );
                        if ui.button("Add").clicked() {
                            let days: Vec<u8> = self
                                .new_rem_days
                                .iter()
                                .enumerate()
                                .filter_map(|(i, &on)| if on { Some(i as u8) } else { None })
                                .collect();
                            let repeat = if self.new_rem_repeat_custom {
                                "custom"
                            } else {
                                "none"
                            };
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

/// Exact crisp pixel clock icon drawn inside `#reminder-clock-button` (`16×16` look).
fn draw_pixel_clock_icon(painter: &egui::Painter, center: Pos2) {
    let r = Rect::from_center_size(center, Vec2::splat(14.0));
    painter.rect_stroke(r, 0.0, Stroke::new(1.5_f32, Color32::BLACK));
    // Clock hands: vertical up + horizontal right
    painter.line_segment(
        [center, Pos2::new(center.x, center.y - 4.5)],
        Stroke::new(1.5_f32, Color32::BLACK),
    );
    painter.line_segment(
        [center, Pos2::new(center.x + 3.5, center.y)],
        Stroke::new(1.5_f32, Color32::BLACK),
    );
}

/// Exact `#purr-hearts` animation from `renderer/styles.css` lines 785–835 using `heart.svg`.
fn draw_purr_hearts(
    painter: &egui::Painter,
    heart_tex_id: egui::TextureId,
    cat_rect: Rect,
    time_sec: f64,
) {
    let specs: &[(f32, f32, f32, f64)] = &[
        (0.42, 0.18, 0.148, 0.0),
        (0.53, 0.16, 0.118, 0.24),
        (0.36, 0.23, 0.100, 0.48),
    ];
    for &(lx, ty, w_frac, delay) in specs {
        let raw = ((time_sec - delay).max(0.0) % 1.05) / 1.05;
        let t = (raw * 4.0).floor() as f32 / 4.0; // steps(4, end)
        let (alpha, dy, dx, scale) = if t < 0.18 {
            (0.65_f32, -7.0, 0.0, 0.78)
        } else if t < 0.62 {
            (1.0, -7.0 - (t - 0.18) / 0.44 * 15.0, (t - 0.18) / 0.44 * 5.0, 1.0)
        } else {
            let k = (t - 0.62) / 0.38;
            (1.0 - k, -22.0 - k * 12.0, 5.0 + k * 4.0, 0.9 - k * 0.25)
        };
        let hw = cat_rect.width() * w_frac * scale;
        let hh = hw * (6.0 / 8.0);
        let cx = cat_rect.left() + cat_rect.width() * lx + dx;
        let cy = cat_rect.top() - cat_rect.height() * 0.02 + cat_rect.height() * ty + dy;
        let r = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(hw, hh));
        painter.image(
            heart_tex_id,
            r,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::from_rgba_unmultiplied(255, 255, 255, (alpha.clamp(0.0, 1.0) * 255.0) as u8),
        );
    }
}

/// Exact `#heat-steam` rising red bars from `renderer/styles.css` lines 930–962.
fn draw_heat_steam(painter: &egui::Painter, cat_rect: Rect, heat: f32, time_sec: f64) {
    let steam_opacity = ((heat - 0.5) * 2.0).clamp(0.0, 1.0);
    let left_fracs = [0.32_f32, 0.47, 0.62, 0.39, 0.55];
    let delays = [0.0_f64, 0.4, 0.8, 1.2, 1.6];
    for i in 0..5 {
        let t = (((time_sec + delays[i]) % 2.0) / 2.0) as f32;
        let (dy_frac, scale_y, alpha) = if t < 0.4 {
            let k = t / 0.4;
            (-0.80 * k, 0.4 + 0.9 * k, 1.0)
        } else if t < 0.7 {
            let k = (t - 0.4) / 0.3;
            (-0.80 - 0.70 * k, 1.3 - 0.3 * k, 1.0 - 0.2 * k)
        } else {
            let k = (t - 0.7) / 0.3;
            (-1.50 - 0.70 * k, 1.0 - 0.5 * k, 0.8 * (1.0 - k))
        };
        let bw = (cat_rect.width() * 0.03).max(3.0);
        let bh = (cat_rect.height() * 0.08 * scale_y).max(3.0);
        let bx = cat_rect.left() - 5.0 + cat_rect.width() * left_fracs[i];
        let base_y = cat_rect.top() + 4.0;
        let top_y = base_y + bh * dy_frac - bh;
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(bx, top_y), Vec2::new(bw, bh)),
            0.0,
            Color32::from_rgba_unmultiplied(
                0xFF,
                0x45,
                0x38,
                (alpha * steam_opacity * 255.0).round().clamp(0.0, 255.0) as u8,
            ),
        );
    }
}

/// Exact `#cat-thinking-dots` from `renderer/styles.css` lines 579–608 (white box, 3× 5×5 dots).
fn draw_thinking_dots(painter: &egui::Painter, cat_rect: Rect, time_sec: f64) {
    let center = Pos2::new(
        cat_rect.center().x - cat_rect.width() * 0.39 - 19.0,
        cat_rect.top() + cat_rect.height() * 0.07 + 7.5,
    );
    let dots_rect = Rect::from_center_size(center, Vec2::new(35.0, 15.0));
    painter.rect_filled(dots_rect, 0.0, Color32::WHITE);
    for idx in 0..3 {
        let phase = (((time_sec - idx as f64 * 0.16).max(0.0) % 1.05) / 1.05) as f32;
        let (alpha, dy) = if phase < 0.25 {
            (0.25, 0.0)
        } else if phase < 0.75 {
            (1.0, -2.0)
        } else {
            (0.45, 0.0)
        };
        let p = Pos2::new(
            dots_rect.left() + 7.0 + idx as f32 * 8.0,
            dots_rect.center().y + dy,
        );
        painter.rect_filled(
            Rect::from_center_size(p, Vec2::splat(5.0)),
            0.0,
            Color32::from_rgba_unmultiplied(17, 17, 17, (alpha * 255.0) as u8),
        );
    }
}

/// Exact `#cat-speech-bubble` with black border & triangle pointer (`::before` + `::after`).
fn draw_speech_bubble(
    ui: &mut egui::Ui,
    cat_rect: Rect,
    bubble_jump_y: f32,
    state: &mut AppState,
) -> Option<Rect> {
    let (text, bg, fg, show_pomo_controls, opacity) = if let Some(b) = &state.speech {
        let (bg, fg) = match b.kind {
            SpeechKind::Complete => (Color32::from_rgb(0x23, 0xA3, 0x5B), Color32::WHITE),
            SpeechKind::Reminder | SpeechKind::Focus => {
                (Color32::from_rgb(0xE3, 0x3B, 0x3B), Color32::WHITE)
            }
            SpeechKind::Break => (Color32::WHITE, Color32::from_rgb(0x0D, 0x3D, 0x22)),
            _ => (Color32::WHITE, Color32::from_rgb(17, 17, 17)),
        };
        (b.text.clone(), bg, fg, false, 1.0_f32)
    } else if state.pomodoro.visible {
        let m = state.pomodoro.remaining_sec / 60;
        let s = state.pomodoro.remaining_sec % 60;
        let bg = match state.pomodoro.mode {
            PomodoroMode::Focus => Color32::from_rgb(0xE3, 0x3B, 0x3B),
            PomodoroMode::Rest => Color32::from_rgb(0x23, 0xA3, 0x5B),
        };
        let op = if state.pomodoro.running { 1.0 } else { 0.68 };
        (format!("{m:02}:{s:02}"), bg, Color32::WHITE, true, op)
    } else if !state.settings.fixed_message.is_empty() {
        (
            state.settings.fixed_message.clone(),
            Color32::WHITE,
            Color32::from_rgb(17, 17, 17),
            false,
            1.0,
        )
    } else {
        return None;
    };

    let bg_c = Color32::from_rgba_unmultiplied(bg.r(), bg.g(), bg.b(), (opacity * 255.0) as u8);
    let fg_c = Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), (opacity * 255.0) as u8);
    let border_c = Color32::from_rgba_unmultiplied(0, 0, 0, (opacity * 255.0) as u8);

    let extra_w = if show_pomo_controls { 46.0 } else { 0.0 };
    let galley = ui
        .painter()
        .layout_no_wrap(text, FontId::monospace(13.0), fg_c);
    let pad_x = if show_pomo_controls { 9.0 } else { 8.0 };
    let bubble_size = Vec2::new(galley.size().x + pad_x * 2.0 + extra_w, galley.size().y + 11.0);
    let bottom_y = cat_rect.top() - 4.0 + bubble_jump_y;
    let bubble_rect = Rect::from_center_size(
        Pos2::new(cat_rect.center().x, bottom_y - bubble_size.y * 0.5),
        bubble_size,
    );

    // Bubble body + crisp 1px black border
    ui.painter().rect_filled(bubble_rect, 0.0, bg_c);
    ui.painter()
        .rect_stroke(bubble_rect, 0.0, Stroke::new(1.0_f32, border_c));

    // Exact CSS triangle tail pointer (`::before` 9×7 black, `::after` 7×5 filled)
    let cx = bubble_rect.center().x;
    let by = bubble_rect.bottom();
    ui.painter().add(Shape::convex_polygon(
        vec![
            Pos2::new(cx - 4.5, by - 0.5),
            Pos2::new(cx + 4.5, by - 0.5),
            Pos2::new(cx, by + 6.5),
        ],
        border_c,
        Stroke::NONE,
    ));
    ui.painter().add(Shape::convex_polygon(
        vec![
            Pos2::new(cx - 3.5, by - 1.0),
            Pos2::new(cx + 3.5, by - 1.0),
            Pos2::new(cx, by + 4.5),
        ],
        bg_c,
        Stroke::NONE,
    ));

    ui.painter().galley(
        Pos2::new(
            bubble_rect.left() + pad_x,
            bubble_rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        fg_c,
    );

    if show_pomo_controls {
        let btn_y = bubble_rect.center().y;
        let pause_rect = Rect::from_center_size(
            Pos2::new(bubble_rect.right() - 31.0, btn_y),
            Vec2::splat(18.0),
        );
        let reset_rect = Rect::from_center_size(
            Pos2::new(bubble_rect.right() - 11.0, btn_y),
            Vec2::splat(18.0),
        );
        let p_resp = ui.allocate_rect(pause_rect, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let r_resp = ui.allocate_rect(reset_rect, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        ui.painter().rect_filled(pause_rect, 0.0, Color32::WHITE);
        ui.painter()
            .rect_stroke(pause_rect, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
        ui.painter().rect_filled(reset_rect, 0.0, Color32::WHITE);
        ui.painter()
            .rect_stroke(reset_rect, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
        ui.painter().text(
            pause_rect.center(),
            Align2::CENTER_CENTER,
            if state.pomodoro.running { "||" } else { "▶" },
            FontId::monospace(9.0),
            Color32::BLACK,
        );
        ui.painter().text(
            reset_rect.center(),
            Align2::CENTER_CENTER,
            "×",
            FontId::monospace(11.0),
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

    Some(bubble_rect)
}
