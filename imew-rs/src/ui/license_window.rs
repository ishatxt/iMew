//! Port of `license/index.html` + `license/license.js` + `license/styles.css`.
//! Preserves exact Lemon Squeezy activation endpoint, instance naming format,
//! EN/KO/JA copy, and warm `#F7F4EF` / `#211F1B` visual aesthetic.

use std::thread;

use chrono::Utc;
use crossbeam_channel::{unbounded, Receiver, Sender};
use eframe::egui::{self, Color32, RichText};
use serde_json::Value;

use crate::state::{
    save_license, AppState, Language, LicenseInfo, LANDING_PAGE_URL, LEMON_LICENSE_API_BASE,
};

enum ActivationResult {
    Ok(LicenseInfo),
    Err(String),
}

pub struct LicenseWindowUi {
    key_input: String,
    status_message: String,
    status_ok: bool,
    busy: bool,
    tx: Sender<ActivationResult>,
    rx: Receiver<ActivationResult>,
}

impl LicenseWindowUi {
    pub fn new() -> Self {
        let (tx, rx) = unbounded();
        Self {
            key_input: String::new(),
            status_message: String::new(),
            status_ok: false,
            busy: false,
            tx,
            rx,
        }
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
                        Language::Ko => "인증되었습니다. Comnyang을 시작합니다.".into(),
                        Language::Ja => "有効化しました。Comnyang を起動します。".into(),
                        Language::En => "Activated. Starting Comnyang.".into(),
                    };
                }
                ActivationResult::Err(err) => {
                    self.status_ok = false;
                    self.status_message = err;
                }
            }
        }

        let bg = Color32::from_rgb(0xF7, 0xF4, 0xEF);
        let ink = Color32::from_rgb(0x21, 0x1F, 0x1B);
        let muted = Color32::from_rgb(0x5C, 0x56, 0x4D);

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(bg).inner_margin(28.0))
            .show(ctx, |ui| {
                // Language selector top-right
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    for (code, lang) in [("JA", Language::Ja), ("KO", Language::Ko), ("EN", Language::En)] {
                        let active = state.settings.language == lang;
                        if ui.selectable_label(active, code).clicked() {
                            state.set_language(lang);
                            self.status_message.clear();
                        }
                    }
                });

                ui.add_space(10.0);
                ui.label(RichText::new("Comnyang").size(28.0).strong().color(ink));
                let intro = match state.settings.language {
                    Language::Ko => "Lemon Squeezy에서 받은 라이선스 키를 입력해 주세요.",
                    Language::Ja => "Lemon Squeezy で受け取ったライセンスキーを入力してください。",
                    Language::En => "Enter the license key you received from Lemon Squeezy.",
                };
                ui.label(RichText::new(intro).size(13.5).color(muted));
                ui.add_space(18.0);

                let key_label = match state.settings.language {
                    Language::Ko => "라이선스 키",
                    Language::Ja => "ライセンスキー",
                    Language::En => "License key",
                };
                ui.label(RichText::new(key_label).size(12.0).strong().color(ink));
                ui.add_enabled(
                    !self.busy,
                    egui::TextEdit::singleline(&mut self.key_input).desired_width(f32::INFINITY),
                );
                ui.add_space(10.0);

                let activate_label = match state.settings.language {
                    Language::Ko => "인증하기",
                    Language::Ja => "有効化",
                    Language::En => "Activate",
                };
                let btn = egui::Button::new(RichText::new(activate_label).strong().color(Color32::WHITE))
                    .fill(ink)
                    .min_size(egui::vec2(ui.available_width(), 38.0));
                if ui.add_enabled(!self.busy, btn).clicked() {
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

                ui.add_space(8.0);
                let adopt_label = match state.settings.language {
                    Language::Ko => "콤냥이 입양하고 시작하기",
                    Language::Ja => "Comnyang を迎えて始める",
                    Language::En => "Adopt Comnyang to start",
                };
                if ui
                    .add_sized([ui.available_width(), 36.0], egui::Button::new(adopt_label))
                    .clicked()
                {
                    let _ = open::that(LANDING_PAGE_URL);
                }

                if !self.status_message.is_empty() {
                    ui.add_space(12.0);
                    let col = if self.status_ok {
                        Color32::from_rgb(0x28, 0x63, 0x3C)
                    } else {
                        Color32::from_rgb(0x8A, 0x34, 0x28)
                    };
                    ui.label(RichText::new(&self.status_message).size(12.5).color(col));
                }

                if let Some(info) = &state.license {
                    ui.add_space(12.0);
                    ui.separator();
                    ui.small(format!("Active: {}", info.instance_name));
                    if let Some(email) = &info.customer_email {
                        ui.small(email);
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
    format!("Comnyang {platform} - {host}")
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

    let activated = body.get("activated").and_then(|v| v.as_bool()).unwrap_or(false);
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
