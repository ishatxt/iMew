//! Shared application state, event channels, settings/license persistence, and i18n.
//! Mirrors every IPC channel, state transition, and JSON schema from `main.js`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use chrono::{Datelike, Local, Timelike, Utc};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::input::GlobalInputEvent;
use crate::presets::{load_active_pattern, write_json_atomic, PatternData};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const LEMON_LICENSE_API_BASE: &str = "https://api.lemonsqueezy.com/v1/licenses";
pub const LANDING_PAGE_URL: &str = "https://ishatxt.github.io/iMew/";
pub const AGENT_ACTIVE_TTL: Duration = Duration::from_secs(10 * 60);
pub const DEFAULT_PET_SIZE: f32 = 120.0;
pub const PET_SIZE_OPTIONS: &[f32] = &[60.0, 80.0, 100.0, 120.0, 140.0, 160.0, 200.0, 240.0];
pub const STRETCH_DURATION: Duration = Duration::from_millis(3000);
pub const JUMP_DURATION: Duration = Duration::from_millis(2220);
pub const PRESS_RELEASE: Duration = Duration::from_millis(180);
pub const SCROLL_RELEASE: Duration = Duration::from_millis(520);
pub const HUNTING_DURATION: Duration = Duration::from_millis(1100);
pub const KEY_WINDOW: Duration = Duration::from_millis(1500);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Ko,
    Ja,
}

impl Default for Language {
    fn default() -> Self {
        Self::En
    }
}

