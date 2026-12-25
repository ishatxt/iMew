//! Exact 1:1 software pixel-grid SVG rasterizer for Comnyang / iMew.
//! Reproduces every original SVG (`cat-idle-follow-v2.svg`, `press-left.svg`, `press-right.svg`,
//! `scroll-unroll.svg`, `jump-start.svg`, `jump-ing.svg`, `stretch-pose-default.svg`,
//! `stretch-start.svg`, `stretch-end.svg`, and `heart.svg`) with:
//! - Unified 1px silhouette dilation (`feMorphology operator="dilate" radius="1"`) and zero internal seams
//! - Exact `data-patch-frame` scaling and silhouette clipping for every pattern spot
//! - Exact 2D affine transform stack (`translate`, `rotate`, `scale`) via inverse-mapped point-in-polygon
//! - Exact typing heat (red) and stretch rest (green) fur/whisker overlays
//! - Exact keyframes for breathing, tail sway, ear twitch, whisker flex, blink, purring, hunting,
//!   paw alternation, paper roll unroll + speed lines, jump arms/legs + chevron eyes, and stretch shiver.

use std::collections::BTreeMap;
use std::f32::consts::PI;

use eframe::egui::{Color32, ColorImage};

use crate::presets::{parse_hex_rgb, PartKind, PatternData};
use crate::state::{AppState, CatPose, STRETCH_DURATION};

// ── Shared component SVG paths (`renderer/renderer.js` & `workspace/assets/svg/`) ──
const EAR_LEFT_PATH: &str = "M0 7V4H1V2H2V1H3V0H4V2H5V3H6V7H5V8H1V7H0Z";
const EAR_RIGHT_PATH: &str = "M1 3H0V7H1V8H4V7H5V2H4V1H3V0H2V1H1V3Z";
const TAIL_PATH: &str = "M0 8V7H6V6H8V5H9V4H8V1H9V0H11V1H12V2H13V7H12V8H11V9H9V10H4V9H1V8H0Z";

// ── Idle (`svg/cat-idle-follow-v2.svg`) ──
const IDLE_BODY_PATH: &str =
    "M15 0V1H18V2H20V3H21V6H22V11H21V14H19V15H3V14H1V11H0V6H1V3H2V2H4V1H7V0H15Z";
const IDLE_HEAD_PATH: &str =
    "M4 3H2V5H1V7H0V12H1V16H3V17H4V18H6V19H16V18H18V17H19V16H20V15H21V12H22V8H21V5H20V4H19V3H17V2H15V1H7V2H4V3Z";
const IDLE_LEG_FL_PATH: &str =
    "M6 29V26H7V25H10V26H11V28H12V31H13V32H14V35H13V36H9V35H8V31H7V29H6Z";
const IDLE_LEG_FR_PATH: &str =
    "M23 29V26H22V25H19V26H18V28H17V31H16V32H15V35H16V36H20V35H21V31H22V29H23Z";

// ── Press (`svg/press-left.svg` & `svg/press-right.svg`) ──
const PRESS_HEAD_PATH: &str =
    "M13 9H11V11H10V13H9V18H10V22H12V23H13V24H15V25H25V24H27V23H28V22H29V21H30V18H31V14H30V11H29V10H28V9H26V8H24V7H16V8H13V9Z";
const PRESS_BODY_PATH: &str =
    "M33 15V14H31V13H24.5H18V16H15V17H14V20.5H15V23.5H16V24.5H17V25.5H18V26.5H20.5V27.5H21.5V36.5H39V23H38V20H37V18H36V17H35V16H34V15H33Z";
const PRESS_L_LEG_FL: &str =
    "M12 30V21H13V20H14V19H17V20H18V21H19V32.5H18V36H17V37H16V38H10V34H11V30H12Z";
const PRESS_L_LEG_FR: &str =
    "M24 30H25V21.5H26V17H27V16H31V17H32V18H33V25H32V27H31V29.5V32.5H30V34H25V33H24V30Z";
const PRESS_R_LEG_FL: &str =
    "M12 25V16H13V15H14V14H17V15H18V16H19V27.5H18V31H17V32H16V33H10V29H11V25H12Z";
const PRESS_R_LEG_FR: &str =
    "M23 36H24V27.5H25V23H26V22H30V23H31V24H32V31H31V33H30V35.5V38.5H29V40H24V39H23V36Z";

const KB_LEFT_DOWN_TOP: &str =
    "M4 33V32H5V31H18V32H19V35H18V38H17V40H16V42H1V41H0V39H1V37H2V35H3V33H4Z";
const KB_LEFT_DOWN_FRONT: &str = "M0 41H1V42H16V44H15H2V43H1V42H0V41Z";
const KB_LEFT_DOWN_SIDE: &str =
    "M16 44H15V42H16V40H17V38H18V35H19V33H20V35.5H19V38.5H18V41H17V43H16V44Z";
const KB_RIGHT_UP_TOP: &str =
    "M24 29V28H25V27H38V28H39V31H38V34H37V36H36V38H21V37H20V35H21V33H22V31H23V29H24Z";
const KB_RIGHT_UP_FRONT: &str = "M20 37H21V38H36V44H35H22V43H21V42H20V37Z";
const KB_RIGHT_UP_SIDE: &str =
    "M36 44H35V42H36V36H37V34H38V31H39V29H40V35.5H39V38.5H38V41H37V43H36V44Z";
const KB_RIGHT_DOWN_TOP: &str =
    "M24 33V32H25V31H38V32H39V35H38V38H37V40H36V42H21V41H20V39H21V37H22V35H23V33H24Z";
const KB_RIGHT_DOWN_FRONT: &str = "M20 41H21V42H36V44H35H22V43H21V42H20V41Z";
const KB_RIGHT_DOWN_SIDE: &str =
    "M36 44H35V42H36V40H37V38H38V35H39V33H40V35.5H39V38.5H38V41H37V43H36V44Z";
const KB_LEFT_UP_TOP: &str =
    "M4 29V28H5V27H18V28H19V31H18V34H17V36H16V38H1V37H0V35H1V33H2V31H3V29H4Z";
const KB_LEFT_UP_FRONT: &str = "M0 37H1V38H16V44H15H2V43H1V42H0V37Z";
const KB_LEFT_UP_SIDE: &str =
    "M16 44H15V42H16V36H17V34H18V31H19V29H20V35.5H19V38.5H18V41H17V43H16V44Z";

// ── Scroll (`svg/scroll-unroll.svg`) ──
const SCROLL_ROLL_PATH: &str =
    "M13 13H3V14H2V15H1V22H2V23H3V24H4V25H13V24H14V22H15V21H16V17H15V15H14V14H13V13Z";
const SCROLL_STRIP_PATH: &str = "M13 13H5V15H6V16H7V17H8V45.5H16V17H15V15H14V14H13V13Z";
const SCROLL_BODY_PATH: &str =
    "M23 36V26H24V25H26V24H27V22H35V23H36V24H38V26H39V30H40V34H41V40H40V41H34V42H28V41H23V40H22V36H23Z";
const SCROLL_HEAD_PATH: &str =
    "M24 10H22V12H21V14H20V19H21V23H23V24H24V25H26V26H36V25H38V24H39V23H40V22H41V19H42V15H41V12H40V11H39V10H37V9H35V8H27V9H24V10Z";
const SCROLL_LEG_RL: &str = "M22 42V38H30V42H29V44H28V46H24V44H23V42H22Z";
const SCROLL_LEG_RR: &str = "M34 42V38H42V42H41V44H40V46H36V44H35V42H34Z";
const SCROLL_LEG_FL: &str =
    "M28 36L28 26L29 26V25L32 25V26L33 26L33 38.5H32V42H31V43H30V44H26L26 40H27L27 36H28Z";
const SCROLL_LEG_FR: &str =
    "M29 37L29 27L30 27V26L33 26V27L34 27L34 39.5H33V43H32V44H31V45H27L27 41H28L28 37H29Z";

// ── Jump (`svg/jump-start.svg` & `svg/jump-ing.svg`) ──
const JUMP_S_HEAD: &str =
    "M13 18H11V20H10V22H9V27H10V31H12V32H13V33H15V34H25V33H27V32H28V31H29V30H30V27H31V23H30V20H29V19H28V18H26V17H24V16H16V17H13V18Z";
const JUMP_S_BODY: &str = "M13 32H27V34H28V44H29V50H30V55H10V50H11V44H12V34H13V32Z";
const JUMP_S_LEG_RL: &str = "M10 56V52H18V56H17V58H16V60H12V58H11V56H10Z";
const JUMP_S_LEG_RR: &str = "M22 56V52H30V56H29V58H28V60H24V58H23V56H22Z";
const JUMP_S_LEG_FL: &str =
    "M12 48H11L11 38H12L12 37L13 37V36L16 36L16 48H15V49H12L12 48Z";
const JUMP_S_LEG_FR: &str =
    "M28 48H29L29 38H28V37L27 37V36L24 36L24 48H25V49H28V48Z";

const JUMP_I_HEAD: &str =
    "M13 7H11V9H10V11H9V16H10V20H12V21H13V22H15V23H25V22H27V21H28V20H29V19H30V16H31V12H30V9H29V8H28V7H26V6H24V5H16V6H13V7Z";
