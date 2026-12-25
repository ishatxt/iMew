//! 1:1 native port of `license/index.html` + `license/license.js` + `license/styles.css`.
//! Exact warm `#F7F4EF` / `#211F1B` / `#5C564D` visual layout, embedded `40×40` brand mark,
//! top-right `EN`/`KO`/`JA` pill buttons, monospace key input with Enter-to-activate,
//! Lemon Squeezy activation endpoint, instance naming format, and EN/KO/JA copy.

use std::thread;

use chrono::Utc;
use crossbeam_channel::{unbounded, Receiver, Sender};
use eframe::egui::{
    self, Color32, ColorImage, RichText, Rounding, Stroke, TextureHandle, TextureOptions, Vec2,
};
use serde_json::Value;

use crate::assets::APP_ICON_PNG;
use crate::state::{
    save_license, AppState, Language, LicenseInfo, LANDING_PAGE_URL, LEMON_LICENSE_API_BASE,
};

const BG_WARM: Color32 = Color32::from_rgb(0xF7, 0xF4, 0xEF);
const INK: Color32 = Color32::from_rgb(0x21, 0x1F, 0x1B);
const INK_LABEL: Color32 = Color32::from_rgb(0x4A, 0x45, 0x3E);
const MUTED: Color32 = Color32::from_rgb(0x5C, 0x56, 0x4D);
const BORDER: Color32 = Color32::from_rgb(0xC8, 0xC0, 0xB4);
const INPUT_BG: Color32 = Color32::from_rgb(0xFF, 0xFD, 0xF9);
const BTN_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFA, 0xF2);
const STATUS_OK: Color32 = Color32::from_rgb(0x28, 0x63, 0x3C);
const STATUS_ERR: Color32 = Color32::from_rgb(0x8A, 0x34, 0x28);

enum ActivationResult {
    Ok(LicenseInfo),
    Err(String),
}

pub struct LicenseWindowUi {
    key_input: String,
    status_message: String,
    status_ok: bool,
    busy: bool,
    logo_texture: Option<TextureHandle>,
    tx: Sender<ActivationResult>,
    rx: Receiver<ActivationResult>,
}

impl Default for LicenseWindowUi {
    fn default() -> Self {
        Self::new()
    }
}

impl LicenseWindowUi {
    pub fn new() -> Self {
        let (tx, rx) = unbounded();
        Self {
            key_input: String::new(),
            status_message: String::new(),
            status_ok: false,
            busy: false,
            logo_texture: None,
            tx,
            rx,
        }
    }

    fn ensure_logo(&mut self, ctx: &egui::Context) -> Option<egui::TextureId> {
        if let Some(tex) = &self.logo_texture {
            return Some(tex.id());
        }
        let img = image::load_from_memory(APP_ICON_PNG).ok()?.into_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color_img = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        let tex = ctx.load_texture("imew-license-logo", color_img, TextureOptions::NEAREST);
        let id = tex.id();
        self.logo_texture = Some(tex);
        Some(id)
    }

