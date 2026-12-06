//! The PC speaker: a square wave at whatever tone the game last set,
//! switched on the game's own clock. The game thread queues (time,
//! frequency) changes in [`Shared::speaker`]; this plays them a little
//! behind real time, so a burst of `Sound` calls with no delay between
//! them (the games' buzzes and warbles) comes out as the PC made it.

use crate::dos::Shared;
use rodio::Source;
use std::num::NonZero;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

const RATE: u32 = 44_100;
/// How far behind the game's clock the speaker plays, in microseconds:
/// room for the game thread's sleeps and the audio buffer.
const LAG: u64 = 60_000;
const VOLUME: f32 = 0.12;

struct Speaker {
    sh: Arc<Shared>,
    /// Microseconds on the shared clock at sample 0.
    base: u64,
    n: u64,
    freq: u32,
    phase: f64,
}

impl Iterator for Speaker {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let now = self.base + self.n * 1_000_000 / RATE as u64;
        self.n += 1;
        if self.n % 64 == 1 || self.freq != 0 {
            if let Ok(mut q) = self.sh.speaker.try_lock() {
                // a long way behind (the machine stalled): jump to the present
                while q.len() > 1 && q[1].0 + 500_000 < now {
                    q.pop_front();
                }
                while let Some(&(t, f)) = q.front() {
                    if t > now {
                        break;
                    }
                    q.pop_front();
                    self.freq = f;
                }
            }
        }
        if self.freq == 0 || !self.sh.sound_on.load(Ordering::Relaxed) {
            self.phase = 0.0;
            return Some(0.0);
        }
        self.phase += self.freq as f64 / RATE as f64;
        if self.phase >= 1.0 {
            self.phase -= self.phase.floor();
        }
        Some(if self.phase < 0.5 { VOLUME } else { -VOLUME })
    }
}

impl Source for Speaker {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> rodio::ChannelCount {
        NonZero::new(1).unwrap()
    }
    fn sample_rate(&self) -> rodio::SampleRate {
        NonZero::new(RATE).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// The open sound device; dropping it stops the speaker.
pub struct Audio {
    _sink: Option<rodio::MixerDeviceSink>,
}

impl Audio {
    /// Opens the default output and starts the speaker, unless `off`.
    pub fn new(sh: &Arc<Shared>, off: bool) -> Audio {
        if off {
            return Audio { _sink: None };
        }
        match rodio::DeviceSinkBuilder::open_default_sink() {
            Ok(mut s) => {
                s.log_on_drop(false);
                let base = (sh.start.elapsed().as_micros() as u64).saturating_sub(LAG);
                s.mixer().add(Speaker { sh: sh.clone(), base, n: 0, freq: 0, phase: 0.0 });
                sh.sound_on.store(true, Ordering::Relaxed);
                Audio { _sink: Some(s) }
            }
            Err(e) => {
                log::warn!("no audio: {e}");
                Audio { _sink: None }
            }
        }
    }
}
