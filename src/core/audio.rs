//! Global hit/miss sound effects for all aim-training tasks.
//! Decodes 16-bit PCM WAV buffers once at startup and mixes overlapping shots into a
//! single persistent raw-PCM audio stream on Linux (auto-suspending when idle) so rapid
//! shots have zero per-shot process spawn overhead and minimal latency.

use std::sync::Arc;
use std::sync::mpsc::SyncSender;
use std::thread::JoinHandle;

use bevy::prelude::*;

use crate::core::audio_worker::{AudioJob, PcmFormat, spawn_audio_worker};
use crate::core::config::Settings;
use crate::core::hit::{GameplaySet, Miss, TargetHit};
use crate::core::state::AppState;

const EMBEDDED_HIT_WAV: &[u8] = include_bytes!("../../assets/audio/hitmarker.wav");
const EMBEDDED_MISS_WAV: &[u8] = include_bytes!("../../assets/audio/miss.wav");

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_sound_bank)
            .add_systems(OnEnter(AppState::Countdown), warmup_audio_stream)
            .add_systems(OnEnter(AppState::SensFinderPlaying), warmup_audio_stream)
            .add_systems(OnEnter(AppState::Menu), close_audio_stream)
            .add_systems(OnEnter(AppState::Results), close_audio_stream)
            .add_systems(OnEnter(AppState::SensFinderSetup), close_audio_stream)
            .add_systems(OnEnter(AppState::SensFinderResults), close_audio_stream)
            .add_systems(
                Update,
                play_hit_miss_sounds.in_set(GameplaySet::Feedback).run_if(
                    |s: Res<State<AppState>>| matches!(*s.get(), AppState::Playing | AppState::SensFinderPlaying),
                ),
            );
    }
}

fn warmup_audio_stream(settings: Res<Settings>, bank: Option<Res<SoundBank>>) {
    if !settings.audio.enabled || settings.audio.volume == 0 {
        return;
    }
    if let Some(bank) = bank
        && bank.pcm_hit.is_some()
        && let Some(tx) = bank.tx.as_ref()
    {
        let _ = tx.try_send(AudioJob::Warmup);
    }
}

fn close_audio_stream(bank: Option<Res<SoundBank>>) {
    if let Some(bank) = bank
        && let Some(tx) = bank.tx.as_ref()
    {
        let _ = tx.try_send(AudioJob::Close);
    }
}

#[derive(Clone)]
struct PcmClip {
    format: PcmFormat,
    samples: Arc<[i16]>,
}

#[derive(Resource)]
struct SoundBank {
    raw_hit: Vec<u8>,
    raw_miss: Vec<u8>,
    pcm_hit: Option<PcmClip>,
    pcm_miss: Option<PcmClip>,
    cached_volume: u32,
    scaled_hit: Arc<[u8]>,
    scaled_miss: Arc<[u8]>,
    tx: Option<SyncSender<AudioJob>>,
    worker: Option<JoinHandle<()>>,
}

impl Drop for SoundBank {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn load_wav_or_fallback(rel_path: &str, fallback: &[u8]) -> Vec<u8> {
    if let Ok(bytes) = std::fs::read(rel_path) {
        return bytes;
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
        && let Ok(bytes) = std::fs::read(dir.join(rel_path))
    {
        return bytes;
    }
    fallback.to_vec()
}

fn load_sound_bank(mut commands: Commands, settings: Option<Res<Settings>>) {
    let raw_hit = load_wav_or_fallback("assets/audio/hitmarker.wav", EMBEDDED_HIT_WAV);
    let raw_miss = load_wav_or_fallback("assets/audio/miss.wav", EMBEDDED_MISS_WAV);
    let pcm_hit = decode_pcm16_wav(&raw_hit);
    let pcm_miss = decode_pcm16_wav(&raw_miss);
    let shared_format = match (&pcm_hit, &pcm_miss) {
        (Some(h), Some(m)) if h.format == m.format && (1..=2).contains(&h.format.channels) => {
            Some(h.format)
        }
        _ => None,
    };

    let vol = settings.map(|s| s.audio.volume.min(100)).unwrap_or(80);
    let gain = vol as f32 / 100.0;
    let (scaled_hit, scaled_miss) = if shared_format.is_some() {
        (Arc::from([]), Arc::from([]))
    } else {
        (
            scale_pcm16_wav(&raw_hit, gain).into(),
            scale_pcm16_wav(&raw_miss, gain).into(),
        )
    };

    let (tx, worker) = spawn_audio_worker(shared_format);

    let (raw_hit, raw_miss) = if shared_format.is_some() {
        (Vec::new(), Vec::new())
    } else {
        (raw_hit, raw_miss)
    };

    commands.insert_resource(SoundBank {
        raw_hit,
        raw_miss,
        pcm_hit: if shared_format.is_some() { pcm_hit } else { None },
        pcm_miss: if shared_format.is_some() { pcm_miss } else { None },
        cached_volume: vol,
        scaled_hit,
        scaled_miss,
        tx,
        worker,
    });
}

fn play_hit_miss_sounds(
    mut hits: MessageReader<TargetHit>,
    mut misses: MessageReader<Miss>,
    settings: Res<Settings>,
    bank: Option<ResMut<SoundBank>>,
) {
    let mut hit_fired = false;
    for _ in hits.read() {
        hit_fired = true;
    }
    let mut miss_fired = false;
    for _ in misses.read() {
        miss_fired = true;
    }

    if !settings.audio.enabled || settings.audio.volume == 0 || (!hit_fired && !miss_fired) {
        return;
    }
    let Some(mut bank) = bank else {
        return;
    };

    let vol = settings.audio.volume.min(100);
    let gain = vol as f32 / 100.0;

    if let (Some(hit_clip), Some(miss_clip)) = (&bank.pcm_hit, &bank.pcm_miss) {
        if let Some(tx) = bank.tx.as_ref() {
            let samples = if hit_fired {
                Arc::clone(&hit_clip.samples)
            } else {
                Arc::clone(&miss_clip.samples)
            };
            let _ = tx.try_send(AudioJob::Pcm { samples, gain });
        }
        return;
    }

    if bank.cached_volume != vol {
        bank.scaled_hit = scale_pcm16_wav(&bank.raw_hit, gain).into();
        bank.scaled_miss = scale_pcm16_wav(&bank.raw_miss, gain).into();
        bank.cached_volume = vol;
    }

    let Some(tx) = bank.tx.as_ref() else {
        return;
    };
    if hit_fired {
        let _ = tx.try_send(AudioJob::Wav(Arc::clone(&bank.scaled_hit)));
    } else if miss_fired {
        let _ = tx.try_send(AudioJob::Wav(Arc::clone(&bank.scaled_miss)));
    }
}

/// Validates that the WAV file contains uncompressed 16-bit PCM (`format == 1`, `bits == 16`)
/// and returns `(PcmFormat, data_start, data_end)`.
fn parse_pcm16_wav(wav: &[u8]) -> Option<(PcmFormat, usize, usize)> {
    if wav.len() < 12 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return None;
    }
    let mut offset = 12usize;
    let mut fmt: Option<PcmFormat> = None;
    let mut data_range = None;