const JUMP_I_BODY: &str = "M13 21H27V23H28V33H29V40.5H30V45.5H10V40.5H11V33H12V23H13V21Z";
const JUMP_I_LEG_RL: &str = "M10 46V42H18V46H17V48H16V50H12V48H11V46H10Z";
const JUMP_I_LEG_RR: &str = "M22 46V42H30V46H29V48H28V50H24V48H23V46H22Z";
const JUMP_I_LEG_FL: &str =
    "M11 37H10L10 27H11L11 26L12 26V25L15 25L15 37H14V38H11L11 37Z";
const JUMP_I_LEG_FR: &str =
    "M29 37H30L30 27H29V26L28 26V25L25 25L25 37H26V38H29V37Z";

// ── Break Stretch Pose (`svg/stretch-pose-default.svg`) ──
const STRETCH_P_HEAD: &str =
    "M8 17H6V19H5V21H4V26H5V30H7V31H8V32H10V33H20V32H22V31H23V30H24V29H25V26H26V22H25V19H24V18H23V17H21V16H19V15H11V16H8V17Z";
const STRETCH_P_BODY: &str =
    "M14 30V25.5H15V23.5H16H17V22H20V21H22V20H24V19H26V18H27H28V17H29V16H30H31V15H33V14H38V15H40V16H41H42V18H43V20H44V26H43V28H42V29H41V31H40V32H38V33H36H35H34H33V34H32V35H30V34H26H23H22H18H17H15V30H14Z";
const STRETCH_P_LEG_RL: &str =
    "M34 37V27V26H33V25H28V26H27V27H26V31H27V33H28V37H27V39H26V41H27V42H31V41H32V40H33V37H34Z";
const STRETCH_P_LEG_RR: &str =
    "M42 37V27V26H41V25H36V26H35V27H34V31H35V33H36V37H35V39H34V41H35V42H39V41H40V40H41V37H42Z";
const STRETCH_P_LEG_FL_A: &str = "M9 37.1724L9 22H16L16 37.1724H9Z";
const STRETCH_P_LEG_FL_B: &str =
    "M9 36V34H16V38.5H15V42H14V43H13V44H7L7 40H8V36H9Z";
const STRETCH_P_LEG_FR_A: &str = "M18 37.1724V22H25L25 37.1724H18Z";
const STRETCH_P_LEG_FR_B: &str =
    "M18 36V34H25V38.5H24V42H23V43H22V44H16V40H17V36H18Z";

// ── Drag Stretch (`svg/stretch-start.svg` ↔ `svg/stretch-end.svg`) ──
const DRAG_HEAD: &str =
    "M13 8H11V10H10V12H9V17H10V21H12V22H13V23H15V24H25V23H27V22H28V21H29V20H30V17H31V13H30V10H29V9H28V8H26V7H24V6H16V7H13V8Z";
const DRAG_LEG_FL_S: &str = "M11 26H13V31H12V34H11V37H9V32H10V28H11V26Z";
const DRAG_LEG_FR_S: &str = "M29 26H27V31H28V34H29V37H31V32H30V28H29V26Z";
const DRAG_LEG_RL_E: &str = "M10 138V134H18V138H17V140H16V142H12V140H11V138H10Z";
const DRAG_LEG_RR_E: &str = "M22 138V134H30V138H29V140H28V142H24V140H23V138H22Z";

// (x, start_y, start_w, start_h, end_x, end_y, end_w, end_h)
const DRAG_SPINE_RECTS: &[(f32, f32, f32, f32, f32, f32, f32, f32)] = &[
    (13.0, 22.0, 14.0, 3.0, 14.0, 22.0, 12.0, 6.0),
    (12.0, 24.0, 16.0, 3.0, 13.0, 27.0, 14.0, 6.0),
    (12.0, 26.0, 16.0, 3.0, 12.0, 32.0, 16.0, 9.0),
    (12.0, 28.0, 16.0, 3.0, 13.0, 40.0, 14.0, 9.0),
    (12.0, 30.0, 16.0, 3.0, 14.0, 48.0, 12.0, 9.0),
    (12.0, 32.0, 16.0, 3.0, 14.0, 56.0, 12.0, 9.0),
    (11.0, 34.0, 18.0, 3.0, 14.0, 64.0, 12.0, 9.0),
    (11.0, 36.0, 18.0, 3.0, 14.0, 72.0, 12.0, 9.0),
    (11.0, 38.0, 18.0, 3.0, 14.0, 80.0, 12.0, 9.0),
    (11.0, 40.0, 18.0, 3.0, 13.0, 88.0, 14.0, 9.0),
    (11.0, 42.0, 18.0, 3.0, 13.0, 96.0, 14.0, 9.0),
    (11.0, 44.0, 18.0, 3.0, 12.0, 104.0, 16.0, 9.0),
    (11.0, 46.0, 18.0, 3.0, 11.0, 112.0, 18.0, 9.0),
    (10.0, 48.0, 20.0, 3.0, 10.0, 120.0, 20.0, 9.0),
    (10.0, 50.0, 20.0, 3.0, 10.0, 128.0, 20.0, 9.0),
];

/// Exact 8×6 heart pixel art from `workspace/assets/svg/heart.svg` rendered at 2× (`16×12`).
pub fn build_heart_image() -> ColorImage {
    let w = 16usize;
    let h = 12usize;
    let red = Color32::from_rgb(0xFF, 0x10, 0x10);
    let mut pixels = vec![Color32::TRANSPARENT; w * h];
    let pts = parse_svg_path(
        "M0 2V3H0.5V4H1.5V5H3V6H5V5H6.5V4H7.5V3H8V2H7.5V1H6.5V0H5V1H3V0H1.5V1H0.5V2H0Z",
    );
    for y in 0..h {
        for x in 0..w {
            if point_in_poly((x as f32 + 0.5) * 0.5, (y as f32 + 0.5) * 0.5, &pts) {
                pixels[y * w + x] = red;
            }
        }
    }
    ColorImage {
        size: [w, h],
        pixels,
    }
}

/// Output frame produced by `render_cat_frame`.
pub struct RenderedCat {
    pub image: ColorImage,
    /// Aspect ratio `width / height` of the rendered viewBox.
    pub aspect: f32,
    /// Width multiplier relative to `cat_size` matching `renderer/styles.css`.
    pub width_mult: f32,
    /// Vertical offset in logical px (e.g., jump arc).
    pub offset_y: f32,
    /// Vertical offset for the speech bubble during jump.
    pub bubble_jump_y: f32,
    /// True when the SVG uses a wide horizontal frame (`stretch-pose-default`).
    pub is_stretch_pose: bool,
    /// True when rendering the vertical long-cat drag sprite (`stretch-end`).
    pub is_drag_stretch: bool,
}

/// Exact jump keyframe table ported verbatim from `renderer/renderer.js` lines 2935–2949.
pub fn jump_offsets_for_elapsed_ms(elapsed_ms: u64) -> (f32, f32) {
    let frames: &[(u64, f32, f32)] = &[
        (0, 0.0, 0.0),
        (140, 0.0, 0.0),
        (300, -16.0, -18.0),
        (500, -26.0, -26.0),
        (660, -24.0, -24.0),
        (860, -5.0, -8.0),
        (1040, 0.0, 0.0),
        (1240, -16.0, -18.0),
        (1440, -26.0, -26.0),
        (1600, -24.0, -24.0),
        (1800, -5.0, -8.0),
        (1980, 0.0, 0.0),
    ];
    let mut jy = 0.0;
    let mut by = 0.0;
    for &(delay, y, b) in frames {
        if elapsed_ms >= delay {
            jy = y;
            by = b;
        }
    }
    (jy, by)
}

