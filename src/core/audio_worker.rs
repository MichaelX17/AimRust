//! Persistent raw-PCM audio mixer thread for Linux (`pw-play` / `pacat` / `paplay` / `aplay`).
//! Avoids spawning an OS child process per shot and supports overlapping hit/miss voices.

use std::sync::Arc;
use std::sync::mpsc::SyncSender;
use std::thread::JoinHandle;

#[cfg(target_os = "linux")]
use std::io::Write;
#[cfg(target_os = "linux")]
use std::path::Path;
#[cfg(target_os = "linux")]
use std::process::{Child, ChildStdin, Command, Stdio};
#[cfg(target_os = "linux")]
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
#[cfg(target_os = "linux")]
use std::time::{Duration, Instant};

#[cfg(target_os = "linux")]
use bevy::prelude::warn;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct PcmFormat {
    pub sample_rate: u32,
    pub channels: u16,
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) enum AudioJob {
    Warmup,
    Close,
    Pcm { samples: Arc<[i16]>, gain: f32 },
    Wav(Arc<[u8]>),
}

pub(crate) type AudioWorker = (Option<SyncSender<AudioJob>>, Option<JoinHandle<()>>);

#[cfg(target_os = "linux")]
fn find_in_path(binary: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths).any(|dir| Path::new(&dir).join(binary).is_file())
}

#[cfg(target_os = "linux")]
#[derive(Clone, Copy)]
enum LinuxPlayer {
    PwPlay,
    Pacat,
    Paplay,
    Aplay,
}

#[cfg(target_os = "linux")]
fn detect_linux_player() -> Option<LinuxPlayer> {
    [
        ("pw-play", LinuxPlayer::PwPlay),
        ("pacat", LinuxPlayer::Pacat),
        ("paplay", LinuxPlayer::Paplay),
        ("aplay", LinuxPlayer::Aplay),
    ]
    .into_iter()
    .find_map(|(bin, player)| find_in_path(bin).then_some(player))
}

#[cfg(target_os = "linux")]
fn spawn_raw_stream(player: LinuxPlayer, fmt: PcmFormat) -> Option<(Child, ChildStdin)> {
    let rate = fmt.sample_rate.to_string();
    let ch = fmt.channels.to_string();
    let mut cmd = match player {
        LinuxPlayer::PwPlay => {
            let mut c = Command::new("pw-play");
            c.args([
                "--raw",
                "--rate",
                &rate,
                "--channels",
                &ch,
                "--format",
                "s16",
                "--latency",
                "10ms",
                "-",
            ]);
            c
        }
        LinuxPlayer::Pacat => {
            let mut c = Command::new("pacat");
            c.args([
                "--playback",
                &format!("--rate={rate}"),
                &format!("--channels={ch}"),
                "--format=s16le",
            ]);
            c
        }
        LinuxPlayer::Paplay => {
            let mut c = Command::new("paplay");
            c.args([
                "--raw",
                &format!("--rate={rate}"),
                &format!("--channels={ch}"),
                "--format=s16le",
            ]);
            c
        }
        LinuxPlayer::Aplay => {
            let mut c = Command::new("aplay");
            c.args(["-q", "-t", "raw", "-r", &rate, "-c", &ch, "-f", "S16_LE", "-"]);
            c
        }
    };
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let stdin = child.stdin.take()?;
    Some((child, stdin))
}

#[cfg(target_os = "linux")]
fn play_wav_oneshot(player: LinuxPlayer, wav: &[u8]) {
    let (bin, args): (&str, &[&str]) = match player {
        LinuxPlayer::PwPlay => ("pw-play", &["-"]),
        LinuxPlayer::Pacat | LinuxPlayer::Paplay => ("paplay", &["-"]),
        LinuxPlayer::Aplay => ("aplay", &["-q", "-"]),
    };
    if let Ok(mut child) = Command::new(bin)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(wav);
        }
        let _ = child.wait();
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn spawn_audio_worker(shared_format: Option<PcmFormat>) -> AudioWorker {
    let Some(player) = detect_linux_player() else {
        warn!(
            "No supported Linux audio player found in PATH (pw-play, pacat, paplay, aplay); SFX disabled"
        );
        return (None, None);
    };

    let (tx, rx) = mpsc::sync_channel::<AudioJob>(16);
    match std::thread::Builder::new()
        .name("aimrust-audio".into())
        .spawn(move || linux_audio_worker(player, shared_format, rx))
    {
        Ok(handle) => (Some(tx), Some(handle)),
        Err(err) => {
            warn!("Failed to spawn audio worker thread: {err}");
            (None, None)
        }
    }
}

#[cfg(target_os = "linux")]
struct ActiveVoice {
    samples: Arc<[i16]>,
    cursor: usize,
    gain: f32,
}

#[cfg(target_os = "linux")]
fn push_voice(voices: &mut [Option<ActiveVoice>; 8], samples: Arc<[i16]>, gain: f32) {
    let voice = ActiveVoice {
        samples,
        cursor: 0,
        gain,
    };
    if let Some(slot) = voices.iter_mut().find(|v| v.is_none()) {
        *slot = Some(voice);
        return;
    }
    if let Some(slot) = voices
        .iter_mut()
        .max_by_key(|v| v.as_ref().map(|x| x.cursor).unwrap_or(0))
    {
        *slot = Some(voice);
    }
}

