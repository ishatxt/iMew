//! Serde models and persistence for Comnyang / iMew cat patterns and presets.
//! Preserves 100% JSON compatibility with `presets/patterns/*.json`, `pattern.json`,
//! and `custom-presets.json` from the Electron app.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::assets::BUILTIN_PRESETS;
use crate::state::Language;

pub const DEFAULT_BASE_COLOR: &str = "#1A1A1A";
pub const DEFAULT_EYE_COLOR: &str = "#1A1A1A";
pub const DEFAULT_EYE_BG_COLOR: &str = "#FFFFFF";

pub const SWATCH_COLORS: &[&str] = &[
    "#FFFFFF", "#CFCFCF", "#8F8F8F", "#4A4A4A", "#000000", "#FFF0CF", "#FFD28A", "#E8953D",
    "#B85F1F", "#6F3513", "#E7D0A8", "#B9925B", "#886943", "#5B3E25", "#2B1A0F", "#FFE6EF",
    "#FFB8CF", "#F06C99", "#C93668", "#7A1638",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PartKind {
    Head,
    Body,
    Tail,
    LegFl,
    LegFr,
    LegRl,
    LegRr,
    EarL,
    EarR,
}

impl PartKind {
    pub const ALL: &'static [PartKind] = &[
        PartKind::Head,
        PartKind::Body,
        PartKind::Tail,
        PartKind::LegFl,
        PartKind::LegFr,
        PartKind::LegRl,
        PartKind::LegRr,
        PartKind::EarL,
        PartKind::EarR,
    ];

    pub fn cells(self) -> (i32, i32) {
        match self {
            PartKind::Head => (22, 18),
            PartKind::Body => (22, 15),
            PartKind::Tail => (13, 10),
            PartKind::LegFl => (8, 11),
            PartKind::LegFr => (8, 11),
            PartKind::LegRl => (8, 8),
            PartKind::LegRr => (8, 8),
            PartKind::EarL => (6, 8),
            PartKind::EarR => (5, 8),
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (PartKind::Head, Language::En) => "Head",
            (PartKind::Head, Language::Ko) => "머리",
            (PartKind::Head, Language::Ja) => "頭",
            (PartKind::Body, Language::En) => "Body",
            (PartKind::Body, Language::Ko) => "몸통",
            (PartKind::Body, Language::Ja) => "胴体",
            (PartKind::Tail, Language::En) => "Tail",
            (PartKind::Tail, Language::Ko) => "꼬리",
            (PartKind::Tail, Language::Ja) => "しっぽ",
            (PartKind::LegFl, Language::En) => "Left arm",
            (PartKind::LegFl, Language::Ko) => "왼팔",
            (PartKind::LegFl, Language::Ja) => "左腕",
            (PartKind::LegFr, Language::En) => "Right arm",
            (PartKind::LegFr, Language::Ko) => "오른팔",
            (PartKind::LegFr, Language::Ja) => "右腕",
            (PartKind::LegRl, Language::En) => "Left foot",
            (PartKind::LegRl, Language::Ko) => "왼발",
            (PartKind::LegRl, Language::Ja) => "左足",
            (PartKind::LegRr, Language::En) => "Right foot",
            (PartKind::LegRr, Language::Ko) => "오른발",
            (PartKind::LegRr, Language::Ja) => "右足",
            (PartKind::EarL, Language::En) => "Left ear",
            (PartKind::EarL, Language::Ko) => "왼쪽 귀",
            (PartKind::EarL, Language::Ja) => "左耳",
            (PartKind::EarR, Language::En) => "Right ear",
            (PartKind::EarR, Language::Ko) => "오른쪽 귀",
            (PartKind::EarR, Language::Ja) => "右耳",
        }
    }

    /// Exact silhouette masks ported from `editor/editor.js` `silhouettePath` polygons.
    pub fn in_silhouette(self, x: i32, y: i32) -> bool {
        let (w, h) = self.cells();
        if x < 0 || y < 0 || x >= w || y >= h {
            return false;
        }
        match self {
            // Head: translate(0 -1) M4 3H2V5H1V7H0V12H1V16H3V17H4V18H6V19H16V18H18V17H19V16H20V15H21V12H22V8H21V5H20V4H19V3H17V2H15V1H7V2H4V3Z
            PartKind::Head => match y {
                0 => (7..15).contains(&x),
                1 => (4..17).contains(&x),
                2 => (2..19).contains(&x),
                3 => (2..20).contains(&x),
                4..=6 => (1..21).contains(&x),
                7..=11 => (0..22).contains(&x),
                12..=13 => (1..21).contains(&x),
                14 => (1..20).contains(&x),
                15 => (3..19).contains(&x),
                16 => (4..18).contains(&x),
                17 => (6..16).contains(&x),
                _ => false,
            },
            // Body: M15 0V1H18V2H20V3H21V6H22V11H21V14H19V15H3V14H1V11H0V6H1V3H2V2H4V1H7V0H15Z
            PartKind::Body => match y {
                0 => (7..15).contains(&x),
                1 => (4..18).contains(&x),
                2 => (2..20).contains(&x),
                3..=5 => (1..21).contains(&x),
                6..=10 => (0..22).contains(&x),
                11..=13 => (1..21).contains(&x),
                14 => (3..19).contains(&x),
                _ => false,
            },
            // Tail: M0 8V7H6V6H8V5H9V4H8V1H9V0H11V1H12V2H13V7H12V8H11V9H9V10H4V9H1V8H0Z
            PartKind::Tail => match y {
                0 => (9..11).contains(&x),
                1 => (8..12).contains(&x),
                2..=3 => (8..13).contains(&x),
                4 => (9..13).contains(&x),
                5 => (8..13).contains(&x),
                6 => (6..13).contains(&x),
                7 => (0..12).contains(&x),
                8 => (1..11).contains(&x),
                9 => (4..9).contains(&x),
                _ => false,
            },
            // LegFl: translate(-6 -25) M6 29V26H7V25H10V26H11V28H12V31H13V32H14V35H13V36H9V35H8V31H7V29H6Z
            PartKind::LegFl => match y {
                0 => (1..4).contains(&x),
                1..=2 => (0..5).contains(&x),
                3 => (0..6).contains(&x),
                4..=5 => (1..6).contains(&x),
                6 => (2..7).contains(&x),
                7..=9 => (2..8).contains(&x),
                10 => (3..7).contains(&x),
                _ => false,
            },
            // LegFr: mirror of LegFl
            PartKind::LegFr => PartKind::LegFl.in_silhouette(7 - x, y),
            // LegRl/LegRr: M10 138V134H18V138H17V140H16V142H12V140H11V138H10Z
            PartKind::LegRl | PartKind::LegRr => match y {
                0..=3 => (0..8).contains(&x),
                4..=5 => (1..7).contains(&x),
                6..=7 => (2..6).contains(&x),
                _ => false,
            },
            // EarL: M0 7V4H1V2H2V1H3V0H4V2H5V3H6V7H5V8H1V7H0Z
            PartKind::EarL => match y {
                0 => x == 3,
                1 => (2..4).contains(&x),
                2 => (1..5).contains(&x),
                3 => (1..6).contains(&x),
                4..=6 => (0..6).contains(&x),
                7 => (1..5).contains(&x),
                _ => false,
            },
            // EarR: M1 3H0V7H1V8H4V7H5V2H4V1H3V0H2V1H1V3Z
            PartKind::EarR => match y {
                0 => x == 2,
                1 => (1..4).contains(&x),
                2 => (1..5).contains(&x),
                3..=6 => (0..5).contains(&x),
                7 => (1..4).contains(&x),
                _ => false,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Spot {
    pub x: i32,
    pub y: i32,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PatternData {
    #[serde(default)]
    pub selected_preset_id: Option<String>,
    #[serde(default = "default_base_color")]
    pub base_color: String,
    #[serde(default = "default_eye_color")]
    pub eye_color: String,
    #[serde(default = "default_eye_bg_color")]
    pub eye_bg_color: String,
    #[serde(default)]
    pub odd_eye: bool,
    #[serde(default = "default_eye_color")]
    pub eye_color_left: String,
    #[serde(default = "default_eye_color")]
    pub eye_color_right: String,
    #[serde(default)]
    pub head: Vec<Spot>,
    #[serde(default)]
    pub body: Vec<Spot>,
    #[serde(default)]
    pub tail: Vec<Spot>,
    #[serde(default)]
    pub leg_fl: Vec<Spot>,
    #[serde(default)]
    pub leg_fr: Vec<Spot>,
    #[serde(default)]
    pub leg_rl: Vec<Spot>,
    #[serde(default)]
    pub leg_rr: Vec<Spot>,
    #[serde(default)]
    pub ear_l: Vec<Spot>,
    #[serde(default)]
    pub ear_r: Vec<Spot>,
}

fn default_base_color() -> String {
    DEFAULT_BASE_COLOR.to_string()
}

fn default_eye_color() -> String {
    DEFAULT_EYE_COLOR.to_string()
}

fn default_eye_bg_color() -> String {
    DEFAULT_EYE_BG_COLOR.to_string()
}

impl Default for PatternData {
    fn default() -> Self {
        Self {
            selected_preset_id: Some("black-cat".to_string()),
            base_color: DEFAULT_BASE_COLOR.to_string(),
            eye_color: DEFAULT_EYE_COLOR.to_string(),
            eye_bg_color: DEFAULT_EYE_BG_COLOR.to_string(),
            odd_eye: false,
            eye_color_left: DEFAULT_EYE_COLOR.to_string(),
            eye_color_right: DEFAULT_EYE_COLOR.to_string(),
            head: Vec::new(),
            body: Vec::new(),
            tail: Vec::new(),
            leg_fl: Vec::new(),
            leg_fr: Vec::new(),
            leg_rl: Vec::new(),
            leg_rr: Vec::new(),
            ear_l: Vec::new(),
            ear_r: Vec::new(),
        }
    }
}

impl PatternData {
    pub fn spots(&self, part: PartKind) -> &[Spot] {
        match part {
            PartKind::Head => &self.head,
            PartKind::Body => &self.body,
            PartKind::Tail => &self.tail,
            PartKind::LegFl => &self.leg_fl,
            PartKind::LegFr => &self.leg_fr,
            PartKind::LegRl => &self.leg_rl,
            PartKind::LegRr => &self.leg_rr,
            PartKind::EarL => &self.ear_l,
            PartKind::EarR => &self.ear_r,
        }
    }

    pub fn spots_mut(&mut self, part: PartKind) -> &mut Vec<Spot> {
        match part {
            PartKind::Head => &mut self.head,
            PartKind::Body => &mut self.body,
            PartKind::Tail => &mut self.tail,
            PartKind::LegFl => &mut self.leg_fl,
            PartKind::LegFr => &mut self.leg_fr,
            PartKind::LegRl => &mut self.leg_rl,
            PartKind::LegRr => &mut self.leg_rr,
            PartKind::EarL => &mut self.ear_l,
            PartKind::EarR => &mut self.ear_r,
        }
    }

    pub fn set_spot(&mut self, part: PartKind, x: i32, y: i32, color: Option<&str>) {
        if !part.in_silhouette(x, y) {
            return;
        }
        let list = self.spots_mut(part);
        if let Some(pos) = list.iter().position(|s| s.x == x && s.y == y) {
            match color {
                Some(c) => list[pos].color = c.to_string(),
                None => {
                    list.remove(pos);
                }
            }
        } else if let Some(c) = color {
            list.push(Spot {
                x,
                y,
                color: c.to_string(),
            });
        }
    }

    /// Canonical signature used for dirty-state detection in the editor.
    pub fn normalized_signature(&self) -> String {
        let mut copy = self.clone();
        copy.selected_preset_id = None;
        for part in PartKind::ALL {
            let list = copy.spots_mut(*part);
            list.retain(|s| part.in_silhouette(s.x, s.y));
            list.sort_by(|a, b| a.y.cmp(&b.y).then(a.x.cmp(&b.x)).then(a.color.cmp(&b.color)));
        }
        serde_json::to_string(&copy).unwrap_or_default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomPreset {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    pub pattern: PatternData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomPresetsFile {
    pub version: u32,
    pub presets: Vec<CustomPreset>,
}

#[derive(Debug, Clone)]
pub enum PresetSource {
    Builtin,
    Custom,
}

#[derive(Debug, Clone)]
pub struct PatternPreset {
    pub id: String,
    pub label_en: String,
    pub label_ko: String,
    pub label_ja: String,
    pub source: PresetSource,
    pub pattern: PatternData,
    pub thumbnail_png: Option<&'static [u8]>,
}

impl PatternPreset {
    pub fn label(&self, lang: Language) -> &str {
        match lang {
            Language::En => &self.label_en,
            Language::Ko => &self.label_ko,
            Language::Ja => &self.label_ja,
        }
    }
}

pub fn load_builtin_presets() -> Vec<PatternPreset> {
    BUILTIN_PRESETS
        .iter()
        .filter_map(|asset| {
            let mut pattern: PatternData = serde_json::from_str(asset.json).ok()?;
            pattern.selected_preset_id = Some(asset.id.to_string());
            Some(PatternPreset {
                id: asset.id.to_string(),
                label_en: asset.label_en.to_string(),
                label_ko: asset.label_ko.to_string(),
                label_ja: asset.label_ja.to_string(),
                source: PresetSource::Builtin,
                pattern,
                thumbnail_png: Some(asset.thumbnail_png),
            })
        })
        .collect()
}

pub fn load_custom_presets(data_dir: &Path) -> Vec<CustomPreset> {
    let path = data_dir.join("custom-presets.json");
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(file) = serde_json::from_str::<CustomPresetsFile>(&raw) else {
        return Vec::new();
    };
    file.presets
}

pub fn save_custom_presets(data_dir: &Path, presets: &[CustomPreset]) -> std::io::Result<()> {
    let path = data_dir.join("custom-presets.json");
    write_json_atomic(
        &path,
        &CustomPresetsFile {
            version: 1,
            presets: presets.to_vec(),
        },
    )
}

pub fn load_active_pattern(data_dir: &Path) -> PatternData {
    let path = data_dir.join("pattern.json");
    if let Ok(raw) = fs::read_to_string(path) {
        if let Ok(pattern) = serde_json::from_str::<PatternData>(&raw) {
            return pattern;
        }
    }
    load_builtin_presets()
        .into_iter()
        .next()
        .map(|p| p.pattern)
        .unwrap_or_default()
}

pub fn save_active_pattern(data_dir: &Path, pattern: &PatternData) -> std::io::Result<()> {
    write_json_atomic(&data_dir.join("pattern.json"), pattern)
}

pub fn all_presets(data_dir: &Path) -> Vec<PatternPreset> {
    let mut list = load_builtin_presets();
    for preset in load_custom_presets(data_dir) {
        list.push(PatternPreset {
            id: preset.id,
            label_en: preset.name.clone(),
            label_ko: preset.name.clone(),
            label_ja: preset.name,
            source: PresetSource::Custom,
            pattern: preset.pattern,
            thumbnail_png: None,
        });
    }
    list
}

pub fn unique_custom_preset_name(base: &str, existing: &[CustomPreset]) -> String {
    let trimmed = base.trim();
    let base_name: String = if trimmed.is_empty() {
        "My preset".to_string()
    } else {
        trimmed.chars().take(60).collect()
    };
    let used: std::collections::HashSet<&str> = existing.iter().map(|p| p.name.as_str()).collect();
    if !used.contains(base_name.as_str()) {
        return base_name;
    }
    for i in 1..1000 {
        let candidate = format!("{base_name} ({i})");
        if !used.contains(candidate.as_str()) {
            return candidate.chars().take(60).collect();
        }
    }
    format!("{base_name}-{}", Uuid::new_v4().simple())
}

pub fn upsert_custom_preset(
    data_dir: &Path,
    id: Option<&str>,
    name: &str,
    pattern: PatternData,
) -> std::io::Result<CustomPreset> {
    let mut presets = load_custom_presets(data_dir);
    let now = Utc::now().to_rfc3339();
    let saved = if let Some(existing_id) = id {
        if let Some(item) = presets.iter_mut().find(|p| p.id == existing_id) {
            item.name = name.trim().chars().take(60).collect();
            item.updated_at = now;
            item.pattern = pattern;
            item.clone()
        } else {
            let p = CustomPreset {
                id: format!("custom-{}", Uuid::new_v4().simple()),
                name: unique_custom_preset_name(name, &presets),
                created_at: now.clone(),
                updated_at: now,
                pattern,
            };
            presets.push(p.clone());
            p
        }
    } else {
        let p = CustomPreset {
            id: format!("custom-{}", Uuid::new_v4().simple()),
            name: unique_custom_preset_name(name, &presets),
            created_at: now.clone(),
            updated_at: now,
            pattern,
        };
        presets.push(p.clone());
        p
    };
    save_custom_presets(data_dir, &presets)?;
    Ok(saved)
}

pub fn delete_custom_preset(data_dir: &Path, id: &str) -> std::io::Result<()> {
    let mut presets = load_custom_presets(data_dir);
    presets.retain(|p| p.id != id);
    save_custom_presets(data_dir, &presets)
}

pub fn rename_custom_preset(data_dir: &Path, id: &str, name: &str) -> std::io::Result<bool> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Ok(false);
    }
    let mut presets = load_custom_presets(data_dir);
    let Some(item) = presets.iter_mut().find(|p| p.id == id) else {
        return Ok(false);
    };
    item.name = trimmed.chars().take(60).collect();
    item.updated_at = Utc::now().to_rfc3339();
    save_custom_presets(data_dir, &presets)?;
    Ok(true)
}

pub fn export_custom_presets(path: &Path, presets: &[CustomPreset]) -> std::io::Result<()> {
    write_json_atomic(
        path,
        &CustomPresetsFile {
            version: 1,
            presets: presets.to_vec(),
        },
    )
}

pub fn import_custom_presets_from_file(
    data_dir: &Path,
    file_path: &Path,
) -> std::io::Result<Vec<CustomPreset>> {
    let raw = fs::read_to_string(file_path)?;
    let value: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

    let incoming: Vec<serde_json::Value> = if let Some(arr) = value.get("presets").and_then(|v| v.as_array()) {
        arr.clone()
    } else if let Some(single) = value.get("preset") {
        vec![single.clone()]
    } else {
        return Ok(Vec::new());
    };

    let mut existing = load_custom_presets(data_dir);
    let now = Utc::now().to_rfc3339();
    let mut imported = Vec::new();
    for item in incoming {
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("My preset");
        let pattern: PatternData = item
            .get("pattern")
            .cloned()
            .and_then(|p| serde_json::from_value(p).ok())
            .unwrap_or_default();
        let saved = CustomPreset {
            id: format!("custom-{}", Uuid::new_v4().simple()),
            name: unique_custom_preset_name(name, &existing),
            created_at: now.clone(),
            updated_at: now.clone(),
            pattern,
        };
        existing.push(saved.clone());
        imported.push(saved);
    }
    if !imported.is_empty() {
        save_custom_presets(data_dir, &existing)?;
    }
    Ok(imported)
}

pub fn parse_hex_rgb(hex: &str) -> [u8; 3] {
    let s = hex.trim().trim_start_matches('#');
    if s.len() != 6 {
        return [0x1a, 0x1a, 0x1a];
    }
    let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0x1a);
    let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0x1a);
    let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0x1a);
    [r, g, b]
}

pub fn rgb_to_hex(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

pub fn brightness(hex: &str) -> f32 {
    let [r, g, b] = parse_hex_rgb(hex);
    (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0
}

pub fn spot_map(spots: &[Spot]) -> BTreeMap<(i32, i32), &str> {
    spots.iter().map(|s| ((s.x, s.y), s.color.as_str())).collect()
}

pub fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp: PathBuf = path.with_extension(format!("json.{}.tmp", std::process::id()));
    let json = serde_json::to_string_pretty(value)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    fs::write(&tmp, format!("{json}\n"))?;
    fs::rename(&tmp, path)?;
    Ok(())
}