/// Renders the current cat pose to a crisp integer-resolution `ColorImage`.
pub fn render_cat_frame(state: &AppState, time_sec: f64) -> RenderedCat {
    let base_rgb = parse_hex_rgb(&state.pattern.base_color);
    let base_color = Color32::from_rgb(base_rgb[0], base_rgb[1], base_rgb[2]);
    let lum = (0.299 * base_rgb[0] as f32
        + 0.587 * base_rgb[1] as f32
        + 0.114 * base_rgb[2] as f32)
        / 255.0;
    let outline_color = if lum > 0.5 {
        Color32::BLACK
    } else {
        Color32::WHITE
    };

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

    let palette = Palette {
        base: base_color,
        outline: outline_color,
        eye_bg,
        eye_l,
        eye_r,
    };

    // Heat / cooling tint matches `renderer/renderer.js` `heatTick`
    let heat_overlay = if state.stretching_heat > 0.005 {
        Some((
            [60u8, 180, 90],
            (state.stretching_heat * 0.42).clamp(0.0, 0.42),
        ))
    } else if state.current_heat > 0.005 {
        Some((
            [220u8, 40, 40],
            (state.current_heat * 0.70).clamp(0.0, 0.70),
        ))
    } else {
        None
    };

    let spot_maps = SpotLookup::new(&state.pattern);

    match state.pose {
        CatPose::DragStretch => {
            let t = state.drag_stretch_t.clamp(-0.22, 1.0);
            let mut cv = PixelCanvas::new(-20.0, 0.0, 80, 148);
            render_drag_stretch(&mut cv, t, &palette, &spot_maps);
            cv.apply_heat_overlay(heat_overlay);
            cv.apply_unified_outline(palette.outline);
            RenderedCat {
                image: cv.into_color_image(),
                aspect: 80.0 / 148.0,
                width_mult: 1.5,
                offset_y: 0.0,
                bubble_jump_y: 0.0,
                is_stretch_pose: false,
                is_drag_stretch: true,
            }
        }
        CatPose::StretchPose => {
            let progress = state
                .stretch_started_at
                .map(|s| (s.elapsed().as_secs_f32() / STRETCH_DURATION.as_secs_f32()).clamp(0.0, 1.0))
                .unwrap_or(0.0);
            let mut cv = PixelCanvas::new(-10.0, -2.0, 72, 56);
            render_stretch_pose(&mut cv, progress, &palette, &spot_maps);
            cv.apply_heat_overlay(heat_overlay);
            cv.apply_unified_outline(palette.outline);
            RenderedCat {
                image: cv.into_color_image(),
                aspect: 72.0 / 56.0,
                width_mult: 1.38,
                offset_y: 0.0,
                bubble_jump_y: 0.0,
                is_stretch_pose: true,
                is_drag_stretch: false,
            }
        }
        CatPose::PressLeft | CatPose::PressRight => {
            let mut cv = PixelCanvas::new(-2.0, -2.0, 50, 50);
            render_press(
                &mut cv,
                state.pose == CatPose::PressLeft,
                &palette,
                &spot_maps,
            );
            cv.apply_heat_overlay(heat_overlay);
            cv.apply_unified_outline(palette.outline);
            RenderedCat {
                image: cv.into_color_image(),
                aspect: 1.0,
                width_mult: 0.98,
                offset_y: 0.0,
                bubble_jump_y: 0.0,
                is_stretch_pose: false,
                is_drag_stretch: false,
            }
        }
        CatPose::Scroll => {
            let mut cv = PixelCanvas::new(0.0, 0.0, 50, 50);
            let scroll_elapsed = state
                .scroll_until
                .map(|u| {
                    let rem = u.saturating_duration_since(std::time::Instant::now()).as_secs_f32();
                    (0.52 - rem).max(0.0)
                })
                .unwrap_or(0.0);
            // Background paper roll + unrolling strip drawn *outside* cat-outline filter
            let mut bg = PixelCanvas::new(0.0, 0.0, 50, 50);
            render_scroll_paper(&mut bg, scroll_elapsed);
            render_scroll_cat(&mut cv, time_sec, &palette, &spot_maps);
            cv.apply_heat_overlay(heat_overlay);
            cv.apply_unified_outline(palette.outline);
            bg.composite_over(&cv);
            render_scroll_speed_lines(&mut bg, time_sec);
            RenderedCat {
                image: bg.into_color_image(),
                aspect: 1.0,
                width_mult: 0.98,
                offset_y: 0.0,
                bubble_jump_y: 0.0,
                is_stretch_pose: false,
                is_drag_stretch: false,
            }
        }
        CatPose::JumpStart | CatPose::JumpIng => {
            let elapsed_ms = state
                .jump_started_at
                .map(|s| s.elapsed().as_millis() as u64)
                .unwrap_or(0);
            let (jy, by) = jump_offsets_for_elapsed_ms(elapsed_ms);
            let mut cv = PixelCanvas::new(0.0, 0.0, 40, 62);
            render_jump(
                &mut cv,
                state.pose == CatPose::JumpIng,
                time_sec,
                &palette,
                &spot_maps,
            );
            cv.apply_heat_overlay(heat_overlay);
            cv.apply_unified_outline(palette.outline);
            RenderedCat {
                image: cv.into_color_image(),
                aspect: 40.0 / 62.0,
                width_mult: 1.12,
                offset_y: jy,
                bubble_jump_y: by,
                is_stretch_pose: false,
                is_drag_stretch: false,
            }
        }
        CatPose::Idle | CatPose::Hunting => {
            let mut cv = PixelCanvas::new(-8.0, -10.0, 50, 50);
            render_idle(&mut cv, state, time_sec, &palette, &spot_maps);
            cv.apply_heat_overlay(heat_overlay);
            cv.apply_unified_outline(palette.outline);
            RenderedCat {
                image: cv.into_color_image(),
                aspect: 1.0,
                width_mult: 1.0,
                offset_y: 0.0,
                bubble_jump_y: 0.0,
                is_stretch_pose: false,
                is_drag_stretch: false,
            }
        }
    }
}

struct Palette {
    base: Color32,
    outline: Color32,
    eye_bg: Color32,
    eye_l: Color32,
    eye_r: Color32,
}

struct SpotLookup<'a> {
    maps: [BTreeMap<(i32, i32), &'a str>; 9],
}

impl<'a> SpotLookup<'a> {
    fn new(pattern: &'a PatternData) -> Self {
        let to_map = |part: PartKind| -> BTreeMap<(i32, i32), &'a str> {
            pattern
                .spots(part)
                .iter()
                .map(|s| ((s.x, s.y), s.color.as_str()))
                .collect()
        };
        Self {
            maps: [
                to_map(PartKind::Head),
                to_map(PartKind::Body),
                to_map(PartKind::Tail),
                to_map(PartKind::LegFl),
                to_map(PartKind::LegFr),
                to_map(PartKind::LegRl),
                to_map(PartKind::LegRr),
                to_map(PartKind::EarL),
                to_map(PartKind::EarR),
            ],
        }
    }

    fn get(&self, part: PartKind, x: i32, y: i32) -> Option<Color32> {
        let idx = match part {
            PartKind::Head => 0,
            PartKind::Body => 1,
            PartKind::Tail => 2,
            PartKind::LegFl => 3,
            PartKind::LegFr => 4,
            PartKind::LegRl => 5,
            PartKind::LegRr => 6,
            PartKind::EarL => 7,
            PartKind::EarR => 8,
        };
        self.maps[idx].get(&(x, y)).map(|hex| {
            let [r, g, b] = parse_hex_rgb(hex);
            Color32::from_rgb(r, g, b)
        })
    }
}

/// 2D affine matrix `[a, b, c, d, tx, ty]` mapping `(x, y)` to `(a*x + c*y + tx, b*x + d*y + ty)`.
#[derive(Clone, Copy)]
struct Mat2D {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    tx: f32,
    ty: f32,
}

impl Mat2D {
    fn identity() -> Self {
        Self {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 0.0,
            ty: 0.0,
        }
    }

    fn translate(x: f32, y: f32) -> Self {
        Self {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: x,
            ty: y,
        }
    }

    fn scale(sx: f32, sy: f32) -> Self {
        Self {
            a: sx,
            b: 0.0,
            c: 0.0,
            d: sy,
            tx: 0.0,
            ty: 0.0,
        }
    }

    fn rotate_deg(deg: f32) -> Self {
        let rad = deg * PI / 180.0;
        let (s, c) = rad.sin_cos();
        Self {
            a: c,
            b: s,
            c: -s,
            d: c,
            tx: 0.0,
            ty: 0.0,
        }
    }

    fn then(self, next: Mat2D) -> Mat2D {
        // Applies `next` first, then `self` (matches SVG transform list order `T1 T2`).
        Mat2D {
            a: self.a * next.a + self.c * next.b,
            b: self.b * next.a + self.d * next.b,
            c: self.a * next.c + self.c * next.d,
            d: self.b * next.c + self.d * next.d,
            tx: self.a * next.tx + self.c * next.ty + self.tx,
            ty: self.b * next.tx + self.d * next.ty + self.ty,
        }
    }

    fn rotate_around(deg: f32, ox: f32, oy: f32) -> Self {
        Self::translate(ox, oy)
            .then(Self::rotate_deg(deg))
            .then(Self::translate(-ox, -oy))
    }

    fn scale_around(sx: f32, sy: f32, ox: f32, oy: f32) -> Self {
        Self::translate(ox, oy)
            .then(Self::scale(sx, sy))
            .then(Self::translate(-ox, -oy))
    }

    fn apply(self, x: f32, y: f32) -> (f32, f32) {
        (
            self.a * x + self.c * y + self.tx,
            self.b * x + self.d * y + self.ty,
        )
    }

    fn inverse(self) -> Option<Mat2D> {
        let det = self.a * self.d - self.b * self.c;
        if det.abs() < 1e-6 {
            return None;
        }
        let inv = 1.0 / det;
        let a = self.d * inv;
        let b = -self.b * inv;
        let c = -self.c * inv;
        let d = self.a * inv;
        let tx = -(a * self.tx + c * self.ty);
        let ty = -(b * self.tx + d * self.ty);
        Some(Mat2D { a, b, c, d, tx, ty })
    }
}

struct PixelCanvas {
    vb_x: f32,
    vb_y: f32,
    w: usize,
    h: usize,
    pixels: Vec<Color32>,
    /// True where cat fur or whiskers were drawn (receives heat/cool tint overlay).
    heat_mask: Vec<bool>,
}

impl PixelCanvas {
    fn new(vb_x: f32, vb_y: f32, w: usize, h: usize) -> Self {
        Self {
            vb_x,
            vb_y,
            w,
            h,
            pixels: vec![Color32::TRANSPARENT; w * h],
            heat_mask: vec![false; w * h],
        }
    }

    fn set_px(&mut self, ix: i32, iy: i32, col: Color32, heat: bool) {
        if ix < 0 || iy < 0 || ix >= self.w as i32 || iy >= self.h as i32 {
            return;
        }
        let idx = iy as usize * self.w + ix as usize;
        self.pixels[idx] = col;
        if heat {
            self.heat_mask[idx] = true;
        } else if col.a() == 255 {
            self.heat_mask[idx] = false;
        }
    }

