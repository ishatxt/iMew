//! Port of `editor/index.html` + `editor/editor.js` + `editor/editor.css`.
//! Native egui Pattern Editor viewport with all 9 paintable parts, brush sizes (1, 2, 3, 5),
//! paint/erase tools, 20 swatches + custom colors, odd-eye mode, built-in & custom presets,
//! rename/delete, and JSON import/export via native file dialogs (`rfd`).

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

use crate::presets::{
    all_presets, brightness, delete_custom_preset, export_custom_presets,
    import_custom_presets_from_file, load_custom_presets, parse_hex_rgb, rename_custom_preset,
    rgb_to_hex, save_active_pattern, spot_map, upsert_custom_preset, PartKind, PatternPreset,
    PresetSource, SWATCH_COLORS,
};
use crate::state::AppState;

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
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, state: &mut AppState) {
        if self.presets_dirty {
            self.cached_presets = all_presets(&state.data_dir);
            self.presets_dirty = false;
        }

        let mut changed = false;

        egui::SidePanel::right("editor_controls")
            .exact_width(248.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    match self.panel {
                        PanelMode::Edit => {
                            changed |= self.show_edit_panel(ui, state);
                        }
                        PanelMode::Presets => {
                            changed |= self.show_presets_panel(ui, state);
                        }
                    }
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::both().show(ui, |ui| {
                ui.add_space(8.0);
                // Anatomical grid matching editor.css:
                // Row 0:   .     earL   earR    .
                // Row 1:   .     head   head    .
                // Row 2: legFl   body   body   legFr
                // Row 3:   .     legRl  legRr  tail
                let cell = 9.0;
                egui::Grid::new("parts_grid").spacing([14.0, 12.0]).show(ui, |ui| {
                    ui.label("");
                    changed |= self.draw_part_card(ui, state, PartKind::EarL, cell);
                    changed |= self.draw_part_card(ui, state, PartKind::EarR, cell);
                    ui.label("");
                    ui.end_row();

                    ui.label("");
                    changed |= self.draw_part_card(ui, state, PartKind::Head, cell);
                    ui.label("");
                    ui.label("");
                    ui.end_row();

                    changed |= self.draw_part_card(ui, state, PartKind::LegFl, cell);
                    changed |= self.draw_part_card(ui, state, PartKind::Body, cell);
                    changed |= self.draw_part_card(ui, state, PartKind::LegFr, cell);
                    ui.label("");
                    ui.end_row();

                    ui.label("");
                    changed |= self.draw_part_card(ui, state, PartKind::LegRl, cell);
                    changed |= self.draw_part_card(ui, state, PartKind::LegRr, cell);
                    changed |= self.draw_part_card(ui, state, PartKind::Tail, cell);
                    ui.end_row();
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

        ui.horizontal(|ui| {
            ui.heading("Preset");
            if ui.button("Change").clicked() {
                self.panel = PanelMode::Presets;
            }
        });
        if let Some(id) = &state.pattern.selected_preset_id {
            if let Some(preset) = self.cached_presets.iter().find(|p| &p.id == id) {
                ui.label(preset.label(lang));
            }
        }
        ui.separator();

        // Base body color
        ui.strong("Base body color");
        changed |= color_hex_picker(ui, &mut state.pattern.base_color);

        // Eye background
        ui.strong("Eye background");
        changed |= color_hex_picker(ui, &mut state.pattern.eye_bg_color);

        // Eye color / odd eye toggle
        ui.horizontal(|ui| {
            ui.strong("Eye color");
            if ui.checkbox(&mut state.pattern.odd_eye, "Odd eyes").changed() {
                changed = true;
            }
        });
        if state.pattern.odd_eye {
            ui.horizontal(|ui| {
                ui.label("Left");
                changed |= color_hex_picker(ui, &mut state.pattern.eye_color_left);
            });
            ui.horizontal(|ui| {
                ui.label("Right");
                changed |= color_hex_picker(ui, &mut state.pattern.eye_color_right);
            });
        } else {
            changed |= color_hex_picker(ui, &mut state.pattern.eye_color);
        }

        ui.separator();
        ui.strong("Tools");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.tool, ToolMode::Paint, "Paint");
            ui.selectable_value(&mut self.tool, ToolMode::Erase, "Eraser");
        });

        ui.strong("Brush");
        ui.horizontal(|ui| {
            for size in [1, 2, 3, 5] {
                ui.selectable_value(&mut self.brush_size, size, format!("{size}"));
            }
        });

        if self.tool == ToolMode::Paint {
            ui.separator();
            ui.strong("Spot color");
            color_hex_picker(ui, &mut self.active_color);
            ui.add_space(4.0);
            egui::Grid::new("swatch_grid").spacing([5.0, 5.0]).show(ui, |ui| {
                for (i, hex) in SWATCH_COLORS.iter().enumerate() {
                    let rgb = parse_hex_rgb(hex);
                    let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                    let selected = self.active_color.eq_ignore_ascii_case(hex);
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(36.0, 26.0), Sense::click());
                    ui.painter().rect_filled(rect, 3.0, col);
                    ui.painter().rect_stroke(
                        rect,
                        3.0,
                        Stroke::new(if selected { 2.0_f32 } else { 1.0_f32 }, if selected { Color32::WHITE } else { Color32::GRAY }),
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

        ui.separator();
        let selected_preset = state
            .pattern
            .selected_preset_id
            .as_ref()
            .and_then(|id| self.cached_presets.iter().find(|p| &p.id == id));
        let has_changes = selected_preset
            .map(|p| p.pattern.normalized_signature() != state.pattern.normalized_signature())
            .unwrap_or(false);

        if has_changes {
            if let Some(preset) = selected_preset {
                if matches!(preset.source, PresetSource::Custom) && ui.button("Save Changes").clicked() {
                    let id = preset.id.clone();
                    let name = preset.label_en.clone();
                    let _ = upsert_custom_preset(&state.data_dir, Some(&id), &name, state.pattern.clone());
                    self.presets_dirty = true;
                }
                if ui.button("Discard").clicked() {
                    state.pattern = preset.pattern.clone();
                    changed = true;
                }
            }
            if ui.button("New Preset").clicked() {
                self.show_save_form = true;
            }
        }

        if self.show_save_form {
            ui.text_edit_singleline(&mut self.custom_preset_name);
            ui.horizontal(|ui| {
                if ui.button("Save").clicked() && !self.custom_preset_name.trim().is_empty() {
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
                if ui.button("Cancel").clicked() {
                    self.show_save_form = false;
                }
            });
        }

        changed
    }

    fn show_presets_panel(&mut self, ui: &mut egui::Ui, state: &mut AppState) -> bool {
        let mut changed = false;
        let lang = state.settings.language;

        ui.horizontal(|ui| {
            ui.heading("Presets");
            if ui.button("Back").clicked() {
                self.panel = PanelMode::Edit;
            }
        });
        if !self.status_message.is_empty() {
            ui.colored_label(Color32::LIGHT_GREEN, &self.status_message);
        }
        ui.separator();

        ui.strong("Default presets");
        let presets = self.cached_presets.clone();
        for p in presets.iter().filter(|p| matches!(p.source, PresetSource::Builtin)) {
            let active = state.pattern.selected_preset_id.as_deref() == Some(p.id.as_str());
            if ui.selectable_label(active, p.label(lang)).clicked() {
                state.pattern = p.pattern.clone();
                state.pattern.selected_preset_id = Some(p.id.clone());
                changed = true;
            }
        }

        ui.separator();
        ui.horizontal(|ui| {
            ui.strong("My presets");
            if ui.small_button("Import").clicked() {
                if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                    match import_custom_presets_from_file(&state.data_dir, &path) {
                        Ok(imported) => {
                            self.status_message = format!("Imported {} preset(s).", imported.len());
                            self.presets_dirty = true;
                        }
                        Err(_) => {
                            self.status_message = "Could not import custom presets.".to_string();
                        }
                    }
                }
            }
            if ui.small_button("Export").clicked() {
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
        });

        let customs: Vec<_> = presets
            .iter()
            .filter(|p| matches!(p.source, PresetSource::Custom))
            .collect();
        if customs.is_empty() {
            ui.weak("No custom presets yet.");
        } else {
            for p in customs {
                let active = state.pattern.selected_preset_id.as_deref() == Some(p.id.as_str());
                ui.horizontal(|ui| {
                    if ui.selectable_label(active, p.label(lang)).clicked() {
                        state.pattern = p.pattern.clone();
                        state.pattern.selected_preset_id = Some(p.id.clone());
                        changed = true;
                    }
                    if ui.small_button("Rename").clicked() {
                        self.rename_target = Some(p.id.clone());
                        self.rename_draft = p.label_en.clone();
                    }
                    if ui.small_button("Delete").clicked() {
                        let _ = delete_custom_preset(&state.data_dir, &p.id);
                        self.presets_dirty = true;
                    }
                });
                if self.rename_target.as_deref() == Some(p.id.as_str()) {
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(&mut self.rename_draft);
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
            }
        }

        changed
    }

    fn draw_part_card(
        &mut self,
        ui: &mut egui::Ui,
        state: &mut AppState,
        part: PartKind,
        cell_px: f32,
    ) -> bool {
        let mut changed = false;
        let (cw, ch) = part.cells();
        let is_dark = brightness(&state.pattern.base_color) < 0.5;
        let canvas_bg = if is_dark {
            Color32::from_rgb(240, 240, 240)
        } else {
            Color32::from_rgb(26, 26, 26)
        };
        let grid_col = if is_dark {
            Color32::from_rgb(187, 187, 187)
        } else {
            Color32::from_rgb(68, 68, 68)
        };
        let base_rgb = parse_hex_rgb(&state.pattern.base_color);
        let base_col = Color32::from_rgb(base_rgb[0], base_rgb[1], base_rgb[2]);

        ui.vertical(|ui| {
            ui.label(part.label(state.settings.language));
            let size = Vec2::new(cw as f32 * cell_px, ch as f32 * cell_px);
            let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
            let painter = ui.painter();
            painter.rect_filled(rect, 3.0, canvas_bg);
            painter.rect_stroke(rect, 3.0, Stroke::new(1.0_f32, Color32::from_rgb(58, 58, 58)));

            {
                let spots = spot_map(state.pattern.spots(part));
                for y in 0..ch {
                    for x in 0..cw {
                        let cell_rect = Rect::from_min_size(
                            Pos2::new(rect.left() + x as f32 * cell_px, rect.top() + y as f32 * cell_px),
                            Vec2::splat(cell_px),
                        );
                        if part.in_silhouette(x, y) {
                            let fill = if let Some(hex) = spots.get(&(x, y)) {
                                let rgb = parse_hex_rgb(hex);
                                Color32::from_rgb(rgb[0], rgb[1], rgb[2])
                            } else {
                                base_col
                            };
                            painter.rect_filled(cell_rect, 0.0, fill);
                        }
                        painter.rect_stroke(cell_rect, 0.0, Stroke::new(0.4_f32, grid_col));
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

fn color_hex_picker(ui: &mut egui::Ui, hex: &mut String) -> bool {
    let mut changed = false;
    let mut rgb = parse_hex_rgb(hex);
    ui.horizontal(|ui| {
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            *hex = rgb_to_hex(rgb);
            changed = true;
        }
        ui.monospace(hex.to_uppercase());
    });
    changed
}