impl Language {
    #[allow(dead_code)]
    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Ko => "ko",
            Language::Ja => "ja",
        }
    }

    #[allow(dead_code)]
    pub fn from_code(code: &str) -> Self {
        let lang = code.to_lowercase();
        if lang.starts_with("ko") {
            Language::Ko
        } else if lang.starts_with("ja") {
            Language::Ja
        } else {
            Language::En
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentStateKind {
    Idle,
    Thinking,
    Working,
    Complete,
    Notification,
    Error,
}

impl AgentStateKind {
    pub fn from_str_value(s: &str) -> Option<Self> {
        match s {
            "idle" => Some(Self::Idle),
            "thinking" => Some(Self::Thinking),
            "working" => Some(Self::Working),
            "complete" => Some(Self::Complete),
            "notification" => Some(Self::Notification),
            "error" => Some(Self::Error),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentStatePayload {
    pub agent_id: String,
    pub session_id: String,
    pub state: String,
    #[serde(default)]
    pub event: String,
    #[serde(default)]
    pub cwd: String,
}

#[derive(Debug, Clone)]
pub enum AppEvent {
    AgentState(AgentStatePayload),
    GlobalInput(GlobalInputEvent),
    ToggleCatVisibility,
    ToggleClickThrough,
    OpenEditor,
    OpenLicense,
    InstallHooks,
    CheckHooks,
    TriggerStretch,
    TriggerJump,
    StartRecording { duration_sec: u32, gif: bool },
    RecorderStatus { ok: bool, message: String },
    InputHookLost { diagnostic: String },
    Quit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reminder {
    pub id: String,
    pub time: String,
    pub message: String,
    pub repeat: String,
    #[serde(default)]
    pub days: Vec<u8>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub last_triggered_date: String,
    #[serde(default)]
    pub created_at: String,
}

fn default_true() -> bool {
    true
}

impl Reminder {
    pub fn applies_today(&self, weekday_sun0: u8) -> bool {
        match self.repeat.as_str() {
            "weekdays" => (1..=5).contains(&weekday_sun0),
            "weekends" => weekday_sun0 == 0 || weekday_sun0 == 6,
            "custom" => self.days.contains(&weekday_sun0),
            _ => true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PetPosition {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "default_stretch_interval")]
    pub stretch_interval_min: u32,
    #[serde(default)]
    pub reminders: Vec<Reminder>,
    #[serde(default)]
    pub language: Language,
    #[serde(default = "default_cat_name")]
    pub cat_name: String,
    #[serde(default)]
    pub user_name: String,
    #[serde(default = "default_true")]
    pub show_cat_name: bool,
    #[serde(default)]
    pub fixed_message: String,
    #[serde(default = "default_true")]
    pub show_reminder_button_outside: bool,
    #[serde(default = "default_sound_volume")]
    pub task_complete_sound_volume: f32,
    #[serde(default = "default_pet_size")]
    pub pet_size: f32,
    #[serde(default)]
    pub pet_position: Option<PetPosition>,
    #[serde(default = "default_pomodoro_focus")]
    pub pomodoro_focus_min: u32,
    #[serde(default = "default_pomodoro_rest")]
    pub pomodoro_rest_sec: u32,
    #[serde(default)]
    pub click_through_enabled: bool,
    #[serde(default)]
    pub settings_version: u32,
}

pub const CURRENT_SETTINGS_VERSION: u32 = 2;

fn default_stretch_interval() -> u32 {
    30
}
fn default_cat_name() -> String {
    "iMew".to_string()
}
fn default_sound_volume() -> f32 {
    0.25
}
fn default_pet_size() -> f32 {
    DEFAULT_PET_SIZE
}
fn default_pomodoro_focus() -> u32 {
    25
}
fn default_pomodoro_rest() -> u32 {
    5 * 60
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            stretch_interval_min: default_stretch_interval(),
            reminders: Vec::new(),
            language: Language::En,
            cat_name: default_cat_name(),
            user_name: String::new(),
            show_cat_name: true,
            fixed_message: String::new(),
            show_reminder_button_outside: true,
            task_complete_sound_volume: default_sound_volume(),
            pet_size: default_pet_size(),
            pet_position: None,
            pomodoro_focus_min: default_pomodoro_focus(),
            pomodoro_rest_sec: default_pomodoro_rest(),
            click_through_enabled: false,
            settings_version: CURRENT_SETTINGS_VERSION,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseInfo {
    pub license_key: String,
    pub instance_id: String,
    pub instance_name: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub customer_email: Option<String>,
    #[serde(default)]
    pub product_name: Option<String>,
    pub activated_at: String,
    pub last_validated_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatPose {
    Idle,
    PressLeft,
    PressRight,
    Scroll,
    JumpStart,
    JumpIng,
    StretchPose,
    DragStretch,
    Hunting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeechKind {
    Notice,
    Fixed,
    Timer,
    Break,
    Focus,
    Reminder,
    Complete,
}

#[derive(Debug, Clone)]
pub struct SpeechBubble {
    pub text: String,
    pub kind: SpeechKind,
    pub expires_at: Option<Instant>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PomodoroMode {
    Focus,
    Rest,
}

#[derive(Debug, Clone)]
pub struct PomodoroState {
    pub visible: bool,
    pub running: bool,
    pub mode: PomodoroMode,
    pub remaining_sec: u32,
    pub last_tick: Instant,
}

pub fn app_data_dir() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if !xdg.trim().is_empty() {
                let dir = PathBuf::from(xdg).join("imew");
                let _ = fs::create_dir_all(&dir);
                return dir;
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                let dir = PathBuf::from(home).join(".config").join("imew");
                let _ = fs::create_dir_all(&dir);
                return dir;
            }
        }
    }
    if let Some(proj) = ProjectDirs::from("io.github", "ishatxt", "imew") {
        let dir = proj.config_dir().to_path_buf();
        let _ = fs::create_dir_all(&dir);
        return dir;
    }
    let fallback = PathBuf::from(".imew-config");
    let _ = fs::create_dir_all(&fallback);
    fallback
}

pub fn load_settings(data_dir: &Path) -> Settings {
    let path = data_dir.join("settings.json");
    if let Ok(raw) = fs::read_to_string(path) {
        if let Ok(mut settings) = serde_json::from_str::<Settings>(&raw) {
            settings.pet_size = settings.pet_size.clamp(40.0, 400.0);
            settings.task_complete_sound_volume = settings.task_complete_sound_volume.clamp(0.0, 1.0);
            // Safe one-time migration: older builds defaulted `clickThroughEnabled` to `true`,
            // which can lock the cat out of mouse input on Linux Mint until reset.
            if settings.settings_version < CURRENT_SETTINGS_VERSION {
                settings.click_through_enabled = false;
                settings.settings_version = CURRENT_SETTINGS_VERSION;
                let _ = save_settings(data_dir, &settings);
            }
            return settings;
        }
    }
    Settings::default()
}

pub fn save_settings(data_dir: &Path, settings: &Settings) -> std::io::Result<()> {
    write_json_atomic(&data_dir.join("settings.json"), settings)
}

pub fn load_license(data_dir: &Path) -> Option<LicenseInfo> {
    let path = data_dir.join("license.json");
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<LicenseInfo>(&raw).ok()
}

pub fn save_license(data_dir: &Path, info: &LicenseInfo) -> std::io::Result<()> {
    write_json_atomic(&data_dir.join("license.json"), info)
}

#[allow(dead_code)]
pub fn remove_license(data_dir: &Path) {
    let _ = fs::remove_file(data_dir.join("license.json"));
}

pub struct AppState {
    pub data_dir: PathBuf,
    pub settings: Settings,
    pub pattern: PatternData,
    pub license: Option<LicenseInfo>,

    // Window visibility & overlay passthrough state
    pub cat_visible: bool,
    pub mouse_passthrough_active: bool,
    pub global_cursor_pos: Option<(f64, f64)>,
    pub global_mouse_moves: u64,
    pub last_global_move: Option<Instant>,
    pub global_primary_down: bool,
    pub last_interactive_rect: Option<eframe::egui::Rect>,
    pub editor_open: bool,
    pub license_open: bool,
    pub reminder_panel_open: bool,
    pub recording_active: bool,

    // Cat interactive & animation state
    pub pose: CatPose,
    pub press_toggle: bool,
    pub press_until: Option<Instant>,
    pub last_key_event_at: Option<Instant>,
    pub scroll_until: Option<Instant>,
    pub stretch_started_at: Option<Instant>,
    pub jump_started_at: Option<Instant>,
    pub hunting_until: Option<Instant>,
    pub purring: bool,
    pub purr_until: Option<Instant>,
    pub last_drag_ended_at: Option<Instant>,
    pub drag_stretch_t: f32,
    pub drag_jiggling: bool,
    pub cursor_dx: f32,
    pub cursor_dy: f32,
    pub tracking_pupil: (f32, f32),
    pub tracking_eyes: (f32, f32),
    pub tracking_face: (f32, f32),
    pub tracking_body: (f32, f32),

    // Typing heat (4..14 KPS ramp + red steam above 0.5)
    pub key_timestamps: Vec<Instant>,
    pub current_heat: f32,
    pub stretching_heat: f32,

    // Agent sessions (mirrors `activeAgentSessions` in main.js)
    pub active_agent_sessions: HashMap<String, Instant>,
    pub agent_thinking: bool,
    #[allow(dead_code)]
    pub last_agent_status_text: Option<String>,

    // Speech & timers
    pub speech: Option<SpeechBubble>,
    pub pomodoro: PomodoroState,
    pub last_stretch_check: Instant,
    pub last_reminder_check: Instant,

    // Inline editors inside cat window
    pub editing_cat_name: bool,
    pub editing_user_name: bool,
    pub editing_fixed_message: bool,
    pub cat_name_draft: String,
    pub user_name_draft: String,
    pub fixed_message_draft: String,
    pub toast_message: Option<(String, Instant)>,
}

impl AppState {
    pub fn new() -> Self {
        let data_dir = app_data_dir();
        let settings = load_settings(&data_dir);
        let pattern = load_active_pattern(&data_dir);
        let license = load_license(&data_dir);
        let focus_sec = settings.pomodoro_focus_min.max(1) * 60;
        let now = Instant::now();
        Self {
            data_dir,
            cat_name_draft: settings.cat_name.clone(),
            user_name_draft: settings.user_name.clone(),
            fixed_message_draft: settings.fixed_message.clone(),
            settings,
            pattern,
            license,
            cat_visible: true,
            mouse_passthrough_active: false,
            global_cursor_pos: None,
            global_mouse_moves: 0,
            last_global_move: None,
            global_primary_down: false,
            last_interactive_rect: None,
            editor_open: false,
            license_open: false,
            reminder_panel_open: false,
            recording_active: false,
            pose: CatPose::Idle,
            press_toggle: false,
            press_until: None,
            last_key_event_at: None,
            scroll_until: None,
            stretch_started_at: None,
            jump_started_at: None,
            hunting_until: None,
            purring: false,
            purr_until: None,
            last_drag_ended_at: None,
            drag_stretch_t: 0.0,
            drag_jiggling: false,
            cursor_dx: 0.0,
            cursor_dy: 0.0,
            tracking_pupil: (0.0, 0.0),
            tracking_eyes: (0.0, 0.0),
            tracking_face: (0.0, 0.0),
            tracking_body: (0.0, 0.0),
            key_timestamps: Vec::new(),
            current_heat: 0.0,
            stretching_heat: 0.0,
            active_agent_sessions: HashMap::new(),
            agent_thinking: false,
            last_agent_status_text: None,
            speech: None,
            pomodoro: PomodoroState {
                visible: false,
                running: false,
                mode: PomodoroMode::Focus,
                remaining_sec: focus_sec,
                last_tick: now,
            },
            last_stretch_check: now,
            last_reminder_check: now,
            editing_cat_name: false,
            editing_user_name: false,
            editing_fixed_message: false,
            toast_message: None,
        }
    }

    pub fn save_settings(&self) {
        if let Err(err) = save_settings(&self.data_dir, &self.settings) {
            log::warn!("failed to save settings: {err}");
        }
    }

    pub fn set_language(&mut self, lang: Language) {
        self.settings.language = lang;
        self.save_settings();
    }

    pub fn show_speech(&mut self, text: impl Into<String>, kind: SpeechKind, duration: Option<Duration>) {
        self.speech = Some(SpeechBubble {
            text: text.into(),
            kind,
            expires_at: duration.map(|d| Instant::now() + d),
        });
    }

    pub fn show_toast(&mut self, text: impl Into<String>) {
        self.toast_message = Some((text.into(), Instant::now() + Duration::from_secs(3)));
    }

    pub fn trigger_key_press(&mut self) {
        if self.stretch_started_at.is_some() {
            return;
        }
        let now = Instant::now();
        // Debounce duplicate rdev + focused-egui key events within 15ms
        if let Some(prev) = self.last_key_event_at {
            if now.duration_since(prev) < Duration::from_millis(15) {
                return;
            }
        }
        self.last_key_event_at = Some(now);
        self.key_timestamps.push(now);
        self.press_toggle = !self.press_toggle;
        self.press_until = Some(now + PRESS_RELEASE);
        self.pose = if self.press_toggle {
            CatPose::PressLeft
        } else {
            CatPose::PressRight
        };
    }

    pub fn trigger_scroll(&mut self) {
        if self.stretch_started_at.is_some() || self.jump_started_at.is_some() {
            return;
        }
        self.scroll_until = Some(Instant::now() + SCROLL_RELEASE);
        self.pose = CatPose::Scroll;
    }

    pub fn trigger_stretch(&mut self) {
        self.stretch_started_at = Some(Instant::now());
        self.jump_started_at = None;
        self.press_until = None;
        self.scroll_until = None;
        self.hunting_until = None;
        self.pose = CatPose::StretchPose;
    }

    pub fn trigger_jump(&mut self) {
        if self.stretch_started_at.is_some() {
            return;
        }
        self.jump_started_at = Some(Instant::now());
        self.press_until = None;
        self.scroll_until = None;
        self.pose = CatPose::JumpStart;
    }

    pub fn trigger_hunting(&mut self) {
        if self.stretch_started_at.is_some() || self.jump_started_at.is_some() {
            return;
        }
        self.hunting_until = Some(Instant::now() + HUNTING_DURATION);
        self.pose = CatPose::Hunting;
    }

    pub fn add_reminder(&mut self, time: String, message: String, repeat: String, days: Vec<u8>) -> bool {
        let msg = message.trim();
        if time.len() != 5 || msg.is_empty() {
            return false;
        }
        let rep = if repeat == "custom" && !days.is_empty() {
            "custom".to_string()
        } else {
            "none".to_string()
        };
        self.settings.reminders.push(Reminder {
            id: format!("reminder-{}", Uuid::new_v4().simple()),
            time,
            message: msg.chars().take(80).collect(),
            repeat: rep,
            days,
            enabled: true,
            last_triggered_date: String::new(),
            created_at: Utc::now().to_rfc3339(),
        });
        self.settings.reminders.sort_by(|a, b| a.time.cmp(&b.time));
        self.save_settings();
        true
    }

    pub fn delete_reminder(&mut self, id: &str) {
        self.settings.reminders.retain(|r| r.id != id);
        self.save_settings();
    }

    pub fn start_pomodoro(&mut self) {
        self.pomodoro.visible = true;
        if self.pomodoro.remaining_sec == 0 {
            self.pomodoro.remaining_sec = self.pomodoro_phase_sec(self.pomodoro.mode);
        }
        self.pomodoro.running = true;
        self.pomodoro.last_tick = Instant::now();
    }

    pub fn pause_pomodoro(&mut self) {
        self.pomodoro.running = false;
    }

    pub fn reset_pomodoro(&mut self) {
        self.pomodoro.visible = false;
        self.pomodoro.running = false;
        self.pomodoro.mode = PomodoroMode::Focus;
        self.pomodoro.remaining_sec = self.pomodoro_phase_sec(PomodoroMode::Focus);
    }

    pub fn pomodoro_phase_sec(&self, mode: PomodoroMode) -> u32 {
        match mode {
            PomodoroMode::Focus => self.settings.pomodoro_focus_min.max(1) * 60,
            PomodoroMode::Rest => self.settings.pomodoro_rest_sec.max(30),
        }
    }

    /// Handles incoming agent state events from both the local HTTP server
    /// (`127.0.0.1:23456/agent-state`) and native OS log monitors.
    /// Returns `(play_completion_meow, play_alert_meow)`.
    pub fn handle_agent_event(&mut self, payload: AgentStatePayload) -> (bool, bool) {
        let Some(kind) = AgentStateKind::from_str_value(&payload.state) else {
            return (false, false);
        };
        let now = Instant::now();
        self.active_agent_sessions
            .retain(|_, last| now.duration_since(*last) <= AGENT_ACTIVE_TTL);

        let session_key = format!("{}:{}", payload.agent_id, payload.session_id);
        let mut play_complete = false;
        let mut play_alert = false;

        match kind {
            AgentStateKind::Thinking | AgentStateKind::Working => {
                self.active_agent_sessions.insert(session_key, now);
                self.agent_thinking = true;
                self.last_agent_status_text = Some(format!("{} · {}", payload.agent_id, payload.state));
            }
            AgentStateKind::Complete => {
                if !self.active_agent_sessions.contains_key(&session_key) {
                    log::debug!("ignored agent complete without active task: {}", session_key);
                    return (false, false);
                }
                self.active_agent_sessions.remove(&session_key);
                self.agent_thinking = !self.active_agent_sessions.is_empty();
                self.trigger_jump();
                self.show_speech(self.tr_agent_complete(), SpeechKind::Complete, Some(Duration::from_millis(2200)));
                play_complete = true;
            }
            AgentStateKind::Notification => {
                self.agent_thinking = !self.active_agent_sessions.is_empty();
                self.trigger_jump();
                let msg = self.tr_needs_attention();
                self.show_speech(msg, SpeechKind::Reminder, Some(Duration::from_millis(5200)));
                play_alert = true;
            }
            AgentStateKind::Idle | AgentStateKind::Error => {
                self.active_agent_sessions.remove(&session_key);
                self.agent_thinking = !self.active_agent_sessions.is_empty();
            }
        }

        (play_complete, play_alert)
    }

    /// Advances animations, 4-layer cursor tracking, typing heat, reminders,
    /// auto-stretch, and Pomodoro countdown.
    /// Returns `(play_completion_meow, play_alert_meow)`.
    pub fn tick(&mut self, dt: f32) -> (bool, bool) {
        let now = Instant::now();
        let mut play_complete = false;
        let mut play_alert = false;

        // 1. Speech expiry
        if let Some(bubble) = &self.speech {
            if let Some(exp) = bubble.expires_at {
                if now >= exp {
                    self.speech = None;
                }
            }
        }

        // 2. Toast expiry
        if let Some((_, exp)) = &self.toast_message {
            if now >= *exp {
                self.toast_message = None;
            }
        }

        // 3. Pose timers
        if let Some(start) = self.stretch_started_at {
            let elapsed = now.duration_since(start);
            if elapsed >= STRETCH_DURATION {
                self.stretch_started_at = None;
                self.pose = CatPose::Idle;
                self.stretching_heat = 0.0;
            } else {
                let target = if elapsed.as_secs_f32() < STRETCH_DURATION.as_secs_f32() * 0.7 {
                    1.0
                } else {
                    0.0
                };
                self.stretching_heat += (target - self.stretching_heat) * (dt * 7.0).min(1.0);
                self.pose = CatPose::StretchPose;
            }
        } else if let Some(start) = self.jump_started_at {
            let elapsed_ms = now.duration_since(start).as_millis() as u64;
            if elapsed_ms >= JUMP_DURATION.as_millis() as u64 {
                self.jump_started_at = None;
                self.pose = CatPose::Idle;
            } else if (300..860).contains(&elapsed_ms) || (1240..1800).contains(&elapsed_ms) {
                self.pose = CatPose::JumpIng;
            } else {
                self.pose = CatPose::JumpStart;
            }
        } else if let Some(until) = self.press_until {
            if now >= until {
                self.press_until = None;
                self.pose = CatPose::Idle;
            }
        } else if let Some(until) = self.scroll_until {
            if now >= until {
                self.scroll_until = None;
                self.pose = CatPose::Idle;
            }
        } else if let Some(until) = self.hunting_until {
            if now >= until {
                self.hunting_until = None;
                self.pose = CatPose::Idle;
            }
        } else if self.drag_stretch_t.abs() > 0.001 || self.drag_jiggling {
            self.pose = CatPose::DragStretch;
        } else {
            self.pose = CatPose::Idle;
        }

        // 4. Typing heat (4..14 KPS ramp with curve 1.5)
        self.key_timestamps.retain(|t| now.duration_since(*t) <= KEY_WINDOW);
        let kps = self.key_timestamps.len() as f32 / KEY_WINDOW.as_secs_f32();
        let raw = ((kps - 4.0) / (14.0 - 4.0)).clamp(0.0, 1.0);
        let target_heat = raw.powf(1.5);
        self.current_heat += (target_heat - self.current_heat) * (dt * 6.0).min(1.0);
        if self.current_heat < 0.005 && target_heat == 0.0 {
            self.current_heat = 0.0;
        }

        // 5. 4-layer cursor tracking (pupils / eyes / face / body)
        let norm_dist = (self.cursor_dx * self.cursor_dx + self.cursor_dy * self.cursor_dy).sqrt();
        let (tx, ty) = if norm_dist > 0.001 && self.pose == CatPose::Idle {
            let clamped = (norm_dist / 400.0).min(1.0);
            (self.cursor_dx / norm_dist * clamped, self.cursor_dy / norm_dist * clamped)
        } else {
            (0.0, 0.0)
        };
        let ease = |cur: &mut (f32, f32), max_off: f32, rate: f32| {
            let factor = (rate * dt * 60.0).min(1.0);
            cur.0 += (tx * max_off - cur.0) * factor;
            cur.1 += (ty * max_off - cur.1) * factor;
        };
        ease(&mut self.tracking_pupil, 1.6, 0.42);
        ease(&mut self.tracking_eyes, 0.8, 0.30);
        ease(&mut self.tracking_face, 2.2, 0.20);
        ease(&mut self.tracking_body, 0.7, 0.09);

        // 6. Pomodoro timer
        if self.pomodoro.running && now.duration_since(self.pomodoro.last_tick) >= Duration::from_secs(1) {
            self.pomodoro.last_tick = now;
            if self.pomodoro.remaining_sec > 0 {
                self.pomodoro.remaining_sec -= 1;
            }
            if self.pomodoro.remaining_sec == 0 {
                let completed = self.pomodoro.mode;
                self.pomodoro.mode = match completed {
                    PomodoroMode::Focus => PomodoroMode::Rest,
                    PomodoroMode::Rest => PomodoroMode::Focus,
                };
                self.pomodoro.remaining_sec = self.pomodoro_phase_sec(self.pomodoro.mode);
                match completed {
                    PomodoroMode::Focus => {
                        self.trigger_stretch();
                        let msg = self.tr_start_break();
                        self.show_speech(msg, SpeechKind::Break, Some(Duration::from_secs(4)));
                    }
                    PomodoroMode::Rest => {
                        self.trigger_jump();
                        let msg = self.tr_start_focus();
                        self.show_speech(msg, SpeechKind::Focus, Some(Duration::from_secs(4)));
                    }
                }
                play_complete = true;
            }
        }

        // 7. Auto break stretch interval
        if self.settings.stretch_interval_min > 0 {
            let interval = Duration::from_secs(self.settings.stretch_interval_min as u64 * 60);
            if now.duration_since(self.last_stretch_check) >= interval {
                self.last_stretch_check = now;
                self.trigger_stretch();
            }
        }

        // 8. Reminder check every 15s
        if now.duration_since(self.last_reminder_check) >= Duration::from_secs(15) {
            self.last_reminder_check = now;
            if self.check_reminders_now() {
                play_alert = true;
            }
        }

        (play_complete, play_alert)
    }

    fn check_reminders_now(&mut self) -> bool {
        let now = Local::now();
        let today = now.format("%Y-%m-%d").to_string();
        let hhmm = format!("{:02}:{:02}", now.hour(), now.minute());
        let weekday_sun0 = now.weekday().num_days_from_sunday() as u8;
        let caller = self.caller_name();
        let mut fired_text: Option<String> = None;
        let mut changed = false;

        for reminder in &mut self.settings.reminders {
            if !reminder.enabled || reminder.time != hhmm || reminder.last_triggered_date == today {
                continue;
            }
            if !reminder.applies_today(weekday_sun0) {
                continue;
            }
            reminder.last_triggered_date = today.clone();
            changed = true;
            fired_text = Some(format!("{caller} \"{}\" ({})", reminder.message, reminder.time));
            if reminder.repeat == "none" {
                reminder.enabled = false;
            }
            break;
        }
        if changed {
            self.save_settings();
        }
        if let Some(text) = fired_text {
            self.trigger_jump();
            self.show_speech(text, SpeechKind::Reminder, Some(Duration::from_millis(5200)));
            return true;
        }
        false
    }

    fn caller_name(&self) -> String {
        let name = self.settings.user_name.trim();
        match self.settings.language {
            Language::Ko => {
                if name.is_empty() {
                    "집사야".to_string()
                } else {
                    name.to_string()
                }
            }
            Language::Ja => {
                if name.is_empty() {
                    "ご主人".to_string()
                } else {
                    format!("{name}さん")
                }
            }
            Language::En => {
                if name.is_empty() {
                    "Human".to_string()
                } else {
                    name.to_string()
                }
            }
        }
    }

    pub fn tr_agent_complete(&self) -> &'static str {
        match self.settings.language {
            Language::Ko => "작업 완료냥!",
            Language::Ja => "タスク完了にゃ！",
            Language::En => "Task complete!",
        }
    }

    pub fn tr_needs_attention(&self) -> String {
        let who = self.caller_name();
        match self.settings.language {
            Language::Ko => format!("{who}, 확인이 필요하다냥!"),
            Language::Ja => format!("{who}、確認が必要だにゃ！"),
            Language::En => format!("{who}, needs your attention!"),
        }
    }

    pub fn tr_start_break(&self) -> String {
        let who = self.caller_name();
        match self.settings.language {
            Language::Ko => format!("{who}, 쉬자냥!"),
            Language::Ja => format!("{who}、休憩するにゃ！"),
            Language::En => format!("{who}, take a break!"),
        }
    }

    pub fn tr_start_focus(&self) -> String {
        let who = self.caller_name();
        match self.settings.language {
            Language::Ko => format!("{who}, 다시 집중하자냥!"),
            Language::Ja => format!("{who}、また集中するにゃ！"),
            Language::En => format!("{who}, back to focus!"),
        }
    }

    pub fn tr_pet_purr(&self) -> &'static str {
        match self.settings.language {
            Language::Ko => "그르릉~ 기분 좋다냥!",
            Language::Ja => "ゴロゴロ…うれしいにゃ！",
            Language::En => "Purrr~ so cozy!",
        }
    }

    pub fn tr_click_meow(&self) -> &'static str {
        match self.settings.language {
            Language::Ko => "냥! 왜 불렀냥?",
            Language::Ja => "にゃ！呼んだ？",
            Language::En => "Meow! Need a break?",
        }
    }
}