    while offset + 8 <= wav.len() {
        let id = &wav[offset..offset + 4];
        let size = u32::from_le_bytes([
            wav[offset + 4],
            wav[offset + 5],
            wav[offset + 6],
            wav[offset + 7],
        ]) as usize;
        let data_start = offset + 8;
        let data_end = data_start.saturating_add(size).min(wav.len());

        if id == b"fmt " && data_end >= data_start.saturating_add(16) {
            let audio_format = u16::from_le_bytes([wav[data_start], wav[data_start + 1]]);
            let channels = u16::from_le_bytes([wav[data_start + 2], wav[data_start + 3]]);
            let sample_rate = u32::from_le_bytes([
                wav[data_start + 4],
                wav[data_start + 5],
                wav[data_start + 6],
                wav[data_start + 7],
            ]);
            let bits_per_sample = u16::from_le_bytes([wav[data_start + 14], wav[data_start + 15]]);
            if audio_format == 1 && bits_per_sample == 16 && channels > 0 && sample_rate > 0 {
                fmt = Some(PcmFormat {
                    sample_rate,
                    channels,
                });
            }
        } else if id == b"data" {
            data_range = Some((data_start, data_end));
        }

        let step = size.saturating_add(size & 1);
        let next = data_start.saturating_add(step);
        if next <= offset {
            break;
        }
        offset = next;
    }

    let format = fmt?;
    let (start, end) = data_range?;
    Some((format, start, end))
}

fn find_pcm16_data_chunk(wav: &[u8]) -> Option<(usize, usize)> {
    parse_pcm16_wav(wav).map(|(_, start, end)| (start, end))
}

fn decode_pcm16_wav(wav: &[u8]) -> Option<PcmClip> {
    let (format, start, end) = parse_pcm16_wav(wav)?;
    let sample_end = start + ((end - start) & !1);
    let (chunks, _) = wav[start..sample_end].as_chunks::<2>();
    let samples: Vec<i16> = chunks.iter().map(|c| i16::from_le_bytes(*c)).collect();
    Some(PcmClip {
        format,
        samples: samples.into(),
    })
}

/// Scales 16-bit signed little-endian PCM samples in a WAV buffer by `gain` (`0.0..=1.0`).
pub fn scale_pcm16_wav(wav: &[u8], gain: f32) -> Vec<u8> {
    let mut out = wav.to_vec();
    if (gain - 1.0).abs() < 1e-4 {
        return out;
    }
    let Some((start, end)) = find_pcm16_data_chunk(&out) else {
        return out;
    };
    let clamped_gain = gain.clamp(0.0, 1.0);
    let sample_end = start + ((end - start) & !1);
    let (samples, _) = out[start..sample_end].as_chunks_mut::<2>();
    for chunk in samples {
        let sample = i16::from_le_bytes(*chunk);
        let scaled = (sample as f32 * clamped_gain)
            .round()
            .clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        *chunk = scaled.to_le_bytes();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_embedded_wav_samples() {
        let half = scale_pcm16_wav(EMBEDDED_HIT_WAV, 0.5);
        assert_eq!(half.len(), EMBEDDED_HIT_WAV.len());
        let (start, end) = find_pcm16_data_chunk(&half).expect("valid pcm16 wav data chunk");
        assert!(end > start);

        let muted = scale_pcm16_wav(EMBEDDED_HIT_WAV, 0.0);
        assert!(muted[start..end].iter().all(|&b| b == 0));
    }

    #[test]
    fn rejects_non_pcm_or_corrupt_wav() {
        assert!(find_pcm16_data_chunk(b"NOT_A_WAV").is_none());
        let corrupt = b"RIFF\xff\xff\xff\xffWAVEdata\xff\xff\xff\xff";
        assert!(find_pcm16_data_chunk(corrupt).is_none());
    }
}