    fn blend_px(&mut self, ix: i32, iy: i32, col: Color32) {
        if ix < 0 || iy < 0 || ix >= self.w as i32 || iy >= self.h as i32 {
            return;
        }
        let idx = iy as usize * self.w + ix as usize;
        let dst = self.pixels[idx];
        let sa = col.a() as f32 / 255.0;
        let da = dst.a() as f32 / 255.0;
        let oa = sa + da * (1.0 - sa);
        if oa < 0.001 {
            return;
        }
        let r = (col.r() as f32 * sa + dst.r() as f32 * da * (1.0 - sa)) / oa;
        let g = (col.g() as f32 * sa + dst.g() as f32 * da * (1.0 - sa)) / oa;
        let b = (col.b() as f32 * sa + dst.b() as f32 * da * (1.0 - sa)) / oa;
        self.pixels[idx] = Color32::from_rgba_unmultiplied(
            r.round().clamp(0.0, 255.0) as u8,
            g.round().clamp(0.0, 255.0) as u8,
            b.round().clamp(0.0, 255.0) as u8,
            (oa * 255.0).round().clamp(0.0, 255.0) as u8,
        );
    }

    fn fill_poly(&mut self, pts: &[[f32; 2]], xf: Mat2D, col: Color32, heat: bool) {
        self.fill_poly_with_fn(pts, xf, heat, &|_, _| col);
    }

    fn fill_part(
        &mut self,
        pts: &[[f32; 2]],
        xf: Mat2D,
        part: PartKind,
        frame: (f32, f32, f32, f32),
        base: Color32,
        spots: &SpotLookup<'_>,
    ) {
        let (fox, foy, fcw, fch) = frame;
        self.fill_poly_with_fn(pts, xf, true, &|lx, ly| {
            let sx = ((lx - fox) / fcw).floor() as i32;
            let sy = ((ly - foy) / fch).floor() as i32;
            spots.get(part, sx, sy).unwrap_or(base)
        });
    }

    fn fill_poly_with_fn(
        &mut self,
        pts: &[[f32; 2]],
        xf: Mat2D,
        heat: bool,
        color_at: &dyn Fn(f32, f32) -> Color32,
    ) {
        if pts.len() < 3 {
            return;
        }
        let Some(inv) = xf.inverse() else {
            return;
        };
        let mut min_x = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for &[px, py] in pts {
            let (wx, wy) = xf.apply(px, py);
            min_x = min_x.min(wx);
            max_x = max_x.max(wx);
            min_y = min_y.min(wy);
            max_y = max_y.max(wy);
        }
        let x0 = ((min_x - self.vb_x).floor() as i32 - 1).max(0);
        let x1 = ((max_x - self.vb_x).ceil() as i32 + 1).min(self.w as i32 - 1);
        let y0 = ((min_y - self.vb_y).floor() as i32 - 1).max(0);
        let y1 = ((max_y - self.vb_y).ceil() as i32 + 1).min(self.h as i32 - 1);
        if x0 > x1 || y0 > y1 {
            return;
        }
        for iy in y0..=y1 {
            let wy = self.vb_y + iy as f32 + 0.5;
            for ix in x0..=x1 {
                let wx = self.vb_x + ix as f32 + 0.5;
                let (lx, ly) = inv.apply(wx, wy);
                if point_in_poly(lx, ly, pts) {
                    self.set_px(ix, iy, color_at(lx, ly), heat);
                }
            }
        }
    }

    fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, xf: Mat2D, col: Color32, heat: bool) {
        let pts = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
        self.fill_poly(&pts, xf, col, heat);
    }

    fn stroke_poly(&mut self, pts: &[[f32; 2]], xf: Mat2D, col: Color32, closed: bool) {
        if pts.len() < 2 {
            return;
        }
        let count = if closed { pts.len() } else { pts.len() - 1 };
        for i in 0..count {
            let [ax, ay] = pts[i];
            let [bx, by] = pts[(i + 1) % pts.len()];
            let (wx0, wy0) = xf.apply(ax, ay);
            let (wx1, wy1) = xf.apply(bx, by);
            self.draw_line(wx0, wy0, wx1, wy1, col);
        }
    }

    fn draw_line(&mut self, wx0: f32, wy0: f32, wx1: f32, wy1: f32, col: Color32) {
        let x0 = wx0 - self.vb_x - 0.5;
        let y0 = wy0 - self.vb_y - 0.5;
        let x1 = wx1 - self.vb_x - 0.5;
        let y1 = wy1 - self.vb_y - 0.5;
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as i32;
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let ix = (x0 + dx * t).round() as i32;
            let iy = (y0 + dy * t).round() as i32;
            if col.a() == 255 {
                self.set_px(ix, iy, col, false);
            } else {
                self.blend_px(ix, iy, col);
            }
        }
    }

    /// Applies typing heat (red) or break stretch cooling (green) tint over fur/whisker pixels.
    fn apply_heat_overlay(&mut self, overlay: Option<([u8; 3], f32)>) {
        let Some(([or, og, ob], alpha)) = overlay else {
            return;
        };
        if alpha <= 0.005 {
            return;
        }
        for (idx, &is_fur) in self.heat_mask.iter().enumerate() {
            if !is_fur {
                continue;
            }
            let p = self.pixels[idx];
            if p.a() == 0 {
                continue;
            }
            let r = p.r() as f32 * (1.0 - alpha) + or as f32 * alpha;
            let g = p.g() as f32 * (1.0 - alpha) + og as f32 * alpha;
            let b = p.b() as f32 * (1.0 - alpha) + ob as f32 * alpha;
            self.pixels[idx] = Color32::from_rgb(
                r.round().clamp(0.0, 255.0) as u8,
                g.round().clamp(0.0, 255.0) as u8,
                b.round().clamp(0.0, 255.0) as u8,
            );
        }
    }

    /// Exact equivalent of SVG `<feMorphology operator="dilate" radius="1"/>`:
    /// draws a single unified 1px border around the entire opaque silhouette (zero internal seams).
    fn apply_unified_outline(&mut self, outline: Color32) {
        let src = self.pixels.clone();
        let w = self.w as i32;
        let h = self.h as i32;
        for y in 0..h {
            for x in 0..w {
                let idx = y as usize * self.w + x as usize;
                if src[idx].a() > 0 {
                    continue;
                }
                let mut touched = false;
                'search: for dy in -1..=1 {
                    for dx in -1..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = x + dx;
                        let ny = y + dy;
                        if nx >= 0 && ny >= 0 && nx < w && ny < h {
                            if src[ny as usize * self.w + nx as usize].a() > 0 {
                                touched = true;
                                break 'search;
                            }
                        }
                    }
                }
                if touched {
                    self.pixels[idx] = outline;
                }
            }
        }
    }

    fn composite_over(&mut self, fg: &PixelCanvas) {
        let n = self.pixels.len().min(fg.pixels.len());
        for i in 0..n {
            if fg.pixels[i].a() > 0 {
                self.pixels[i] = fg.pixels[i];
            }
        }
    }

    fn into_color_image(self) -> ColorImage {
        ColorImage {
            size: [self.w, self.h],
            pixels: self.pixels,
        }
    }
}

// ── Exact SVG Pose Renderers ──

