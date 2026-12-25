//! 1:1 native port of `editor/index.html` + `editor/editor.js` + `editor/editor.css`.
//! Exact `#1E1E1E` dark theme, centered anatomical 9-part canvas grid (`CELL_PX = 10`),
//! right sidebar (`228px`) with real PNG preset thumbnails, current preset card,
//! paint/erase tools, brush sizes (1, 2, 3, 5), 20 swatches + custom color pickers,
//! odd-eye toggle, dirty-state Save/Discard/New Preset actions, and JSON import/export.

use std::collections::HashMap;

use eframe::egui::{
    self, Color32, ColorImage, Pos2, Rect, RichText, Rounding, Sense, Stroke, TextureHandle,
    TextureOptions, Vec2,
};

use crate::presets::{
    all_presets, brightness, delete_custom_preset, export_custom_presets,
    import_custom_presets_from_file, load_custom_presets, parse_hex_rgb, rename_custom_preset,
    rgb_to_hex, save_active_pattern, spot_map, upsert_custom_preset, PartKind, PatternPreset,
    PresetSource, DEFAULT_BASE_COLOR, DEFAULT_EYE_BG_COLOR, DEFAULT_EYE_COLOR, SWATCH_COLORS,
};
use crate::state::AppState;

const BG_DARK: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x1E);
const SIDEBAR_BORDER: Color32 = Color32::from_rgb(0x33, 0x33, 0x33);
const CARD_BG: Color32 = Color32::from_rgb(0x2A, 0x2A, 0x2A);
const CARD_BG_ACTIVE: Color32 = Color32::from_rgb(0x44, 0x44, 0x44);
const CARD_BORDER: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x3A);
const CARD_BORDER_ACTIVE: Color32 = Color32::from_rgb(0x66, 0x66, 0x66);
const BTN_BG: Color32 = Color32::from_rgb(0x2D, 0x2D, 0x2D);
const BTN_BORDER: Color32 = Color32::from_rgb(0x55, 0x55, 0x55);
const TEXT_MAIN: Color32 = Color32::from_rgb(0xE8, 0xE8, 0xE8);
const TEXT_LABEL: Color32 = Color32::from_rgb(0xAA, 0xAA, 0xAA);
const TEXT_HEADING: Color32 = Color32::from_rgb(0x88, 0x88, 0x88);
const STATUS_OK: Color32 = Color32::from_rgb(0x9B, 0xD3, 0x8F);
const DANGER_BG: Color32 = Color32::from_rgb(0x4A, 0x20, 0x20);
const DANGER_BORDER: Color32 = Color32::from_rgb(0x6B, 0x3D, 0x3D);
const DANGER_TEXT: Color32 = Color32::from_rgb(0xFF, 0xB5, 0xB5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToolMode {
    Paint,
    Erase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PanelMode {
    Edit,
    Presets,
}

pub struct EditorWindowUi {
    tool: ToolMode,
    panel: PanelMode,
    brush_size: i32,
    active_color: String,
    custom_preset_name: String,
    show_save_form: bool,
    rename_target: Option<String>,
    rename_draft: String,
    status_message: String,
    cached_presets: Vec<PatternPreset>,
    presets_dirty: bool,
    thumb_textures: HashMap<String, TextureHandle>,
}

impl Default for EditorWindowUi {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorWindowUi {
    pub fn new() -> Self {
        Self {
            tool: ToolMode::Paint,
            panel: PanelMode::Edit,
            brush_size: 1,
            active_color: SWATCH_COLORS[0].to_string(),
            custom_preset_name: String::new(),
            show_save_form: false,
            rename_target: None,
            rename_draft: String::new(),
            status_message: String::new(),
            cached_presets: Vec::new(),
            presets_dirty: true,
            thumb_textures: HashMap::new(),
        }
    }

    fn ensure_thumb_textures(&mut self, ctx: &egui::Context) {
        for preset in &self.cached_presets {
            if self.thumb_textures.contains_key(&preset.id) {
                continue;
            }
            if let Some(bytes) = preset.thumbnail_png {
                if let Ok(img) = image::load_from_memory(bytes) {
                    let rgba = img.into_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let color_img = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                    let tex = ctx.load_texture(
                        format!("imew-preset-thumb-{}", preset.id),
                        color_img,
                        TextureOptions::NEAREST,
                    );
                    self.thumb_textures.insert(preset.id.clone(), tex);
                }
            }
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, state: &mut AppState) {
        if self.presets_dirty {
            self.cached_presets = all_presets(&state.data_dir);
            self.presets_dirty = false;
        }
        self.ensure_thumb_textures(ctx);

        // Apply exact `editor.css` dark theme visuals to this viewport
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG_DARK;
        visuals.window_fill = BG_DARK;
        visuals.override_text_color = Some(TEXT_MAIN);
        visuals.widgets.inactive.bg_fill = CARD_BG;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, CARD_BORDER);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x33, 0x33, 0x33);
        visuals.widgets.active.bg_fill = CARD_BG_ACTIVE;
        ctx.set_visuals(visuals);

        let mut changed = false;

        let sidebar_frame = egui::Frame::none()
            .fill(BG_DARK)
            .inner_margin(16.0)
            .stroke(Stroke::new(1.0_f32, SIDEBAR_BORDER));
        egui::SidePanel::right("editor_controls")
            .exact_width(248.0)
            .resizable(false)
            .frame(sidebar_frame)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| match self.panel {
                    PanelMode::Edit => {
                        changed |= self.show_edit_panel(ui, state);
                    }
                    PanelMode::Presets => {
                        changed |= self.show_presets_panel(ui, state);
                    }
                });
            });

        let main_frame = egui::Frame::none().fill(BG_DARK).inner_margin(18.0);
        egui::CentralPanel::default()
            .frame(main_frame)
            .show(ctx, |ui| {
                egui::ScrollArea::both().show(ui, |ui| {
                    // Exact anatomical layout from `editor/editor.css` lines 32–45:
                    //   Row 0:   .     earL   earR    .
                    //   Row 1:   .       head         .
                    //   Row 2: legFl     body       legFr
                    //   Row 3:   .    legRl  legRr   tail
                    let cell = 10.0_f32;
                    ui.vertical_centered(|ui| {
                        ui.add_space(6.0);
                        // Row 0: ears centered
                        ui.horizontal(|ui| {
                            let row_w = part_card_w(PartKind::EarL, cell)
                                + 16.0
                                + part_card_w(PartKind::EarR, cell);
                            let pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                            ui.add_space(pad);
                            changed |= self.draw_part_card(ui, state, PartKind::EarL, cell, 6.0);
                            ui.add_space(16.0);
                            changed |= self.draw_part_card(ui, state, PartKind::EarR, cell, 6.0);
                        });
                        ui.add_space(10.0);

                        // Row 1: head centered
                        ui.horizontal(|ui| {
                            let row_w = part_card_w(PartKind::Head, cell);
                            let pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                            ui.add_space(pad);
                            changed |= self.draw_part_card(ui, state, PartKind::Head, cell, 7.0);
                        });
                        ui.add_space(10.0);

                        // Row 2: legFl | body | legFr centered
                        ui.horizontal(|ui| {
                            let row_w = part_card_w(PartKind::LegFl, cell)
                                + 12.0
                                + part_card_w(PartKind::Body, cell)
                                + 12.0
                                + part_card_w(PartKind::LegFr, cell);
                            let pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                            ui.add_space(pad);
                            changed |= self.draw_part_card(ui, state, PartKind::LegFl, cell, 7.0);
                            ui.add_space(12.0);
                            changed |= self.draw_part_card(ui, state, PartKind::Body, cell, 7.0);
                            ui.add_space(12.0);
                            changed |= self.draw_part_card(ui, state, PartKind::LegFr, cell, 7.0);
                        });
                        ui.add_space(10.0);

                        // Row 3: legRl | legRr | tail centered
                        ui.horizontal(|ui| {
                            let row_w = part_card_w(PartKind::LegRl, cell)
                                + 12.0
                                + part_card_w(PartKind::LegRr, cell)
                                + 16.0
                                + part_card_w(PartKind::Tail, cell);
                            let pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                            ui.add_space(pad);
                            changed |= self.draw_part_card(ui, state, PartKind::LegRl, cell, 7.0);
                            ui.add_space(12.0);
                            changed |= self.draw_part_card(ui, state, PartKind::LegRr, cell, 7.0);
                            ui.add_space(16.0);
                            changed |= self.draw_part_card(ui, state, PartKind::Tail, cell, 6.0);
                        });
                    });
                });
            });

        if changed {
            let _ = save_active_pattern(&state.data_dir, &state.pattern);
        }
    }

    fn show_edit_panel(&mut self, ui: &mut egui::Ui, state: &mut AppState) -> bool {
        let mut changed = false;
        let lang = state.settings.language;

        section_heading(ui, "PRESET");
        // Current preset row: thumbnail card + square "Change" button (`editor.css` lines 213–236)
        let active_preset = state
            .pattern
            .selected_preset_id
            .as_ref()
            .and_then(|id| self.cached_presets.iter().find(|p| &p.id == id))
            .cloned();

        ui.horizontal(|ui| {
            let card_w = (ui.available_width() - 64.0).max(96.0);
            let card_h = 56.0;
            let (card_rect, card_resp) =
                ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
            ui.painter()
                .rect_filled(card_rect, Rounding::same(5.0), CARD_BG);
            ui.painter().rect_stroke(
                card_rect,
                Rounding::same(5.0),
                Stroke::new(1.0_f32, CARD_BORDER),
            );
            let thumb_rect = Rect::from_min_size(
                Pos2::new(card_rect.left() + 6.0, card_rect.top() + 6.0),
                Vec2::splat(44.0),
            );
            if let Some(ref p) = active_preset {
                self.paint_preset_thumb(ui.painter(), thumb_rect, p);
                ui.painter().text(
                    Pos2::new(thumb_rect.right() + 8.0, card_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    p.label(lang),
                    egui::FontId::proportional(11.5),
                    TEXT_MAIN,
                );
            } else {
                ui.painter()
                    .rect_filled(thumb_rect, Rounding::same(3.0), Color32::WHITE);
                ui.painter().text(
                    Pos2::new(thumb_rect.right() + 8.0, card_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    "Custom",
                    egui::FontId::proportional(11.5),
                    TEXT_MAIN,
                );
            }
            if card_resp.clicked() {
                self.panel = PanelMode::Presets;
            }

            let btn = egui::Button::new(RichText::new("Change").size(11.0).strong().color(TEXT_MAIN))
                .fill(BTN_BG)
                .stroke(Stroke::new(1.0_f32, BTN_BORDER))
                .rounding(Rounding::same(5.0))
                .min_size(Vec2::new(56.0, 56.0));
            if ui.add(btn).clicked() {
                self.panel = PanelMode::Presets;
            }
        });

        ui.add_space(14.0);
        section_heading(ui, "BASE BODY COLOR");
        changed |= color_hex_row(ui, &mut state.pattern.base_color, Some(DEFAULT_BASE_COLOR));

        ui.add_space(12.0);
        section_heading(ui, "EYE BACKGROUND");
        changed |= color_hex_row(ui, &mut state.pattern.eye_bg_color, Some(DEFAULT_EYE_BG_COLOR));

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("EYE COLOR").size(10.5).strong().color(TEXT_HEADING));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.checkbox(&mut state.pattern.odd_eye, RichText::new("Odd eyes").size(10.5).color(TEXT_HEADING)).changed() {
                    changed = true;
                }
            });
        });
        ui.add_space(4.0);
        if state.pattern.odd_eye {
            ui.horizontal(|ui| {
                ui.add_sized([38.0, 22.0], egui::Label::new(RichText::new("Left").size(11.0).color(TEXT_LABEL)));
                changed |= color_hex_row(ui, &mut state.pattern.eye_color_left, Some(DEFAULT_EYE_COLOR));
            });
            ui.horizontal(|ui| {
                ui.add_sized([38.0, 22.0], egui::Label::new(RichText::new("Right").size(11.0).color(TEXT_LABEL)));
                changed |= color_hex_row(ui, &mut state.pattern.eye_color_right, Some(DEFAULT_EYE_COLOR));
            });
        } else {
            changed |= color_hex_row(ui, &mut state.pattern.eye_color, Some(DEFAULT_EYE_COLOR));
        }

        ui.add_space(14.0);
        section_heading(ui, "TOOLS");
        ui.horizontal(|ui| {
            let half = (ui.available_width() - 6.0) * 0.5;
            if editor_toggle_btn(ui, "Paint", self.tool == ToolMode::Paint, Vec2::new(half, 32.0)) {
                self.tool = ToolMode::Paint;
            }
            if editor_toggle_btn(ui, "Eraser", self.tool == ToolMode::Erase, Vec2::new(half, 32.0)) {
                self.tool = ToolMode::Erase;
            }
        });

        ui.add_space(12.0);
        section_heading(ui, "BRUSH");
        ui.horizontal(|ui| {
            let bw = (ui.available_width() - 18.0) / 4.0;
            for size in [1, 2, 3, 5] {
                if editor_toggle_btn(ui, &size.to_string(), self.brush_size == size, Vec2::new(bw, 30.0)) {
                    self.brush_size = size;
                }
            }
        });

        if self.tool == ToolMode::Paint {
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("SPOT COLOR").size(10.5).strong().color(TEXT_HEADING));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut rgb = parse_hex_rgb(&self.active_color);
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        self.active_color = rgb_to_hex(rgb);
                    }
                    ui.label(RichText::new("Custom").size(11.0).color(TEXT_LABEL));
                });
            });
            ui.add_space(6.0);
            let gap = 6.0;
            let sw = ((ui.available_width() - gap * 4.0) / 5.0).max(24.0);
            egui::Grid::new("swatch_grid")
                .spacing([gap, gap])
                .show(ui, |ui| {
                    for (i, hex) in SWATCH_COLORS.iter().enumerate() {
                        let rgb = parse_hex_rgb(hex);
                        let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                        let selected = self.active_color.eq_ignore_ascii_case(hex);
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(sw, 30.0), Sense::click());
                        ui.painter()
                            .rect_filled(rect, Rounding::same(4.0), col);
                        ui.painter().rect_stroke(
                            rect,
                            Rounding::same(4.0),
                            Stroke::new(
                                if selected { 2.0_f32 } else { 1.0_f32 },
                                if selected {
                                    Color32::WHITE
                                } else {
                                    BTN_BORDER
                                },
                            ),
                        );
                        if resp.clicked() {
                            self.active_color = (*hex).to_string();
                            self.tool = ToolMode::Paint;
                        }
                        if (i + 1) % 5 == 0 {
                            ui.end_row();
                        }
                    }
                });
        }

        // Sticky-style preset actions when modified
        let has_changes = active_preset
            .as_ref()
            .map(|p| p.pattern.normalized_signature() != state.pattern.normalized_signature())
            .unwrap_or(false);

        if has_changes || self.show_save_form {
            ui.add_space(16.0);
            ui.separator();
            ui.add_space(8.0);
        }

        if self.show_save_form {
            ui.add(
                egui::TextEdit::singleline(&mut self.custom_preset_name)
                    .hint_text("Preset name")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let half = (ui.available_width() - 6.0) * 0.5;
                if styled_btn(ui, "Save", BTN_BG, BTN_BORDER, TEXT_MAIN, Vec2::new(half, 32.0))
                    && !self.custom_preset_name.trim().is_empty()
                {
                    if let Ok(saved) = upsert_custom_preset(
                        &state.data_dir,
                        None,
                        &self.custom_preset_name,
                        state.pattern.clone(),
                    ) {
                        state.pattern.selected_preset_id = Some(saved.id);
                        self.custom_preset_name.clear();
                        self.show_save_form = false;
                        self.presets_dirty = true;
                        changed = true;
                    }
                }
                if styled_btn(ui, "Cancel", BTN_BG, BTN_BORDER, TEXT_MAIN, Vec2::new(half, 32.0)) {
                    self.show_save_form = false;
                }
            });
        } else if has_changes {
            if let Some(ref preset) = active_preset {
                if matches!(preset.source, PresetSource::Custom) {
                    if styled_btn(
                        ui,
                        "Save Changes",
                        BTN_BG,
                        BTN_BORDER,
                        TEXT_MAIN,
                        Vec2::new(ui.available_width(), 32.0),
                    ) {
                        let id = preset.id.clone();
                        let name = preset.label_en.clone();
                        let _ = upsert_custom_preset(&state.data_dir, Some(&id), &name, state.pattern.clone());
                        self.presets_dirty = true;
                    }
                    ui.add_space(6.0);
                }
                let half = (ui.available_width() - 6.0) * 0.5;
                ui.horizontal(|ui| {
                    if styled_btn(ui, "Discard", DANGER_BG, DANGER_BORDER, DANGER_TEXT, Vec2::new(half, 32.0)) {
                        state.pattern = preset.pattern.clone();
                        changed = true;
                    }
                    if styled_btn(ui, "New Preset", BTN_BG, BTN_BORDER, TEXT_MAIN, Vec2::new(half, 32.0)) {
                        self.show_save_form = true;
                    }
                });
            }
        }

        changed
    }

    fn show_presets_panel(&mut self, ui: &mut egui::Ui, state: &mut AppState) -> bool {
        let mut changed = false;
        let lang = state.settings.language;

        ui.horizontal(|ui| {
            ui.label(RichText::new("Presets").size(18.0).strong().color(TEXT_MAIN));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if styled_btn(ui, "Back", BTN_BG, BTN_BORDER, TEXT_MAIN, Vec2::new(56.0, 30.0)) {
                    self.panel = PanelMode::Edit;
                }
            });
        });

        if !self.status_message.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new(&self.status_message).size(10.5).color(STATUS_OK));
        }

        ui.add_space(10.0);
        section_heading(ui, "DEFAULT PRESETS");

        let presets = self.cached_presets.clone();
        for p in presets
            .iter()
            .filter(|p| matches!(p.source, PresetSource::Builtin))
        {
            let active = state.pattern.selected_preset_id.as_deref() == Some(p.id.as_str());
            if self.draw_preset_row(ui, p, lang, active) {
                state.pattern = p.pattern.clone();
                state.pattern.selected_preset_id = Some(p.id.clone());
                changed = true;
            }
            ui.add_space(6.0);
        }

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("MY PRESETS").size(10.5).strong().color(TEXT_LABEL));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if styled_btn(ui, "Export", CARD_BG, CARD_BORDER, TEXT_MAIN, Vec2::new(48.0, 22.0)) {
                    let all = load_custom_presets(&state.data_dir);
                    if !all.is_empty() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("comnyang-custom-presets.json")
                            .save_file()
                        {
                            if export_custom_presets(&path, &all).is_ok() {
                                self.status_message = format!("Exported {} preset(s).", all.len());
                            }
                        }
                    }
                }
                if styled_btn(ui, "Import", CARD_BG, CARD_BORDER, TEXT_MAIN, Vec2::new(48.0, 22.0)) {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .pick_file()
                    {
                        match import_custom_presets_from_file(&state.data_dir, &path) {
                            Ok(imported) => {
                                self.status_message =
                                    format!("Imported {} preset(s).", imported.len());
                                self.presets_dirty = true;
                            }
                            Err(_) => {
                                self.status_message =
                                    "Could not import custom presets.".to_string();
                            }
                        }
                    }
                }
            });
        });
        ui.add_space(6.0);

        let customs: Vec<_> = presets
            .iter()
            .filter(|p| matches!(p.source, PresetSource::Custom))
            .collect();
        if customs.is_empty() {
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
            ui.painter()
                .rect_stroke(rect, Rounding::same(5.0), Stroke::new(1.0_f32, CARD_BORDER));
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "No custom presets yet.",
                egui::FontId::proportional(11.0),
                TEXT_HEADING,
            );
        } else {
            for p in customs {
                let active = state.pattern.selected_preset_id.as_deref() == Some(p.id.as_str());
                if self.draw_preset_row(ui, p, lang, active) {
                    state.pattern = p.pattern.clone();
                    state.pattern.selected_preset_id = Some(p.id.clone());
                    changed = true;
                }
                ui.horizontal(|ui| {
                    if ui.small_button("Rename").clicked() {
                        self.rename_target = Some(p.id.clone());
                        self.rename_draft = p.label_en.clone();
                    }
                    if ui
                        .small_button(RichText::new("Delete").color(DANGER_TEXT))
                        .clicked()
                    {
                        let _ = delete_custom_preset(&state.data_dir, &p.id);
                        self.presets_dirty = true;
                    }
                });
                if self.rename_target.as_deref() == Some(p.id.as_str()) {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.rename_draft)
                                .desired_width(110.0),
                        );
                        if ui.small_button("Save").clicked() {
                            let _ = rename_custom_preset(&state.data_dir, &p.id, &self.rename_draft);
                            self.rename_target = None;
                            self.presets_dirty = true;
                        }
                        if ui.small_button("Cancel").clicked() {
                            self.rename_target = None;
                        }
                    });
                }
                ui.add_space(6.0);
            }
        }

        changed
    }

    fn draw_preset_row(
        &self,
        ui: &mut egui::Ui,
        preset: &PatternPreset,
        lang: crate::state::Language,
        active: bool,
    ) -> bool {
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::click());
        let bg = if resp.hovered() {
            Color32::from_rgb(0x33, 0x33, 0x33)
        } else {
            CARD_BG
        };
        let border = if active { Color32::WHITE } else { CARD_BORDER };
        ui.painter().rect_filled(rect, Rounding::same(5.0), bg);
        ui.painter().rect_stroke(
            rect,
            Rounding::same(5.0),
            Stroke::new(if active { 1.5_f32 } else { 1.0_f32 }, border),
        );
        let thumb_rect = Rect::from_min_size(
            Pos2::new(rect.left() + 6.0, rect.top() + 6.0),
            Vec2::splat(40.0),
        );
        self.paint_preset_thumb(ui.painter(), thumb_rect, preset);
        ui.painter().text(
            Pos2::new(thumb_rect.right() + 9.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            preset.label(lang),
            egui::FontId::proportional(11.5),
            if active { Color32::WHITE } else { Color32::from_rgb(0xCC, 0xCC, 0xCC) },
        );
        resp.clicked()
    }

    fn paint_preset_thumb(&self, painter: &egui::Painter, rect: Rect, preset: &PatternPreset) {
        if let Some(tex) = self.thumb_textures.get(&preset.id) {
            painter.image(
                tex.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            return;
        }
        // Fallback miniature swatch preview for custom presets without bundled PNG
        painter.rect_filled(rect, Rounding::same(3.0), Color32::WHITE);
        let [r, g, b] = parse_hex_rgb(&preset.pattern.base_color);
        let base = Color32::from_rgb(r, g, b);
        let head = Rect::from_center_size(rect.center() + Vec2::new(0.0, 2.0), Vec2::new(24.0, 18.0));
        painter.rect_filled(head, Rounding::same(2.0), base);
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(head.left() + 2.0, head.top() - 6.0), Vec2::new(6.0, 7.0)),
            Rounding::ZERO,
            base,
        );
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(head.right() - 8.0, head.top() - 6.0), Vec2::new(6.0, 7.0)),
            Rounding::ZERO,
            base,
        );
    }

    fn draw_part_card(
        &mut self,
        ui: &mut egui::Ui,
        state: &mut AppState,
        part: PartKind,
        cell_px: f32,
        pad: f32,
    ) -> bool {
        let mut changed = false;
        let (cw, ch) = part.cells();
        let is_dark = brightness(&state.pattern.base_color) < 0.5;
        let canvas_bg = if is_dark {
            Color32::from_rgb(0xF0, 0xF0, 0xF0)
        } else {
            Color32::from_rgb(0x1A, 0x1A, 0x1A)
        };
        let grid_col = if is_dark {
            Color32::from_rgb(0xBB, 0xBB, 0xBB)
        } else {
            Color32::from_rgb(0x44, 0x44, 0x44)
        };
        let base_rgb = parse_hex_rgb(&state.pattern.base_color);
        let base_col = Color32::from_rgb(base_rgb[0], base_rgb[1], base_rgb[2]);

        ui.vertical(|ui| {
            ui.label(
                RichText::new(part.label(state.settings.language))
                    .size(12.0)
                    .strong()
                    .color(TEXT_LABEL),
            );
            ui.add_space(4.0);
            let inner_size = Vec2::new(cw as f32 * cell_px, ch as f32 * cell_px);
            let outer_size = inner_size + Vec2::splat(pad * 2.0);
            let (outer_rect, _) = ui.allocate_exact_size(outer_size, Sense::hover());
            let rect = Rect::from_min_size(outer_rect.min + Vec2::splat(pad), inner_size);
            let resp = ui.interact(rect, ui.id().with(part), Sense::click_and_drag());

            let painter = ui.painter();
            painter.rect_filled(outer_rect, Rounding::same(6.0), canvas_bg);
            painter.rect_stroke(
                outer_rect,
                Rounding::same(6.0),
                Stroke::new(1.0_f32, CARD_BORDER),
            );

            {
                let spots = spot_map(state.pattern.spots(part));
                for y in 0..ch {
                    for x in 0..cw {
                        let cell_rect = Rect::from_min_size(
                            Pos2::new(
                                rect.left() + x as f32 * cell_px,
                                rect.top() + y as f32 * cell_px,
                            ),
                            Vec2::splat(cell_px),
                        );
                        if part.in_silhouette(x, y) {
                            let fill = if let Some(hex) = spots.get(&(x, y)) {
                                let rgb = parse_hex_rgb(hex);
                                Color32::from_rgb(rgb[0], rgb[1], rgb[2])
                            } else {
                                base_col
                            };
                            painter.rect_filled(cell_rect, Rounding::ZERO, fill);
                        }
                        painter.rect_stroke(
                            cell_rect,
                            Rounding::ZERO,
                            Stroke::new(0.5_f32, grid_col),
                        );
                    }
                }
            }

            if (resp.clicked() || resp.dragged()) && rect.is_positive() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let cx = ((pos.x - rect.left()) / cell_px).floor() as i32;
                    let cy = ((pos.y - rect.top()) / cell_px).floor() as i32;
                    let r_before = (self.brush_size - 1) / 2;
                    for yy in (cy - r_before)..(cy - r_before + self.brush_size) {
                        for xx in (cx - r_before)..(cx - r_before + self.brush_size) {
                            if !part.in_silhouette(xx, yy) {
                                continue;
                            }
                            let color_opt = match self.tool {
                                ToolMode::Paint => Some(self.active_color.as_str()),
                                ToolMode::Erase => None,
                            };
                            state.pattern.set_spot(part, xx, yy, color_opt);
                            changed = true;
                        }
                    }
                }
            }
        });

        changed
    }
}