    pub fn show(&mut self, ctx: &egui::Context, state: &mut AppState) {
        // Poll async activation result
        while let Ok(res) = self.rx.try_recv() {
            self.busy = false;
            match res {
                ActivationResult::Ok(info) => {
                    let _ = save_license(&state.data_dir, &info);
                    state.license = Some(info);
                    self.status_ok = true;
                    self.status_message = match state.settings.language {
                        Language::Ko => "인증되었습니다. iMew를 시작합니다.".into(),
                        Language::Ja => "有効化しました。iMew を起動します。".into(),
                        Language::En => "Activated. Starting iMew.".into(),
                    };
                }
                ActivationResult::Err(err) => {
                    self.status_ok = false;
                    self.status_message = err;
                }
            }
        }

        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = BG_WARM;
        visuals.widgets.inactive.bg_fill = INPUT_BG;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, INK);
        visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, INK);
        ctx.set_visuals(visuals);

        let logo_id = self.ensure_logo(ctx);
        let mut submit_now = false;

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG_WARM).inner_margin(28.0))
            .show(ctx, |ui| {
                // Top-right language buttons matching `.language-row` (`36×28`, radius `7px`)
                ui.horizontal(|ui| {
                    if let Some(id) = logo_id {
                        ui.image((id, Vec2::splat(40.0)));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for (code, lang) in
                            [("JA", Language::Ja), ("KO", Language::Ko), ("EN", Language::En)]
                        {
                            let active = state.settings.language == lang;
                            let btn = egui::Button::new(
                                RichText::new(code)
                                    .size(12.0)
                                    .strong()
                                    .color(if active { BTN_TEXT } else { MUTED }),
                            )
                            .fill(if active { INK } else { Color32::TRANSPARENT })
                            .stroke(Stroke::new(1.0_f32, if active { INK } else { BORDER }))
                            .rounding(Rounding::same(7.0))
                            .min_size(Vec2::new(36.0, 28.0));
                            if ui.add(btn).clicked() {
                                state.set_language(lang);
                                self.status_message.clear();
                            }
                        }
                    });
                });

                ui.add_space(16.0);
                ui.label(RichText::new("iMew").size(28.0).strong().color(INK));
                ui.label(
                    RichText::new("by ishatxt · github.com/ishatxt/iMew")
                        .size(11.5)
                        .color(MUTED),
                );
                ui.add_space(6.0);
                let intro = match state.settings.language {
                    Language::Ko => "Lemon Squeezy에서 받은 라이선스 키를 입력해 주세요.",
                    Language::Ja => "Lemon Squeezy で受け取ったライセンスキーを入力してください。",
                    Language::En => "Enter the license key you received from Lemon Squeezy.",
                };
                ui.label(RichText::new(intro).size(14.0).color(MUTED));
                ui.add_space(20.0);

                let key_label = match state.settings.language {
                    Language::Ko => "라이선스 키",
                    Language::Ja => "ライセンスキー",
                    Language::En => "License key",
                };
                ui.label(RichText::new(key_label).size(12.0).strong().color(INK_LABEL));
                ui.add_space(6.0);

                let input_resp = ui.add_enabled(
                    !self.busy,
                    egui::TextEdit::singleline(&mut self.key_input)
                        .font(egui::FontId::monospace(13.0))
                        .margin(egui::Margin::symmetric(12.0, 11.0))
                        .desired_width(f32::INFINITY),
                );
                if input_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submit_now = true;
                }

                ui.add_space(10.0);
                let activate_label = match state.settings.language {
                    Language::Ko => "인증하기",
                    Language::Ja => "有効化",
                    Language::En => "Activate",
                };
                let btn = egui::Button::new(
                    RichText::new(activate_label)
                        .size(14.0)
                        .strong()
                        .color(BTN_TEXT),
                )
                .fill(INK)
                .stroke(Stroke::NONE)
                .rounding(Rounding::same(8.0))
                .min_size(Vec2::new(ui.available_width(), 42.0));
                if ui.add_enabled(!self.busy, btn).clicked() {
                    submit_now = true;
                }

                if submit_now && !self.busy {
                    let trimmed = self.key_input.trim().to_string();
                    if trimmed.is_empty() {
                        self.status_ok = false;
                        self.status_message = match state.settings.language {
                            Language::Ko => "라이선스 키를 입력해 주세요.".into(),
                            Language::Ja => "ライセンスキーを入力してください。".into(),
                            Language::En => "Please enter your license key.".into(),
                        };
                    } else {
                        self.busy = true;
                        self.status_ok = false;
                        self.status_message = match state.settings.language {
                            Language::Ko => "인증 중입니다...".into(),
                            Language::Ja => "有効化しています...".into(),
                            Language::En => "Activating...".into(),
                        };
                        let tx = self.tx.clone();
                        thread::spawn(move || {
                            let res = activate_license_remote(&trimmed);
                            let _ = tx.send(res);
                        });
                    }
                }

                ui.add_space(10.0);
                let adopt_label = match state.settings.language {
                    Language::Ko => "iMew 입양하고 시작하기",
                    Language::Ja => "iMew を迎えて始める",
                    Language::En => "Adopt iMew to start",
                };
                let adopt_btn = egui::Button::new(
                    RichText::new(adopt_label)
                        .size(14.0)
                        .strong()
                        .color(INK),
                )
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0_f32, INK))
                .rounding(Rounding::same(8.0))
                .min_size(Vec2::new(ui.available_width(), 42.0));
                if ui.add(adopt_btn).clicked() {
                    let _ = open::that(LANDING_PAGE_URL);
                }

                if !self.status_message.is_empty() {
                    ui.add_space(14.0);
                    let col = if self.status_ok { STATUS_OK } else { STATUS_ERR };
                    ui.label(RichText::new(&self.status_message).size(13.0).color(col));
                }

                if let Some(info) = &state.license {
                    ui.add_space(12.0);
                    ui.separator();
                    ui.label(
                        RichText::new(format!("Active: {}", info.instance_name))
                            .size(11.5)
                            .color(MUTED),
                    );
                    if let Some(email) = &info.customer_email {
                        ui.label(RichText::new(email).size(11.5).color(MUTED));
                    }
                }
            });
    }
}

fn instance_name() -> String {
    let host = gethostname::gethostname().to_string_lossy().into_owned();
    let platform = if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else {
        std::env::consts::OS
    };
    format!("iMew {platform} - {host}")
}

fn activate_license_remote(license_key: &str) -> ActivationResult {
    let url = format!("{LEMON_LICENSE_API_BASE}/activate");
    let inst_name = instance_name();
    let resp = ureq::post(&url)
        .set("Accept", "application/json")
        .send_form(&[("license_key", license_key), ("instance_name", &inst_name)]);

    let body: Value = match resp {
        Ok(r) => match r.into_json() {
            Ok(v) => v,
            Err(e) => return ActivationResult::Err(format!("Invalid server response: {e}")),
        },
        Err(ureq::Error::Status(_, r)) => {
            let err_json: Value = r.into_json().unwrap_or_default();
            let msg = err_json
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("We could not activate this license key.");
            return ActivationResult::Err(msg.to_string());
        }
        Err(e) => return ActivationResult::Err(format!("Network error: {e}")),
    };

    let activated = body
        .get("activated")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let instance_id = body
        .get("instance")
        .and_then(|v| v.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let status = body
        .get("license_key")
        .and_then(|v| v.get("status"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_lowercase();

    if !activated || instance_id.is_empty() || (!status.is_empty() && status != "active") {
        let msg = body
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("We could not activate this license key.");
        return ActivationResult::Err(msg.to_string());
    }

    let now = Utc::now().to_rfc3339();
    ActivationResult::Ok(LicenseInfo {
        license_key: license_key.to_string(),
        instance_id: instance_id.to_string(),
        instance_name: body
            .get("instance")
            .and_then(|v| v.get("name"))
            .and_then(|v| v.as_str())
            .unwrap_or(&inst_name)
            .to_string(),
        status,
        customer_email: body
            .get("meta")
            .and_then(|v| v.get("customer_email"))
            .and_then(|v| v.as_str())
            .map(String::from),
        product_name: body
            .get("meta")
            .and_then(|v| v.get("product_name"))
            .and_then(|v| v.as_str())
            .map(String::from),
        activated_at: now.clone(),
        last_validated_at: now,
    })
}