fn render_idle(
    cv: &mut PixelCanvas,
    state: &AppState,
    time_sec: f64,
    pal: &Palette,
    spots: &SpotLookup<'_>,
) {
    let body_pts = parse_svg_path(IDLE_BODY_PATH);
    let head_pts = parse_svg_path(IDLE_HEAD_PATH);
    let leg_fl_pts = parse_svg_path(IDLE_LEG_FL_PATH);
    let leg_fr_pts = parse_svg_path(IDLE_LEG_FR_PATH);
    let ear_l_pts = parse_svg_path(EAR_LEFT_PATH);
    let ear_r_pts = parse_svg_path(EAR_RIGHT_PATH);
    let tail_pts = parse_svg_path(TAIL_PATH);

    let hunting = state.pose == CatPose::Hunting;
    let t = time_sec as f32;

    // 4-layer cursor tracking (scaled into 50x50 SVG units)
    let body_xf = Mat2D::translate(state.tracking_body.0, state.tracking_body.1);
    let breathe_xf = if hunting {
        Mat2D::identity()
    } else {
        let phase = (t % 3.5) / 3.5;
        let wave = (phase * 2.0 * PI - PI * 0.5).sin() * 0.5 + 0.5;
        Mat2D::scale_around(1.0 + 0.015 * wave, 1.0 - 0.015 * wave, 16.0, 22.0)
            .then(Mat2D::translate(0.0, 0.4 * wave))
    };
    let root_xf = body_xf.then(breathe_xf);

    // Tail sway (4s loop: 0%->0°, 35%->+5°, 75%->-3°, 100%->0°) or purr flutter or hunting wiggle
    let (tail_deg, tail_dx, tail_dy) = if state.purring {
        let step = ((t / 0.22) * 2.0).floor() as i32 % 2;
        (if step == 0 { -5.0 } else { 12.0 }, 0.0, 0.0)
    } else if hunting {
        let hp = (t % 0.68) / 0.68;
        let wx = if hp < 0.25 {
            -hp * 4.0
        } else if hp < 0.75 {
            -1.0 + (hp - 0.25) * 4.0
        } else {
            1.0 - (hp - 0.75) * 4.0
        };
        (0.0, wx, -5.0)
    } else {
        let p = (t % 4.0) / 4.0;
        let deg = if p < 0.35 {
            ease_in_out(p / 0.35) * 5.0
        } else if p < 0.75 {
            5.0 + ease_in_out((p - 0.35) / 0.40) * -8.0
        } else {
            -3.0 + ease_in_out((p - 0.75) / 0.25) * 3.0
        };
        (deg, 0.0, 0.0)
    };
    let tail_xf = root_xf
        .then(Mat2D::translate(tail_dx, tail_dy))
        .then(Mat2D::rotate_around(tail_deg, 24.0, 31.0))
        .then(Mat2D::translate(20.0, 24.0));
    cv.fill_part(&tail_pts, tail_xf, PartKind::Tail, (0.0, 0.0, 1.0, 1.0), pal.base, spots);

    // Body (with hunting grow + wiggle)
    let body_part_xf = if hunting {
        let hp = (t % 0.68) / 0.68;
        let wx = if hp < 0.25 {
            -hp * 4.0
        } else if hp < 0.75 {
            -1.0 + (hp - 0.25) * 4.0
        } else {
            1.0 - (hp - 0.75) * 4.0
        };
        root_xf
            .then(Mat2D::scale_around(1.2, 1.2, 16.0, 28.0))
            .then(Mat2D::translate(wx, 0.0))
            .then(Mat2D::translate(3.0, 19.0))
    } else {
        root_xf.then(Mat2D::translate(3.0, 19.0))
    };
    cv.fill_part(&body_pts, body_part_xf, PartKind::Body, (0.0, 0.0, 1.0, 1.0), pal.base, spots);

    // Front legs
    cv.fill_part(&leg_fl_pts, root_xf, PartKind::LegFl, (6.0, 25.0, 1.0, 1.0), pal.base, spots);
    cv.fill_part(&leg_fr_pts, root_xf, PartKind::LegFr, (15.0, 25.0, 1.0, 1.0), pal.base, spots);

    // Face group (tracks cursor + purr bob + hunting crouch)
    let purr_bob = if state.purring {
        if ((t / 1.1) * 2.0).floor() as i32 % 2 == 1 {
            0.4
        } else {
            0.0
        }
    } else {
        0.0
    };
    let hunt_crouch = if hunting { 11.0 } else { 0.0 };
    let face_xf = root_xf.then(Mat2D::translate(
        state.tracking_face.0,
        state.tracking_face.1 + purr_bob + hunt_crouch,
    ));

    // Whiskers (`whiskers-flex` 8s or purr bounce 0.42s)
    let whisker_xf = if state.purring {
        let dy = if ((t / 0.42) * 2.0).floor() as i32 % 2 == 1 {
            0.6
        } else {
            0.0
        };
        face_xf.then(Mat2D::translate(0.0, dy))
    } else {
        let wp = (t % 8.0) / 8.0;
        let sx = if (0.91..=0.93).contains(&wp) || (0.95..=0.97).contains(&wp) {
            1.06
        } else {
            1.0
        };
        face_xf.then(Mat2D::scale_around(sx, 1.0, 16.0, 16.0))
    };
    for &(wx, wy, ww) in &[(0.0, 14.0, 5.0), (23.0, 14.0, 5.0), (0.0, 17.0, 6.0), (23.0, 17.0, 6.0)] {
        cv.fill_rect(wx, wy, ww, 1.0, whisker_xf, pal.base, true);
    }

    // Ears with independent 11s / 13s twitches
    let ep_l = (t % 11.0) / 11.0;
    let ear_l_deg = if (0.89..=0.91).contains(&ep_l) || (0.93..=0.95).contains(&ep_l) {
        -10.0
    } else {
        0.0
    };
    let ep_r = (t % 13.0) / 13.0;
    let ear_r_deg = if (0.79..=0.81).contains(&ep_r) || (0.83..=0.85).contains(&ep_r) {
        10.0
    } else {
        0.0
    };
    cv.fill_part(
        &ear_l_pts,
        face_xf
            .then(Mat2D::rotate_around(ear_l_deg, 8.0, 8.0))
            .then(Mat2D::translate(5.0, 2.0)),
        PartKind::EarL,
        (0.0, 0.0, 1.0, 1.0),
        pal.base,
        spots,
    );
    cv.fill_part(
        &ear_r_pts,
        face_xf
            .then(Mat2D::rotate_around(ear_r_deg, 19.0, 9.0))
            .then(Mat2D::translate(17.0, 2.0)),
        PartKind::EarR,
        (0.0, 0.0, 1.0, 1.0),
        pal.base,
        spots,
    );

    // Head (note SVG path at translate(3,4) while data-patch-frame is (3,5,1,1) -> local origin (0,1))
    cv.fill_part(
        &head_pts,
        face_xf.then(Mat2D::translate(3.0, 4.0)),
        PartKind::Head,
        (0.0, 1.0, 1.0, 1.0),
        pal.base,
        spots,
    );

    // Eyes with smooth blink (`4s` cycle, `96%..100%` `scaleY -> 0.1`), purring closed eyes,
    // and hunting enlarged pupils (`1.33x`).
    let eyes_xf = face_xf.then(Mat2D::translate(state.tracking_eyes.0, state.tracking_eyes.1));
    if state.purring {
        cv.fill_rect(7.0, 12.0, 5.0, 1.0, eyes_xf, pal.outline, false);
        cv.fill_rect(16.0, 12.0, 5.0, 1.0, eyes_xf, pal.outline, false);
    } else {
        let bp = (t % 4.0) / 4.0;
        let blink_sy = if bp >= 0.96 {
            let local = (bp - 0.96) / 0.04;
            let tri = 1.0 - (local - 0.375).abs() / 0.625;
            (1.0 - 0.9 * tri.clamp(0.0, 1.0)).clamp(0.1, 1.0)
        } else {
            1.0
        };
        let pscale = if hunting { 1.33 } else { 1.0 };
        let px_off = state.tracking_pupil.0;
        let py_off = state.tracking_pupil.1;

        for (ex, cy, pupil_col) in [(7.0_f32, 12.5_f32, pal.eye_l), (16.0_f32, 12.5_f32, pal.eye_r)] {
            let exf = eyes_xf.then(Mat2D::scale_around(1.0, blink_sy, ex + 2.0, cy));
            cv.fill_rect(ex, 11.0, 1.0, 3.0, exf, pal.eye_bg, false);
            cv.fill_rect(ex + 4.0, 11.0, 1.0, 3.0, exf, pal.eye_bg, false);
            cv.fill_rect(ex + 1.0, 10.0, 3.0, 5.0, exf, pal.eye_bg, false);
            let pxf = exf.then(Mat2D::scale_around(pscale, pscale, ex + 2.5, 12.5));
            cv.fill_rect(ex + 1.0 + px_off * 0.4, 11.0 + py_off * 0.4, 3.0, 3.0, pxf, pupil_col, false);
        }
    }
}

