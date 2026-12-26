//! iMew CLI dispatcher (by ishatxt — https://github.com/ishatxt/iMew).
//! - `imew hook <claude|cursor|antigravity> [event]` -> ultra-fast (<5ms) headless hook forwarder
//! - `imew install-hooks` -> patches Claude Code, Cursor, and Antigravity hook configs
//! - `imew check-hooks` -> verifies which agent hooks are installed
//! - `imew` (no args) -> launches the native transparent desktop pet GUI

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod audio;
mod hooks;
mod input;
mod monitors;
mod presets;
mod recorder;
mod state;
mod tray;
mod ui;

use eframe::egui;

use crate::assets::APP_ICON_PNG;

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Fast CLI path: zero GUI / audio / tray initialization (<5ms cold start)
    if args.len() >= 3 && args[1] == "hook" {
        let agent = args[2].as_str();
        let event = args.get(3).map(|s| s.as_str());
        let code = hooks::cli_hook::handle_hook_cli(agent, event);
        std::process::exit(code);
    }

    if args.len() >= 2 && args[1] == "install-hooks" {
        let report = hooks::installer::install_all_hooks();
        println!("{}", report.summary());
        return;
    }

    if args.len() >= 2 && args[1] == "check-hooks" {
        let report = hooks::installer::check_hooks_status();
        println!("{}", report.summary());
        return;
    }

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    if input::is_wayland_session() {
        log::warn!(
            "Wayland session detected. Compositors may restrict overlay positioning and click-through; launch with WINIT_UNIX_BACKEND=x11 to use XWayland for full Linux Mint Cinnamon support."
        );
    }

    let data_dir = state::app_data_dir();
    let initial_settings = state::load_settings(&data_dir);

    let init_pet = initial_settings.pet_size.clamp(60.0, 240.0);
    let init_w = (init_pet + 200.0).max(320.0);
    let init_h = (init_pet + 240.0).max(360.0);

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("iMew")
        .with_inner_size([init_w, init_h])
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top()
        .with_taskbar(false)
        .with_mouse_passthrough(false);

    if let Some(pos) = initial_settings.pet_position {
        if pos.x.is_finite()
            && pos.y.is_finite()
            && (-200.0..=10000.0).contains(&pos.x)
            && (-200.0..=10000.0).contains(&pos.y)
        {
            viewport = viewport.with_position([pos.x, pos.y]);
        }
    }

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    if let Err(err) = eframe::run_native(
        "iMew",
        options,
        Box::new(|cc| Ok(Box::new(app::ImewApp::new(cc)))),
    ) {
        eprintln!("[imew] fatal GUI error: {err}");
        std::process::exit(1);
    }
}