#[cfg(target_os = "linux")]
fn close_stream(stream: &mut Option<(Child, ChildStdin)>) {
    if let Some((mut child, stdin)) = stream.take() {
        drop(stdin);
        let _ = child.wait();
    }
}

#[cfg(target_os = "linux")]
fn linux_audio_worker(
    player: LinuxPlayer,
    shared_format: Option<PcmFormat>,
    rx: Receiver<AudioJob>,
) {
    // 128 frames (~2.9 ms @ 44.1 kHz) paced strictly to wall-clock time so the OS pipe
    // buffer never fills ahead with queued silence (keeps end-to-end hit SFX latency ~10-15 ms).
    const CHUNK_FRAMES: usize = 128;
    const PREROLL_CHUNKS: usize = 2;
    const IDLE_CLOSE: Duration = Duration::from_secs(6);

    let mut voices: [Option<ActiveVoice>; 8] = std::array::from_fn(|_| None);
    let mut stream: Option<(Child, ChildStdin)> = None;
    let mut byte_buf = [0u8; CHUNK_FRAMES * 2 * 2];

    while let Ok(first) = rx.recv() {
        match first {
            AudioJob::Close => {
                close_stream(&mut stream);
                continue;
            }
            AudioJob::Wav(mut wav) => {
                while let Ok(AudioJob::Wav(newer)) = rx.try_recv() {
                    wav = newer;
                }
                play_wav_oneshot(player, &wav);
                continue;
            }
            AudioJob::Warmup => {}
            AudioJob::Pcm { samples, gain } => {
                push_voice(&mut voices, samples, gain);
            }
        }

        let Some(fmt) = shared_format else {
            continue;
        };
        let chunk_samples = CHUNK_FRAMES * fmt.channels as usize;
        let chunk_bytes = chunk_samples * 2;
        let chunk_dur = Duration::from_nanos(
            (CHUNK_FRAMES as u64 * 1_000_000_000) / fmt.sample_rate.max(1) as u64,
        );

        let mut disconnected = false;
        let mut close_requested = false;
        let mut idle_since: Option<Instant> = None;
        let mut next_tick = Instant::now();
        let mut preroll_left = if stream.is_none() { PREROLL_CHUNKS } else { 0 };

        loop {
            // Pace strictly to real-time so the 64 KB kernel pipe never fills with silence.
            if preroll_left > 0 {
                preroll_left -= 1;
            } else {
                while let Some(remaining) = next_tick.checked_duration_since(Instant::now()) {
                    if remaining.is_zero() {
                        break;
                    }
                    match rx.recv_timeout(remaining) {
                        Ok(AudioJob::Pcm { samples, gain }) => {
                            push_voice(&mut voices, samples, gain);
                            idle_since = None;
                        }
                        Ok(AudioJob::Warmup) => {
                            idle_since = None;
                        }
                        Ok(AudioJob::Close) => {
                            close_requested = true;
                            break;
                        }
                        Ok(AudioJob::Wav(_)) => {}
                        Err(RecvTimeoutError::Timeout) => break,
                        Err(RecvTimeoutError::Disconnected) => {
                            disconnected = true;
                            break;
                        }
                    }
                }
            }

            // Drain any additional jobs that arrived right before mixing this chunk.
            if !disconnected && !close_requested {
                loop {
                    match rx.try_recv() {
                        Ok(AudioJob::Pcm { samples, gain }) => {
                            push_voice(&mut voices, samples, gain);
                            idle_since = None;
                        }
                        Ok(AudioJob::Warmup) => {
                            idle_since = None;
                        }
                        Ok(AudioJob::Close) => {
                            close_requested = true;
                            break;
                        }
                        Ok(AudioJob::Wav(_)) => {}
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            disconnected = true;
                            break;
                        }
                    }
                }
            }

            if disconnected || close_requested {
                for slot in &mut voices {
                    *slot = None;
                }
                close_stream(&mut stream);
                break;
            }

            if !voices.iter().any(|v| v.is_some()) {
                let since = *idle_since.get_or_insert_with(Instant::now);
                if since.elapsed() >= IDLE_CLOSE {
                    close_stream(&mut stream);
                    break;
                }
            }

            if stream.is_none() {
                stream = spawn_raw_stream(player, fmt);
                if stream.is_none() {
                    for slot in &mut voices {
                        *slot = None;
                    }
                    break;
                }
                next_tick = Instant::now();
            }

            for i in 0..chunk_samples {
                let mut acc = 0.0f32;
                for slot in &mut voices {
                    if let Some(voice) = slot {
                        if voice.cursor < voice.samples.len() {
                            acc += voice.samples[voice.cursor] as f32 * voice.gain;
                            voice.cursor += 1;
                        }
                        if voice.cursor >= voice.samples.len() {
                            *slot = None;
                        }
                    }
                }
                let s = acc.round().clamp(i16::MIN as f32, i16::MAX as f32) as i16;
                let le = s.to_le_bytes();
                byte_buf[i * 2] = le[0];
                byte_buf[i * 2 + 1] = le[1];
            }

            if let Some((_, stdin)) = stream.as_mut()
                && stdin.write_all(&byte_buf[..chunk_bytes]).is_err()
            {
                close_stream(&mut stream);
                break;
            }

            let now = Instant::now();
            next_tick = (next_tick + chunk_dur).max(now);
        }

        if disconnected {
            break;
        }
    }

    close_stream(&mut stream);
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn spawn_audio_worker(_shared_format: Option<PcmFormat>) -> AudioWorker {
    (None, None)
}