fn render_press(cv: &mut PixelCanvas, is_left: bool, pal: &Palette, spots: &SpotLookup<'_>) {
    let id = Mat2D::identity();
    let tail_pts = parse_svg_path(TAIL_PATH);
    let body_pts = parse_svg_path(PRESS_BODY_PATH);
    let head_pts = parse_svg_path(PRESS_HEAD_PATH);
    let ear_l_pts = parse_svg_path(EAR_LEFT_PATH);
    let ear_r_pts = parse_svg_path(EAR_RIGHT_PATH);

    let kb_base = Color32::from_rgb(0x99, 0x97, 0x97);
    let kb_front = Color32::from_rgb(0x60, 0x5E, 0x5E);
    let kb_side = Color32::from_rgb(0x22, 0x22, 0x22);
    let kb_hi = Color32::from_rgb(0xD7, 0xD6, 0xD6);
    let kb_key = Color32::from_rgb(0xD9, 0xD9, 0xD9);

    let tail_pos = if is_left { (32.0, 12.0) } else { (33.0, 14.0) };
    cv.fill_part(
        &tail_pts,
        Mat2D::translate(tail_pos.0, tail_pos.1),
        PartKind::Tail,
        (0.0, 0.0, 1.0, 1.0),
        pal.base,
        spots,
    );
    cv.fill_part(
        &body_pts,
        id,
        PartKind::Body,
        (14.0, 13.0, 1.136, 1.6),
        pal.base,
        spots,
    );

    if is_left {
        // Left kb (pressed)
        cv.fill_poly(&parse_svg_path(KB_LEFT_DOWN_TOP), id, kb_base, false);
        cv.fill_poly(&parse_svg_path(KB_LEFT_DOWN_FRONT), id, kb_front, false);
        cv.fill_poly(&parse_svg_path(KB_LEFT_DOWN_SIDE), id, kb_side, false);
        cv.fill_rect(2.0, 41.0, 13.0, 1.0, id, kb_hi, false);
        for &(kx, ky) in &[(0.0, 39.0), (1.0, 40.0), (15.0, 40.0), (16.0, 39.0)] {
            cv.fill_rect(kx, ky, 1.0, 1.0, id, kb_key, false);
        }
        // Right kb (resting)
        cv.fill_poly(&parse_svg_path(KB_RIGHT_UP_TOP), id, kb_base, false);
        cv.fill_poly(&parse_svg_path(KB_RIGHT_UP_FRONT), id, kb_front, false);
        cv.fill_poly(&parse_svg_path(KB_RIGHT_UP_SIDE), id, kb_side, false);
        cv.fill_rect(22.0, 37.0, 13.0, 1.0, id, kb_hi, false);
        for &(kx, ky) in &[(20.0, 35.0), (21.0, 36.0), (35.0, 36.0), (36.0, 35.0)] {
            cv.fill_rect(kx, ky, 1.0, 1.0, id, kb_key, false);
        }
        // Paws
        cv.fill_part(
            &parse_svg_path(PRESS_L_LEG_FL),
            id,
            PartKind::LegFl,
            (10.0, 19.0, 1.125, 1.727),
            pal.base,
            spots,
        );
        cv.fill_part(
            &parse_svg_path(PRESS_L_LEG_FR),
            id,
            PartKind::LegFr,
            (24.0, 16.0, 1.125, 1.636),
            pal.base,
            spots,
        );
    } else {
        // Right kb (pressed) + pressing right paw
        cv.fill_poly(&parse_svg_path(KB_RIGHT_DOWN_TOP), id, kb_base, false);
        cv.fill_poly(&parse_svg_path(KB_RIGHT_DOWN_FRONT), id, kb_front, false);
        cv.fill_poly(&parse_svg_path(KB_RIGHT_DOWN_SIDE), id, kb_side, false);
        cv.fill_rect(22.0, 41.0, 13.0, 1.0, id, kb_hi, false);
        for &(kx, ky) in &[(20.0, 39.0), (21.0, 40.0), (35.0, 40.0), (36.0, 39.0)] {
            cv.fill_rect(kx, ky, 1.0, 1.0, id, kb_key, false);
        }
        cv.fill_part(
            &parse_svg_path(PRESS_R_LEG_FR),
            id,
            PartKind::LegFr,
            (23.0, 22.0, 1.125, 1.636),
            pal.base,
            spots,
        );
        // Left kb (resting) + resting left paw
        cv.fill_poly(&parse_svg_path(KB_LEFT_UP_TOP), id, kb_base, false);
        cv.fill_poly(&parse_svg_path(KB_LEFT_UP_FRONT), id, kb_front, false);
        cv.fill_poly(&parse_svg_path(KB_LEFT_UP_SIDE), id, kb_side, false);
        cv.fill_rect(2.0, 37.0, 13.0, 1.0, id, kb_hi, false);
        for &(kx, ky) in &[(0.0, 35.0), (1.0, 36.0), (15.0, 36.0), (16.0, 35.0)] {
            cv.fill_rect(kx, ky, 1.0, 1.0, id, kb_key, false);
        }
        cv.fill_part(
            &parse_svg_path(PRESS_R_LEG_FL),
            id,
            PartKind::LegFl,
            (10.0, 14.0, 1.125, 1.727),
            pal.base,
            spots,
        );
    }

    // Ears behind head, then head
    cv.fill_part(&ear_l_pts, Mat2D::translate(11.0, 3.0), PartKind::EarL, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
    cv.fill_part(&ear_r_pts, Mat2D::translate(23.0, 3.0), PartKind::EarR, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
    cv.fill_part(&head_pts, id, PartKind::Head, (9.0, 7.0, 1.0, 1.0), pal.base, spots);

    // Whiskers
    if is_left {
        cv.fill_rect(5.0, 17.0, 6.0, 1.0, id, pal.base, true);
        cv.fill_rect(6.0, 20.0, 6.0, 1.0, id, pal.base, true);
    } else {
        cv.fill_rect(6.0, 17.0, 6.0, 1.0, id, pal.base, true);
        cv.fill_rect(7.0, 19.0, 6.0, 1.0, id, pal.base, true);
    }

    // Eyes
    for (ex, pupil_col) in [(11.0_f32, pal.eye_l), (20.0_f32, pal.eye_r)] {
        cv.fill_rect(ex, 15.0, 1.0, 3.0, id, pal.eye_bg, false);
        cv.fill_rect(ex + 4.0, 15.0, 1.0, 3.0, id, pal.eye_bg, false);
        cv.fill_rect(ex + 1.0, 14.0, 3.0, 5.0, id, pal.eye_bg, false);
        cv.fill_rect(ex + 1.0, 15.0, 3.0, 3.0, id, pupil_col, false);
    }
}

fn render_scroll_paper(cv: &mut PixelCanvas, scroll_elapsed: f32) {
    let id = Mat2D::identity();
    let paper_col = Color32::from_rgb(0xD9, 0xD9, 0xD9);
    let roll_pts = parse_svg_path(SCROLL_ROLL_PATH);
    cv.fill_poly(&roll_pts, id, paper_col, false);
    cv.stroke_poly(&roll_pts, id, Color32::BLACK, true);
    cv.stroke_poly(&parse_svg_path("M8 22H7V23H6V25"), id, Color32::BLACK, false);

    // Unrolling paper strip (`17.0 -> 32.5` over `220ms`, easeOutCubic)
    let t = (scroll_elapsed / 0.22).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - t).powi(3);
    let mask_h = 17.0 + (32.5 - 17.0) * eased;
    let strip_pts = parse_svg_path(SCROLL_STRIP_PATH);
    let mut tmp = PixelCanvas::new(0.0, 0.0, 50, 50);
    tmp.fill_poly(&strip_pts, id, paper_col, false);
    tmp.stroke_poly(&strip_pts, id, Color32::BLACK, true);
    for iy in 13..(13.0 + mask_h).ceil().min(50.0) as usize {
        for ix in 5..16 {
            let idx = iy * 50 + ix;
            if tmp.pixels[idx].a() > 0 {
                cv.pixels[idx] = tmp.pixels[idx];
            }
        }
    }
}

fn render_scroll_cat(cv: &mut PixelCanvas, time_sec: f64, pal: &Palette, spots: &SpotLookup<'_>) {
    let id = Mat2D::identity();
    let t = time_sec as f32;

    let tail_step = ((t / 0.36) * 2.0).floor() as i32 % 2;
    let tail_xf = if tail_step == 0 {
        Mat2D::rotate_around(-5.0, 37.0, 39.0)
    } else {
        Mat2D::rotate_around(7.0, 37.0, 39.0).then(Mat2D::translate(0.0, -1.0))
    };
    cv.fill_part(
        &parse_svg_path(TAIL_PATH),
        tail_xf.then(Mat2D::translate(36.0, 31.0)),
        PartKind::Tail,
        (0.0, 0.0, 1.0, 1.0),
        pal.base,
        spots,
    );

    let paw_p = (t % 0.18) / 0.18;
    let tri = 1.0 - (paw_p - 0.5).abs() * 2.0;
    let paw_a_deg = 84.0 + (66.0 - 84.0) * tri;
    let paw_b_deg = 66.0 + (84.0 - 66.0) * tri;

    cv.fill_part(
        &parse_svg_path(SCROLL_LEG_FL),
        Mat2D::rotate_around(paw_a_deg, 33.0, 26.0),
        PartKind::LegFl,
        (26.0, 25.0, 0.875, 1.727),
        pal.base,
        spots,
    );
    cv.fill_part(&parse_svg_path(SCROLL_LEG_RL), id, PartKind::LegRl, (22.0, 38.0, 1.0, 1.0), pal.base, spots);
    cv.fill_part(&parse_svg_path(SCROLL_LEG_RR), id, PartKind::LegRr, (34.0, 38.0, 1.0, 1.0), pal.base, spots);
    cv.fill_part(&parse_svg_path(SCROLL_BODY_PATH), id, PartKind::Body, (22.0, 22.0, 0.864, 1.333), pal.base, spots);
    cv.fill_part(
        &parse_svg_path(SCROLL_LEG_FR),
        Mat2D::rotate_around(paw_b_deg, 34.0, 27.0),
        PartKind::LegFr,
        (27.0, 26.0, 0.875, 1.727),
        pal.base,
        spots,
    );

    let ear_step = ((t / 0.28) * 2.0).floor() as i32 % 2;
    let ear_l_xf = if ear_step == 0 {
        Mat2D::rotate_around(-2.0, 25.0, 13.0)
    } else {
        Mat2D::rotate_around(5.0, 25.0, 13.0).then(Mat2D::translate(0.0, -1.0))
    };
    let ear_r_xf = if ear_step == 0 {
        Mat2D::rotate_around(2.0, 36.0, 13.0)
    } else {
        Mat2D::rotate_around(-5.0, 36.0, 13.0).then(Mat2D::translate(0.0, -1.0))
    };
    cv.fill_part(&parse_svg_path(EAR_LEFT_PATH), ear_l_xf.then(Mat2D::translate(22.0, 5.0)), PartKind::EarL, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
    cv.fill_part(&parse_svg_path(EAR_RIGHT_PATH), ear_r_xf.then(Mat2D::translate(34.0, 5.0)), PartKind::EarR, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
    cv.fill_part(&parse_svg_path(SCROLL_HEAD_PATH), id, PartKind::Head, (20.0, 8.0, 1.0, 1.0), pal.base, spots);

    for &(wx, wy) in &[(17.0, 18.0), (38.0, 19.0), (18.0, 20.0), (39.0, 21.0)] {
        cv.fill_rect(wx, wy, 6.0, 1.0, id, pal.base, true);
    }

    for (ex, pupil_col) in [(22.0_f32, pal.eye_l), (31.0_f32, pal.eye_r)] {
        cv.fill_rect(ex, 16.0, 1.0, 3.0, id, pal.eye_bg, false);
        cv.fill_rect(ex + 4.0, 16.0, 1.0, 3.0, id, pal.eye_bg, false);
        cv.fill_rect(ex + 1.0, 15.0, 3.0, 5.0, id, pal.eye_bg, false);
        cv.fill_rect(ex + 1.0, 16.0, 3.0, 3.0, id, pupil_col, false);
    }
}

fn render_scroll_speed_lines(cv: &mut PixelCanvas, time_sec: f64) {
    let t = time_sec as f32;
    cv.stroke_poly(&parse_svg_path("M4 20V18H5V20H4Z"), Mat2D::identity(), Color32::BLACK, true);

    let sa = (t % 0.34) / 0.34;
    let sa_step = (sa * 3.0).floor() / 3.0;
    let sa_dy = -2.0 + 7.0 * sa_step;
    let sa_alpha = if sa_step < 0.1 { 140 } else if sa_step < 0.7 { 255 } else { 120 };
    let ca = Color32::from_rgba_unmultiplied(0, 0, 0, sa_alpha);
    cv.draw_line(5.0, 29.0 + sa_dy, 5.0, 34.5 + sa_dy, ca);
    cv.draw_line(18.0, 34.0 + sa_dy, 18.0, 38.0 + sa_dy, ca);

    let sb = ((t + 0.08) % 0.34) / 0.34;
    let sb_step = (sb * 3.0).floor() / 3.0;
    let sb_dy = 1.0 + 6.0 * sb_step;
    let sb_alpha = if sb_step < 0.1 { 140 } else if sb_step < 0.7 { 255 } else { 120 };
    let cb = Color32::from_rgba_unmultiplied(0, 0, 0, sb_alpha);
    cv.draw_line(11.5, 24.0 + sb_dy, 11.5, 28.0 + sb_dy, cb);
    cv.draw_line(14.0, 38.0 + sb_dy, 14.0, 42.0 + sb_dy, cb);
}

fn render_jump(
    cv: &mut PixelCanvas,
    in_air: bool,
    time_sec: f64,
    pal: &Palette,
    spots: &SpotLookup<'_>,
) {
    let id = Mat2D::identity();
    let t = time_sec as f32;

    if !in_air {
        cv.fill_part(
            &parse_svg_path(JUMP_S_LEG_FL),
            Mat2D::rotate_around(8.0, 16.0, 37.0),
            PartKind::LegFl,
            (11.0, 36.0, 0.625, 1.182),
            pal.base,
            spots,
        );
        cv.fill_part(
            &parse_svg_path(JUMP_S_LEG_FR),
            Mat2D::rotate_around(-8.0, 24.0, 37.0),
            PartKind::LegFr,
            (24.0, 36.0, 0.625, 1.182),
            pal.base,
            spots,
        );
        cv.fill_part(&parse_svg_path(EAR_LEFT_PATH), Mat2D::translate(11.0, 12.0), PartKind::EarL, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
        cv.fill_part(&parse_svg_path(EAR_RIGHT_PATH), Mat2D::translate(24.0, 12.0), PartKind::EarR, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
        cv.fill_part(&parse_svg_path(JUMP_S_HEAD), id, PartKind::Head, (9.0, 16.0, 1.0, 1.0), pal.base, spots);
        cv.fill_part(&parse_svg_path(TAIL_PATH), Mat2D::translate(26.0, 43.0), PartKind::Tail, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
        for &(wx, wy, ww) in &[(6.0, 24.0, 5.0), (29.0, 24.0, 5.0), (5.0, 27.0, 6.0), (29.0, 27.0, 6.0)] {
            cv.fill_rect(wx, wy, ww, 1.0, id, pal.base, true);
        }
        cv.fill_part(&parse_svg_path(JUMP_S_LEG_RL), id, PartKind::LegRl, (10.0, 52.0, 1.0, 1.0), pal.base, spots);
        cv.fill_part(&parse_svg_path(JUMP_S_LEG_RR), id, PartKind::LegRr, (22.0, 52.0, 1.0, 1.0), pal.base, spots);
        cv.fill_part(&parse_svg_path(JUMP_S_BODY), id, PartKind::Body, (10.0, 36.0, 0.909, 1.267), pal.base, spots);
        for (ex, pupil_col) in [(13.0_f32, pal.eye_l), (22.0_f32, pal.eye_r)] {
            cv.fill_rect(ex, 23.0, 1.0, 3.0, id, pal.eye_bg, false);
            cv.fill_rect(ex + 4.0, 23.0, 1.0, 3.0, id, pal.eye_bg, false);
            cv.fill_rect(ex + 1.0, 22.0, 3.0, 5.0, id, pal.eye_bg, false);
            cv.fill_rect(ex + 1.0, 23.0, 3.0, 3.0, id, pupil_col, false);
        }
    } else {
        let arm_deg = 98.0 + ((t % 0.32) / 0.32 * 2.0 * PI).sin() * 12.0;
        let leg_deg = ((t % 0.42) / 0.42 * 2.0 * PI).sin() * -6.5;
        cv.fill_part(
            &parse_svg_path(JUMP_I_LEG_FL),
            Mat2D::rotate_around(arm_deg, 15.0, 26.0),
            PartKind::LegFl,
            (10.0, 25.0, 0.625, 1.182),
            pal.base,
            spots,
        );
        cv.fill_part(
            &parse_svg_path(JUMP_I_LEG_FR),
            Mat2D::rotate_around(-arm_deg, 25.0, 26.0),
            PartKind::LegFr,
            (25.0, 25.0, 0.625, 1.182),
            pal.base,
            spots,
        );
        cv.fill_part(&parse_svg_path(EAR_LEFT_PATH), Mat2D::translate(11.0, 1.0), PartKind::EarL, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
        cv.fill_part(&parse_svg_path(EAR_RIGHT_PATH), Mat2D::translate(24.0, 1.0), PartKind::EarR, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
        cv.fill_part(&parse_svg_path(JUMP_I_HEAD), id, PartKind::Head, (9.0, 5.0, 1.0, 1.0), pal.base, spots);
        cv.fill_part(&parse_svg_path(TAIL_PATH), Mat2D::translate(26.0, 32.0), PartKind::Tail, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
        for &(wx, wy, ww) in &[(6.0, 13.0, 5.0), (29.0, 13.0, 5.0), (5.0, 16.0, 6.0), (29.0, 16.0, 6.0)] {
            cv.fill_rect(wx, wy, ww, 1.0, id, pal.base, true);
        }
        cv.fill_part(
            &parse_svg_path(JUMP_I_LEG_RL),
            Mat2D::rotate_around(leg_deg, 14.0, 43.0),
            PartKind::LegRl,
            (10.0, 42.0, 1.0, 1.0),
            pal.base,
            spots,
        );
        cv.fill_part(
            &parse_svg_path(JUMP_I_LEG_RR),
            Mat2D::rotate_around(-leg_deg, 26.0, 43.0),
            PartKind::LegRr,
            (22.0, 42.0, 1.0, 1.0),
            pal.base,
            spots,
        );
        cv.fill_part(&parse_svg_path(JUMP_I_BODY), id, PartKind::Body, (10.0, 25.0, 0.909, 1.367), pal.base, spots);
        // Happy `>` `<` chevron eyes
        cv.draw_line(13.0, 12.0, 17.0, 14.0, pal.outline);
        cv.draw_line(17.0, 14.0, 13.0, 16.0, pal.outline);
        cv.draw_line(27.0, 12.0, 23.0, 14.0, pal.outline);
        cv.draw_line(23.0, 14.0, 27.0, 16.0, pal.outline);
    }
}

fn render_stretch_pose(cv: &mut PixelCanvas, progress: f32, pal: &Palette, spots: &SpotLookup<'_>) {
    // 0..0.3 ramp up, 0.3..0.7 hold + shiver + closed squint eyes, 0.7..1.0 ease back
    let amt = if progress < 0.3 {
        ease_in_out(progress / 0.3)
    } else if progress <= 0.7 {
        1.0
    } else {
        ease_in_out(1.0 - (progress - 0.7) / 0.3)
    };
    let closed_eyes = (0.28..=0.72).contains(&progress);
    let shiver = if (0.30..=0.70).contains(&progress) {
        let step = (progress * 33.0).floor() as i32;
        if step % 2 == 0 {
            (-0.4, 0.2)
        } else {
            (0.4, -0.2)
        }
    } else {
        (0.0, 0.0)
    };
    let root = Mat2D::translate(shiver.0, shiver.1);

    let tail_xf = root
        .then(Mat2D::rotate_around(-10.0 * amt, 39.0, 21.0))
        .then(Mat2D::translate(1.0 * amt, -2.0 * amt))
        .then(Mat2D::translate(39.0, 13.0));
    cv.fill_part(&parse_svg_path(TAIL_PATH), tail_xf, PartKind::Tail, (0.0, 0.0, 1.0, 1.0), pal.base, spots);

    let rl_xf = root.then(Mat2D::translate(7.0 * amt, -2.0 * amt));
    cv.fill_part(&parse_svg_path(STRETCH_P_LEG_RL), rl_xf, PartKind::LegRl, (26.0, 25.0, 1.0, 2.125), pal.base, spots);

    let body_xf = root.then(Mat2D::translate(5.0 * amt, 1.0 * amt));
    cv.fill_part(&parse_svg_path(STRETCH_P_BODY), body_xf, PartKind::Body, (14.0, 14.0, 1.364, 1.615), pal.base, spots);

    let rr_xf = root.then(Mat2D::translate(7.0 * amt, -2.0 * amt));
    cv.fill_part(&parse_svg_path(STRETCH_P_LEG_RR), rr_xf, PartKind::LegRr, (34.0, 25.0, 1.0, 2.125), pal.base, spots);

    let fl_xf = root
        .then(Mat2D::translate(4.0 * amt, 8.7 * amt))
        .then(Mat2D::translate(11.5, 22.0))
        .then(Mat2D::rotate_deg(51.0 * amt))
        .then(Mat2D::scale(1.0, 1.0 - 0.31 * amt))
        .then(Mat2D::translate(-11.5, -22.0));
    cv.fill_part(&parse_svg_path(STRETCH_P_LEG_FL_A), fl_xf, PartKind::LegFl, (7.0, 22.0, 1.125, 2.0), pal.base, spots);
    cv.fill_part(&parse_svg_path(STRETCH_P_LEG_FL_B), fl_xf, PartKind::LegFl, (7.0, 22.0, 1.125, 2.0), pal.base, spots);

    let fr_xf = root
        .then(Mat2D::translate(2.0 * amt, 9.7 * amt))
        .then(Mat2D::translate(20.5, 22.0))
        .then(Mat2D::rotate_deg(51.0 * amt))
        .then(Mat2D::scale(1.0, 1.0 - 0.31 * amt))
        .then(Mat2D::translate(-20.5, -22.0));
    cv.fill_part(&parse_svg_path(STRETCH_P_LEG_FR_A), fr_xf, PartKind::LegFr, (16.0, 22.0, 1.125, 2.0), pal.base, spots);
    cv.fill_part(&parse_svg_path(STRETCH_P_LEG_FR_B), fr_xf, PartKind::LegFr, (16.0, 22.0, 1.125, 2.0), pal.base, spots);

    let head_xf = root.then(Mat2D::translate(5.0 * amt, 4.0 * amt));
    cv.fill_part(&parse_svg_path(EAR_LEFT_PATH), head_xf.then(Mat2D::translate(6.0, 11.0)), PartKind::EarL, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
    cv.fill_part(&parse_svg_path(EAR_RIGHT_PATH), head_xf.then(Mat2D::translate(18.0, 11.0)), PartKind::EarR, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
    cv.fill_part(&parse_svg_path(STRETCH_P_HEAD), head_xf, PartKind::Head, (4.0, 15.0, 1.0, 1.0), pal.base, spots);
    cv.fill_rect(0.0, 25.0, 6.0, 1.0, head_xf, pal.base, true);
    cv.fill_rect(1.0, 28.0, 6.0, 1.0, head_xf, pal.base, true);

    if closed_eyes {
        cv.stroke_poly(&[[6.0, 22.0], [10.0, 24.0], [6.0, 26.0]], head_xf, pal.outline, false);
        cv.stroke_poly(&[[19.0, 22.0], [15.0, 24.0], [19.0, 26.0]], head_xf, pal.outline, false);
    } else {
        for (ex, pupil_col) in [(6.0_f32, pal.eye_l), (15.0_f32, pal.eye_r)] {
            cv.fill_rect(ex, 23.0, 1.0, 3.0, head_xf, pal.eye_bg, false);
            cv.fill_rect(ex + 4.0, 23.0, 1.0, 3.0, head_xf, pal.eye_bg, false);
            cv.fill_rect(ex + 1.0, 22.0, 3.0, 5.0, head_xf, pal.eye_bg, false);
            cv.fill_rect(ex + 1.0, 23.0, 3.0, 3.0, head_xf, pupil_col, false);
        }
    }
}

fn render_drag_stretch(cv: &mut PixelCanvas, t: f32, pal: &Palette, spots: &SpotLookup<'_>) {
    let id = Mat2D::identity();
    let tail_y = 43.0 + (125.0 - 43.0) * t;
    let rear_dy = 83.0 * t;
    let front_dy = 8.0 * t;

    cv.fill_part(&parse_svg_path(TAIL_PATH), Mat2D::translate(27.0, tail_y), PartKind::Tail, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
    // Spine interpolated smoothly between stretch-start.svg and stretch-end.svg
    for &(sx, sy, sw, sh, ex, ey, ew, eh) in DRAG_SPINE_RECTS {
        let x = sx + (ex - sx) * t;
        let y = sy + (ey - sy) * t;
        let w = sw + (ew - sw) * t;
        let h = sh + (eh - sh) * t;
        cv.fill_rect(x, y, w, h, id, pal.base, true);
    }
    // Front legs
    cv.fill_part(&parse_svg_path(DRAG_LEG_FL_S), Mat2D::translate(0.0, front_dy), PartKind::LegFl, (9.0, 26.0, 0.5, 1.0), pal.base, spots);
    cv.fill_part(&parse_svg_path(DRAG_LEG_FR_S), Mat2D::translate(0.0, front_dy), PartKind::LegFr, (27.0, 26.0, 0.5, 1.0), pal.base, spots);
    // Rear legs
    cv.fill_part(&parse_svg_path(DRAG_LEG_RL_E), Mat2D::translate(0.0, -83.0 + rear_dy), PartKind::LegRl, (10.0, 134.0, 1.0, 1.0), pal.base, spots);
    cv.fill_part(&parse_svg_path(DRAG_LEG_RR_E), Mat2D::translate(0.0, -83.0 + rear_dy), PartKind::LegRr, (22.0, 134.0, 1.0, 1.0), pal.base, spots);
    // Ears + head
    cv.fill_part(&parse_svg_path(EAR_LEFT_PATH), Mat2D::translate(11.0, 2.0), PartKind::EarL, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
    cv.fill_part(&parse_svg_path(EAR_RIGHT_PATH), Mat2D::translate(23.0, 2.0), PartKind::EarR, (0.0, 0.0, 1.0, 1.0), pal.base, spots);
    cv.fill_part(&parse_svg_path(DRAG_HEAD), id, PartKind::Head, (9.0, 6.0, 1.0, 1.0), pal.base, spots);
    for &(wx, wy, ww) in &[(6.0, 14.0, 5.0), (29.0, 14.0, 5.0), (5.0, 17.0, 6.0), (29.0, 17.0, 6.0)] {
        cv.fill_rect(wx, wy, ww, 1.0, id, pal.base, true);
    }
    for (ex, pupil_col) in [(13.0_f32, pal.eye_l), (22.0_f32, pal.eye_r)] {
        cv.fill_rect(ex, 13.0, 1.0, 3.0, id, pal.eye_bg, false);
        cv.fill_rect(ex + 4.0, 13.0, 1.0, 3.0, id, pal.eye_bg, false);
        cv.fill_rect(ex + 1.0, 12.0, 3.0, 5.0, id, pal.eye_bg, false);
        cv.fill_rect(ex + 1.0, 13.0, 3.0, 3.0, id, pupil_col, false);
    }
}

fn ease_in_out(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Zero-panic lexer/parser for orthogonal SVG path strings (`M`, `H`, `V`, `L`, `Z`).
fn parse_svg_path(d: &str) -> Vec<[f32; 2]> {
    let mut pts = Vec::new();
    let bytes = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = b'M';
    let mut cx = 0.0_f32;
    let mut cy = 0.0_f32;

    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let b = bytes[i];
        if b.is_ascii_alphabetic() {
            cmd = b;
            i += 1;
            continue;
        }
        match cmd {
            b'M' | b'L' => {
                let Some(x) = parse_num(bytes, &mut i) else {
                    break;
                };
                let Some(y) = parse_num(bytes, &mut i) else {
                    break;
                };
                cx = x;
                cy = y;
                pts.push([cx, cy]);
                if cmd == b'M' {
                    cmd = b'L';
                }
            }
            b'H' => {
                let Some(x) = parse_num(bytes, &mut i) else {
                    break;
                };
                cx = x;
                pts.push([cx, cy]);
            }
            b'V' => {
                let Some(y) = parse_num(bytes, &mut i) else {
                    break;
                };
                cy = y;
                pts.push([cx, cy]);
            }
            b'Z' | b'z' => {}
            _ => break,
        }
    }
    pts
}

fn parse_num(bytes: &[u8], i: &mut usize) -> Option<f32> {
    while *i < bytes.len() && (bytes[*i].is_ascii_whitespace() || bytes[*i] == b',') {
        *i += 1;
    }
    let start = *i;
    while *i < bytes.len() {
        let b = bytes[*i];
        if b.is_ascii_digit() || b == b'.' || b == b'-' || b == b'+' {
            *i += 1;
        } else {
            break;
        }
    }
    if *i == start {
        return None;
    }
    std::str::from_utf8(&bytes[start..*i]).ok()?.parse::<f32>().ok()
}

fn point_in_poly(x: f32, y: f32, pts: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let n = pts.len();
    let mut j = n.saturating_sub(1);
    for i in 0..n {
        let [xi, yi] = pts[i];
        let [xj, yj] = pts[j];
        let intersect = ((yi > y) != (yj > y))
            && (x < (xj - xi) * (y - yi) / ((yj - yi) + 1e-12) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}
