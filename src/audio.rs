use rodio::{OutputStream, Sink, Source};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const SAMPLE_RATE: u32 = 44_100;

#[derive(Debug, Clone, Copy)]
pub struct MixerLevels {
    pub rain: f32,
    pub brown: f32,
    pub room: f32,
    pub muted: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum ChimeKind {
    FocusDone,
    BreakDone,
}

pub struct AudioEngine {
    levels: Arc<Mutex<MixerLevels>>,
    chime_tx: std::sync::mpsc::Sender<ChimeKind>,
}

impl AudioEngine {
    pub fn new(initial: MixerLevels) -> Self {
        let levels = Arc::new(Mutex::new(initial));
        let thread_levels = Arc::clone(&levels);
        let (chime_tx, chime_rx) = std::sync::mpsc::channel::<ChimeKind>();

        thread::spawn(move || {
            let Ok((_stream, handle)) = OutputStream::try_default() else {
                return;
            };
            if let Ok(sink) = Sink::try_new(&handle) {
                sink.append(MixerSource::new(thread_levels));
                sink.play();

                while let Ok(kind) = chime_rx.recv() {
                    if let Ok(chime_sink) = Sink::try_new(&handle) {
                        chime_sink.set_volume(0.88);
                        chime_sink.append(ChimeSource::new(kind));
                        chime_sink.detach();
                    }
                }
                sink.stop();
            }
        });

        Self { levels, chime_tx }
    }

    pub fn update_levels(&self, rain: f32, brown: f32, room: f32, muted: bool) {
        if let Ok(mut guard) = self.levels.lock() {
            guard.rain = rain.clamp(0.0, 1.0);
            guard.brown = brown.clamp(0.0, 1.0);
            guard.room = room.clamp(0.0, 1.0);
            guard.muted = muted;
        }
    }

    pub fn play_chime(&self, kind: ChimeKind) {
        let _ = self.chime_tx.send(kind);
    }
}

struct Rng(u64);

impl Rng {
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        ((x >> 40) as f32 / ((1u64 << 24) as f32)) * 2.0 - 1.0
    }
}

struct MixerSource {
    levels: Arc<Mutex<MixerLevels>>,
    target_rain: f32,
    target_brown: f32,
    target_room: f32,
    cur_rain: f32,
    cur_brown: f32,
    cur_room: f32,
    rng: Rng,
    b: [f32; 7],
    brown: f32,
    rain_lp: f32,
    rain_hp_in: f32,
    rain_hp_out: f32,
    brown_lp: f32,
    room_lp: f32,
    room_hp_in: f32,
    room_hp_out: f32,
    idx: u64,
}

impl MixerSource {
    fn new(levels: Arc<Mutex<MixerLevels>>) -> Self {
        Self {
            levels,
            target_rain: 0.0,
            target_brown: 0.0,
            target_room: 0.0,
            cur_rain: 0.0,
            cur_brown: 0.0,
            cur_room: 0.0,
            rng: Rng(0x9E37_79B9_7F4A_7C15),
            b: [0.0; 7],
            brown: 0.0,
            rain_lp: 0.0,
            rain_hp_in: 0.0,
            rain_hp_out: 0.0,
            brown_lp: 0.0,
            room_lp: 0.0,
            room_hp_in: 0.0,
            room_hp_out: 0.0,
            idx: 0,
        }
    }

    fn next_pink(&mut self, white: f32) -> f32 {
        self.b[0] = 0.99886 * self.b[0] + white * 0.0555179;
        self.b[1] = 0.99332 * self.b[1] + white * 0.0750759;
        self.b[2] = 0.96900 * self.b[2] + white * 0.153_852;
        self.b[3] = 0.86650 * self.b[3] + white * 0.3104856;
        self.b[4] = 0.55000 * self.b[4] + white * 0.5329522;
        self.b[5] = -0.7616 * self.b[5] - white * 0.0168980;
        let out = (self.b[0]
            + self.b[1]
            + self.b[2]
            + self.b[3]
            + self.b[4]
            + self.b[5]
            + self.b[6]
            + white * 0.5362)
            * 0.048;
        self.b[6] = white * 0.115926;
        out
    }
}

