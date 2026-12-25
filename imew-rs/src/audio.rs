//! Non-blocking background audio thread using `rodio` + `symphonia` for `.m4a` playback.
//! Works cleanly with Linux Mint's PipeWire (`pipewire-alsa`), PulseAudio, and ALSA stacks.
//! Never panics when no audio output device is available.

use std::io::Cursor;
use std::thread;

use crossbeam_channel::{unbounded, Sender};
use rodio::{Decoder, OutputStream, Sink, Source};

use crate::assets::{SOUND_MEOW, SOUND_MEOW_ALERT, SOUND_PURRING};

#[derive(Debug, Clone, Copy)]
pub enum AudioCommand {
    PlayCompletionMeow(f32),
    PlayReminderAlert(f32),
    SetPurring(bool),
    Shutdown,
}

#[derive(Clone)]
pub struct AudioEngine {
    tx: Option<Sender<AudioCommand>>,
}

impl AudioEngine {
    pub fn spawn() -> Self {
        let (tx, rx) = unbounded::<AudioCommand>();
        let spawned = thread::Builder::new()
            .name("imew-audio".into())
            .spawn(move || {
                let (stream, handle) = match OutputStream::try_default() {
                    Ok(pair) => pair,
                    Err(err) => {
                        eprintln!(
                            "[imew] audio output unavailable ({err}); continuing without sound"
                        );
                        log::warn!("no audio output device available ({err}); sound effects disabled");
                        while let Ok(cmd) = rx.recv() {
                            if matches!(cmd, AudioCommand::Shutdown) {
                                break;
                            }
                        }
                        return;
                    }
                };
                let _keep_stream_alive = stream;

                let mut purr_sink: Option<Sink> = None;

                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        AudioCommand::PlayCompletionMeow(vol) => {
                            if vol <= 0.0 {
                                continue;
                            }
                            if let Ok(source) = Decoder::new(Cursor::new(SOUND_MEOW)) {
                                if let Ok(sink) = Sink::try_new(&handle) {
                                    sink.set_volume(vol.clamp(0.0, 1.0));
                                    sink.append(source);
                                    sink.detach();
                                }
                            }
                        }
                        AudioCommand::PlayReminderAlert(vol) => {
                            if vol <= 0.0 {
                                continue;
                            }
                            let boosted = (vol * 2.4).clamp(0.0, 1.0);
                            if let Ok(source) = Decoder::new(Cursor::new(SOUND_MEOW_ALERT)) {
                                if let Ok(sink) = Sink::try_new(&handle) {
                                    sink.set_volume(boosted);
                                    sink.append(source);
                                    sink.detach();
                                }
                            }
                        }
                        AudioCommand::SetPurring(enabled) => {
                            if enabled {
                                if purr_sink.is_none() {
                                    if let Ok(source) = Decoder::new(Cursor::new(SOUND_PURRING)) {
                                        if let Ok(sink) = Sink::try_new(&handle) {
                                            sink.set_volume(0.28);
                                            sink.append(source.repeat_infinite());
                                            purr_sink = Some(sink);
                                        }
                                    }
                                }
                            } else if let Some(sink) = purr_sink.take() {
                                sink.stop();
                            }
                        }
                        AudioCommand::Shutdown => {
                            if let Some(sink) = purr_sink.take() {
                                sink.stop();
                            }
                            break;
                        }
                    }
                }
            });

        match spawned {
            Ok(_) => Self { tx: Some(tx) },
            Err(err) => {
                eprintln!("[imew] failed to spawn audio thread ({err}); sound disabled");
                log::warn!("failed to spawn audio thread: {err}");
                Self { tx: None }
            }
        }
    }

    pub fn play_completion_meow(&self, volume: f32) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(AudioCommand::PlayCompletionMeow(volume));
        }
    }

    pub fn play_reminder_alert(&self, volume: f32) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(AudioCommand::PlayReminderAlert(volume));
        }
    }

    pub fn set_purring(&self, active: bool) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(AudioCommand::SetPurring(active));
        }
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(AudioCommand::Shutdown);
        }
    }
}
