//! Non-blocking background audio thread using `rodio` + `symphonia` for `.m4a` playback.
//! Works cleanly with Linux Mint's PipeWire (`pipewire-alsa`), PulseAudio, and ALSA stacks.
//! Never panics when no audio output device is available or a clip fails to decode.

use std::io::Cursor;
use std::thread;

use crossbeam_channel::{unbounded, Sender};
use rodio::{buffer::SamplesBuffer, OutputStream, Sink, Source};
use symphonia::core::{
    audio::SampleBuffer,
    codecs::DecoderOptions,
    errors::Error as SymphoniaError,
    formats::FormatOptions,
    io::MediaSourceStream,
    meta::MetadataOptions,
    probe::Hint,
    units::Duration as SymphoniaDuration,
};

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

struct DecodedM4a {
    channels: u16,
    sample_rate: u32,
    samples: Vec<i16>,
}

impl DecodedM4a {
    fn into_buffer(&self) -> SamplesBuffer<i16> {
        SamplesBuffer::new(self.channels, self.sample_rate, self.samples.clone())
    }
}

/// Decode an embedded AAC-in-MP4 clip to interleaved PCM samples.
///
/// Rodio 0.19 wraps any `Read + Seek` input in a source that reports
/// `byte_len() == None`, which makes Symphonia's ISO-MP4 demuxer return a
/// seek error during initialization (and rodio 0.19 panics on that error).
/// Feeding Symphonia a seekable `Cursor` directly avoids that bug.
fn decode_m4a(data: &'static [u8]) -> Option<DecodedM4a> {
    let mss = MediaSourceStream::new(Box::new(Cursor::new(data)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("m4a");
    let format_opts = FormatOptions {
        enable_gapless: true,
        ..Default::default()
    };
    let metadata_opts = MetadataOptions::default();
    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &format_opts, &metadata_opts)
        .ok()?;
    let mut format = probed.format;

    let (track_id, codec_params) = {
        let track = format.default_track()?;
        (track.id, track.codec_params.clone())
    };
    let mut decoder = symphonia::default::get_codecs()
        .make(&codec_params, &DecoderOptions::default())
        .ok()?;

    let mut sample_buf: Option<SampleBuffer<i16>> = None;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut samples = Vec::new();
    let mut consecutive_errors = 0usize;

    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(SymphoniaError::IoError(_)) => break,
            Err(_) => break,
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(SymphoniaError::DecodeError(_)) => {
                consecutive_errors += 1;
                if consecutive_errors > 3 {
                    break;
                }
                continue;
            }
            Err(_) => break,
        };
        consecutive_errors = 0;

        if sample_buf.is_none() {
            let spec = *decoded.spec();
            channels = spec.channels.count() as u16;
            sample_rate = spec.rate;
            let duration = SymphoniaDuration::from(decoded.capacity() as u64);
            sample_buf = Some(SampleBuffer::<i16>::new(duration, spec));
        }
        if let Some(buf) = sample_buf.as_mut() {
            buf.copy_interleaved_ref(decoded);
            samples.extend_from_slice(buf.samples());
        }
    }

    if channels == 0 || sample_rate == 0 || samples.is_empty() {
        None
    } else {
        Some(DecodedM4a {
            channels,
            sample_rate,
            samples,
        })
    }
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

                let meow = decode_m4a(SOUND_MEOW);
                let meow_alert = decode_m4a(SOUND_MEOW_ALERT);
                let purring = decode_m4a(SOUND_PURRING);
                if meow.is_none() || meow_alert.is_none() || purring.is_none() {
                    log::warn!("one or more embedded m4a sound clips failed to decode");
                }

                let mut purr_sink: Option<Sink> = None;

                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        AudioCommand::PlayCompletionMeow(vol) => {
                            if vol <= 0.0 {
                                continue;
                            }
                            if let Some(clip) = &meow {
                                if let Ok(sink) = Sink::try_new(&handle) {
                                    sink.set_volume(vol.clamp(0.0, 1.0));
                                    sink.append(clip.into_buffer());
                                    sink.detach();
                                }
                            }
                        }
                        AudioCommand::PlayReminderAlert(vol) => {
                            if vol <= 0.0 {
                                continue;
                            }
                            let boosted = (vol * 2.4).clamp(0.0, 1.0);
                            if let Some(clip) = &meow_alert {
                                if let Ok(sink) = Sink::try_new(&handle) {
                                    sink.set_volume(boosted);
                                    sink.append(clip.into_buffer());
                                    sink.detach();
                                }
                            }
                        }
                        AudioCommand::SetPurring(enabled) => {
                            if enabled {
                                if purr_sink.is_none() {
                                    if let Some(clip) = &purring {
                                        if let Ok(sink) = Sink::try_new(&handle) {
                                            sink.set_volume(0.28);
                                            sink.append(clip.into_buffer().repeat_infinite());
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
