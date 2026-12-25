//! Self-contained compile-time embedded assets for Comnyang / iMew.
//! Zero runtime disk reads and zero dependency on root JS/Node files.

pub const APP_ICON_PNG: &[u8] = include_bytes!("../assets/comnyang-logo.png");

pub const SOUND_MEOW: &[u8] = include_bytes!("../assets/sound/meow.m4a");
pub const SOUND_MEOW_ALERT: &[u8] = include_bytes!("../assets/sound/meow-alert.m4a");
pub const SOUND_PURRING: &[u8] = include_bytes!("../assets/sound/purring.m4a");

pub struct BuiltinPresetAsset {
    pub id: &'static str,
    pub label_en: &'static str,
    pub label_ko: &'static str,
    pub label_ja: &'static str,
    /// Original filename preserved verbatim (including `rusian-blue.json`).
    #[allow(dead_code)]
    pub filename: &'static str,
    pub json: &'static str,
    pub thumbnail_png: &'static [u8],
}

pub const BUILTIN_PRESETS: &[BuiltinPresetAsset] = &[
    BuiltinPresetAsset {
        id: "black-cat",
        label_en: "Black cat",
        label_ko: "검은냥이",
        label_ja: "黒ねこ",
        filename: "black-cat.json",
        json: include_str!("../assets/patterns/black-cat.json"),
        thumbnail_png: include_bytes!("../assets/img/presets/black.png"),
    },
    BuiltinPresetAsset {
        id: "white-cat",
        label_en: "White cat",
        label_ko: "하얀냥이",
        label_ja: "白ねこ",
        filename: "white-cat.json",
        json: include_str!("../assets/patterns/white-cat.json"),
        thumbnail_png: include_bytes!("../assets/img/presets/white.png"),
    },
    BuiltinPresetAsset {
        id: "cheese-cat",
        label_en: "Cheese cat",
        label_ko: "치즈냥이",
        label_ja: "茶トラ",
        filename: "cheese-cat.json",
        json: include_str!("../assets/patterns/cheese-cat.json"),
        thumbnail_png: include_bytes!("../assets/img/presets/orange.png"),
    },
    BuiltinPresetAsset {
        id: "siamese-cat",
        label_en: "Siamese cat",
        label_ko: "샴고양이",
        label_ja: "シャムねこ",
        filename: "siamese-cat.json",
        json: include_str!("../assets/patterns/siamese-cat.json"),
        thumbnail_png: include_bytes!("../assets/img/presets/siamese.png"),
    },
    BuiltinPresetAsset {
        id: "mackerel-tabby",
        label_en: "Mackerel tabby",
        label_ko: "고등어냥이",
        label_ja: "サバトラ",
        filename: "mackerel-tabby.json",
        json: include_str!("../assets/patterns/mackerel-tabby.json"),
        thumbnail_png: include_bytes!("../assets/img/presets/mackerel.png"),
    },
    BuiltinPresetAsset {
        id: "calico-cat",
        label_en: "Calico cat",
        label_ko: "삼색냥이",
        label_ja: "三毛ねこ",
        filename: "calico-cat.json",
        json: include_str!("../assets/patterns/calico-cat.json"),
        thumbnail_png: include_bytes!("../assets/img/presets/calico.png"),
    },
    BuiltinPresetAsset {
        id: "russian-blue",
        label_en: "Russian Blue",
        label_ko: "러시안블루",
        label_ja: "ロシアンブルー",
        filename: "rusian-blue.json",
        json: include_str!("../assets/patterns/rusian-blue.json"),
        thumbnail_png: include_bytes!("../assets/img/presets/rusian-blue.png"),
    },
];