impl Iterator for MixerSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.idx.is_multiple_of(256) {
            if let Ok(guard) = self.levels.try_lock() {
                if guard.muted {
                    self.target_rain = 0.0;
                    self.target_brown = 0.0;
                    self.target_room = 0.0;
                } else {
                    self.target_rain = guard.rain;
                    self.target_brown = guard.brown;
                    self.target_room = guard.room;
                }
            }
        }

        let smooth = 0.0008f32;
        self.cur_rain += (self.target_rain - self.cur_rain) * smooth;
        self.cur_brown += (self.target_brown - self.cur_brown) * smooth;
        self.cur_room += (self.target_room - self.cur_room) * smooth;

        let t = self.idx as f32 / SAMPLE_RATE as f32;
        self.idx = self.idx.wrapping_add(1);

        if self.cur_rain < 0.0005 && self.cur_brown < 0.0005 && self.cur_room < 0.0005 {
            return Some(0.0);
        }

        let white = self.rng.next_f32();
        let pink = self.next_pink(white);

        let mut sample = 0.0f32;

        if self.cur_rain >= 0.0005 {
            let lfo = 0.88 + 0.12 * (t * 0.11 * std::f32::consts::TAU).sin();
            self.rain_lp += 0.16 * (pink - self.rain_lp);
            let hp = self.rain_lp - self.rain_hp_in + 0.985 * self.rain_hp_out;
            self.rain_hp_in = self.rain_lp;
            self.rain_hp_out = hp;
            sample += hp * 0.95 * lfo * self.cur_rain;
        }

        if self.cur_brown >= 0.0005 {
            self.brown = (self.brown + 0.02 * white) / 1.02;
            let b = self.brown * 1.9;
            self.brown_lp += 0.06 * (b - self.brown_lp);
            sample += self.brown_lp * 0.85 * self.cur_brown;
        }

        if self.cur_room >= 0.0005 {
            self.room_lp += 0.08 * (pink - self.room_lp);
            let hp = self.room_lp - self.room_hp_in + 0.992 * self.room_hp_out;
            self.room_hp_in = self.room_lp;
            self.room_hp_out = hp;
            sample += hp * 0.70 * self.cur_room;
        }

        Some(sample.clamp(-0.9, 0.9))
    }
}

impl Source for MixerSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        1
    }

    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

struct ChimeSource {
    kind: ChimeKind,
    idx: u64,
    total: u64,
}

impl ChimeSource {
    fn new(kind: ChimeKind) -> Self {
        let dur_secs = match kind {
            ChimeKind::FocusDone => 2.35,
            ChimeKind::BreakDone => 1.45,
        };
        Self {
            kind,
            idx: 0,
            total: (SAMPLE_RATE as f32 * dur_secs) as u64,
        }
    }

    fn bell_note(t: f32, start: f32, freq: f32, peak: f32, attack_s: f32, decay: f32) -> f32 {
        if t < start {
            return 0.0;
        }
        let dt = t - start;
        let attack = (dt / attack_s).min(1.0);
        let env = attack * (-dt / decay).exp();
        let f1 = (dt * freq * std::f32::consts::TAU).sin();
        let f2 = (dt * freq * 2.0 * std::f32::consts::TAU).sin() * 0.24;
        let f3 = (dt * freq * 3.0 * std::f32::consts::TAU).sin() * 0.08;
        (f1 + f2 + f3) * env * peak
    }
}

impl Iterator for ChimeSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.idx >= self.total {
            return None;
        }
        let t = self.idx as f32 / SAMPLE_RATE as f32;
        self.idx += 1;

        let out = match self.kind {
            ChimeKind::FocusDone => {
                // Distinct ascending C5 -> E5 -> G5 -> C6 resonant completion chime
                let n1 = Self::bell_note(t, 0.00, 523.25, 0.30, 0.008, 0.42);
                let n2 = Self::bell_note(t, 0.14, 659.25, 0.28, 0.008, 0.46);
                let n3 = Self::bell_note(t, 0.28, 783.99, 0.28, 0.008, 0.52);
                let n4 = Self::bell_note(t, 0.44, 1046.50, 0.26, 0.008, 0.72);
                n1 + n2 + n3 + n4
            }
            ChimeKind::BreakDone => {
                // Crisp, brisk two-pulse G5 -> C6 cue so break end sounds clearly different
                let n1 = Self::bell_note(t, 0.00, 783.99, 0.30, 0.006, 0.28);
                let n2 = Self::bell_note(t, 0.22, 1046.50, 0.32, 0.006, 0.45);
                n1 + n2
            }
        };
        Some(out.clamp(-0.92, 0.92))
    }
}

impl Source for ChimeSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        1
    }

    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32(match self.kind {
            ChimeKind::FocusDone => 2.35,
            ChimeKind::BreakDone => 1.45,
        }))
    }
}
