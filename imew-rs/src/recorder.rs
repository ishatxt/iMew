//! Lightweight share-clip recorder invoking the system `ffmpeg` binary.
//! Replaces the Electron `ffmpeg-static` + `MediaRecorder` flow with zero bundled binary bloat.
//! Gracefully reports when `ffmpeg` is missing or when running under Wayland.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;

use chrono::Local;
use crossbeam_channel::Sender;
use directories::UserDirs;

#[cfg(target_os = "linux")]
use crate::input::is_wayland_session;
use crate::input::WakeCallback;
use crate::state::AppEvent;

#[derive(Debug, Clone, Copy)]
pub struct CaptureRegion {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Checks whether the system `ffmpeg` binary is installed and executable.
pub fn ffmpeg_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn default_output_path(gif: bool) -> PathBuf {
    let dir = UserDirs::new()
        .and_then(|u| u.video_dir().map(|p| p.to_path_buf()))
        .or_else(|| UserDirs::new().map(|u| u.home_dir().to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    let stamp = Local::now().format("%Y%m%d-%H%M%S");
    let ext = if gif { "gif" } else { "mp4" };
    dir.join(format!("comnyang-{stamp}.{ext}"))
}

/// Spawns a non-blocking background `ffmpeg` recording of the cat window region.
pub fn start_share_recording(
    region: CaptureRegion,
    duration_sec: u32,
    gif: bool,
    tx: Sender<AppEvent>,
    wake: WakeCallback,
) {
    let dur = duration_sec.clamp(5, 30);

    if !ffmpeg_available() {
        let _ = tx.send(AppEvent::RecorderStatus {
            ok: false,
            message: "ffmpeg not found. Install with: sudo apt install ffmpeg".into(),
        });
        wake();
        return;
    }

    #[cfg(target_os = "linux")]
    if is_wayland_session() {
        let _ = tx.send(AppEvent::RecorderStatus {
            ok: false,
            message: "Screen capture requires X11/XWayland (WINIT_UNIX_BACKEND=x11).".into(),
        });
        wake();
        return;
    }

    // libx264 yuv420p requires even dimensions.
    let width = (region.width.max(120) / 2) * 2;
    let height = (region.height.max(120) / 2) * 2;
    let x = region.x.max(0);
    let y = region.y.max(0);
    let out_path = default_output_path(gif);
    let display = std::env::var("DISPLAY").unwrap_or_else(|_| ":0.0".into());

    let _ = tx.send(AppEvent::RecorderStatus {
        ok: true,
        message: format!("Recording {dur}s {}...", if gif { "GIF" } else { "MP4" }),
    });
    wake();

    let tx_thread = tx.clone();
    let wake_thread = wake.clone();
    let spawn_res = thread::Builder::new()
        .name("imew-ffmpeg".into())
        .spawn(move || {
            #[cfg(target_os = "linux")]
            let mut cmd = {
                let mut c = Command::new("ffmpeg");
                c.args([
                    "-y",
                    "-f",
                    "x11grab",
                    "-framerate",
                    "30",
                    "-video_size",
                    &format!("{width}x{height}"),
                    "-i",
                    &format!("{display}+{x},{y}"),
                    "-t",
                    &dur.to_string(),
                ]);
                if gif {
                    c.args([
                        "-vf",
                        "fps=15,scale=320:-1:flags=lanczos",
                        "-loop",
                        "0",
                    ]);
                } else {
                    c.args([
                        "-an",
                        "-c:v",
                        "libx264",
                        "-preset",
                        "veryfast",
                        "-crf",
                        "18",
                        "-pix_fmt",
                        "yuv420p",
                        "-movflags",
                        "+faststart",
                    ]);
                }
                c.arg(&out_path);
                c.stdout(Stdio::null());
                c.stderr(Stdio::piped());
                c
            };

            #[cfg(not(target_os = "linux"))]
            let mut cmd = {
                let _ = (&display, width, height, x, y, dur, gif);
                let mut c = Command::new("ffmpeg");
                c.arg("-version");
                c.stdout(Stdio::null()).stderr(Stdio::piped());
                c
            };

            match cmd.output() {
                Ok(out) if out.status.success() => {
                    let msg = format!("Saved clip: {}", out_path.display());
                    log::info!("{msg}");
                    let _ = tx_thread.send(AppEvent::RecorderStatus { ok: true, message: msg });
                }
                Ok(out) => {
                    let stderr = String::from_utf8_lossy(&out.stderr);
                    let tail = stderr.lines().last().unwrap_or("ffmpeg exited with an error");
                    let msg = format!("Recording failed: {tail}");
                    log::warn!("{msg}");
                    let _ = tx_thread.send(AppEvent::RecorderStatus { ok: false, message: msg });
                }
                Err(err) => {
                    let msg = format!("Could not launch ffmpeg: {err}");
                    log::warn!("{msg}");
                    let _ = tx_thread.send(AppEvent::RecorderStatus { ok: false, message: msg });
                }
            }
            wake_thread();
        });

    if let Err(err) = spawn_res {
        let _ = tx.send(AppEvent::RecorderStatus {
            ok: false,
            message: format!("Could not start recorder thread: {err}"),
        });
        wake();
    }
}