fn part_card_w(part: PartKind, cell_px: f32) -> f32 {
    let pad = match part {
        PartKind::EarL | PartKind::EarR | PartKind::Tail => 6.0,
        _ => 7.0,
    };
    part.cells().0 as f32 * cell_px + pad * 2.0
}

fn section_heading(ui: &mut egui::Ui, label: &str) {
    ui.label(RichText::new(label).size(10.5).strong().color(TEXT_HEADING));
    ui.add_space(6.0);
}

fn editor_toggle_btn(ui: &mut egui::Ui, label: &str, active: bool, size: Vec2) -> bool {
    let fill = if active { CARD_BG_ACTIVE } else { CARD_BG };
    let border = if active {
        CARD_BORDER_ACTIVE
    } else {
        CARD_BORDER
    };
    let text = if active {
        Color32::WHITE
    } else {
        Color32::from_rgb(0xCC, 0xCC, 0xCC)
    };
    styled_btn(ui, label, fill, border, text, size)
}

fn styled_btn(
    ui: &mut egui::Ui,
    label: &str,
    fill: Color32,
    border: Color32,
    text: Color32,
    size: Vec2,
) -> bool {
    let btn = egui::Button::new(RichText::new(label).size(11.5).strong().color(text))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .rounding(Rounding::same(4.0))
        .min_size(size);
    ui.add(btn).clicked()
}

fn color_hex_row(ui: &mut egui::Ui, hex: &mut String, reset_to: Option<&str>) -> bool {
    let mut changed = false;
    let mut rgb = parse_hex_rgb(hex);
    ui.horizontal(|ui| {
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            *hex = rgb_to_hex(rgb);
            changed = true;
        }
        ui.monospace(RichText::new(hex.to_uppercase()).size(11.0).color(Color32::from_rgb(0xCC, 0xCC, 0xCC)));
        if let Some(default_hex) = reset_to {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if styled_btn(ui, "Reset", CARD_BG, CARD_BORDER, TEXT_LABEL, Vec2::new(42.0, 22.0)) {
                    *hex = default_hex.to_string();
                    changed = true;
                }
            });
        }
    });
    changed
}
