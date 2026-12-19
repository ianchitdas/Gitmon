use rodio::{OutputStream, OutputStreamHandle, Sink, Source};
use std::time::Duration;

#[derive(Clone, Copy)]
pub enum SfxEvent {
    Click,
    Hatch,
    Sync,
    Evolve,
    Error,
}

struct SquareNote {
    freq: f32,
    sample_rate: u32,
    total_samples: usize,
    pos: usize,
    volume: f32,
}

impl SquareNote {
    fn new(freq: f32, duration_ms: u64, volume: f32) -> Self {
        let sample_rate = 44_100;
        let total_samples = ((sample_rate as u64 * duration_ms) / 1000) as usize;
        Self {
            freq,
            sample_rate,
            total_samples,
            pos: 0,
            volume,
        }
    }
}

impl Iterator for SquareNote {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.total_samples {
            return None;
        }
        let t = self.pos as f32 / self.sample_rate as f32;
        let env = 1.0 - (self.pos as f32 / self.total_samples as f32) * 0.65;
        let wave = if (t * self.freq).fract() < 0.5 { 1.0 } else { -1.0 };
        self.pos += 1;
        Some(wave * self.volume * env)
    }
}

impl Source for SquareNote {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        1
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_millis(
            (self.total_samples as u64 * 1000) / self.sample_rate as u64,
        ))
    }
}

pub struct SoundEngine {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
}

impl SoundEngine {
    pub fn new() -> Self {
        match OutputStream::try_default() {
            Ok((stream, handle)) => Self {
                _stream: Some(stream),
                handle: Some(handle),
            },
            Err(_) => Self {
                _stream: None,
                handle: None,
            },
        }
    }

    pub fn play(&self, enabled: bool, event: SfxEvent) {
        if !enabled {
            return;
        }
        let Some(handle) = &self.handle else {
            return;
        };
        let Ok(sink) = Sink::try_new(handle) else {
            return;
        };

        let notes: &[(f32, u64, f32)] = match event {
            SfxEvent::Click => &[(660.0, 45, 0.06)],
            SfxEvent::Sync => &[(587.33, 65, 0.07), (880.0, 110, 0.07)],
            SfxEvent::Hatch => &[
                (523.25, 75, 0.08),
                (659.25, 75, 0.08),
                (783.99, 75, 0.08),
                (1046.50, 160, 0.08),
            ],
            SfxEvent::Evolve => &[
                (392.00, 70, 0.08),
                (493.88, 70, 0.08),
                (587.33, 70, 0.08),
                (783.99, 90, 0.08),
                (987.77, 190, 0.09),
            ],
            SfxEvent::Error => &[(220.0, 90, 0.08), (164.81, 150, 0.08)],
        };

        for &(freq, ms, vol) in notes {
            sink.append(SquareNote::new(freq, ms, vol));
        }
        sink.detach();
    }
}
