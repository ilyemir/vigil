use rodio::{ChannelCount, OutputStream, OutputStreamBuilder, SampleRate, Source};
use std::f32::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering};
use std::time::Duration;

pub const SAMPLE_RATE: u32 = 48_000;
pub const SCOPE_LEN: usize = 128;
const SCOPE_DECIMATE: usize = 375;

/// Zero-asset procedural acoustic soundscapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Soundscape {
    Off = 0,
    Campfire = 1,
    PinkRain = 2,
    BrownDeep = 3,
    GammaBinaural = 4,
    MechanicalEscapement = 5,
}

impl Soundscape {
    pub const ALL: [Self; 6] = [
        Self::Off,
        Self::Campfire,
        Self::PinkRain,
        Self::BrownDeep,
        Self::GammaBinaural,
        Self::MechanicalEscapement,
    ];

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Campfire,
            2 => Self::PinkRain,
            3 => Self::BrownDeep,
            4 => Self::GammaBinaural,
            5 => Self::MechanicalEscapement,
            _ => Self::Off,
        }
    }

    pub fn label_tr(self) -> &'static str {
        match self {
            Self::Off => "Sessiz",
            Self::Campfire => "Kamp Ateşi",
            Self::PinkRain => "Yağmur",
            Self::BrownDeep => "Kahverengi",
            Self::GammaBinaural => "40Hz Gama",
            Self::MechanicalEscapement => "Tıkırtı",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

/// Lock-free atomic bridge between UI/engine and audio thread.
pub struct SynthShared {
    mode: AtomicU8,
    volume_bits: AtomicU32,
    muted: AtomicBool,
    tick_trigger: AtomicU32,
    scope_samples: [AtomicU32; SCOPE_LEN],
    scope_cursor: AtomicUsize,
}

impl Default for SynthShared {
    fn default() -> Self {
        Self {
            mode: AtomicU8::new(Soundscape::Off as u8),
            volume_bits: AtomicU32::new(0.45_f32.to_bits()),
            muted: AtomicBool::new(false),
            tick_trigger: AtomicU32::new(0),
            scope_samples: std::array::from_fn(|_| AtomicU32::new(0.0_f32.to_bits())),
            scope_cursor: AtomicUsize::new(0),
        }
    }
}

impl SynthShared {
    pub fn mode(&self) -> Soundscape {
        Soundscape::from_u8(self.mode.load(Ordering::Relaxed))
    }

    pub fn set_mode(&self, mode: Soundscape) {
        self.mode.store(mode as u8, Ordering::Relaxed);
    }

    pub fn volume(&self) -> f32 {
        f32::from_bits(self.volume_bits.load(Ordering::Relaxed)).clamp(0.0, 1.0)
    }

    pub fn set_volume(&self, v: f32) {
        self.volume_bits
            .store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn is_muted(&self) -> bool {
        self.muted.load(Ordering::Relaxed)
    }

    pub fn set_muted(&self, m: bool) {
        self.muted.store(m, Ordering::Relaxed);
    }

    pub fn trigger_tick(&self) {
        self.tick_trigger.fetch_add(1, Ordering::Relaxed);
    }

    pub fn snapshot_scope(&self) -> [f32; SCOPE_LEN] {
        let cursor = self.scope_cursor.load(Ordering::Relaxed);
        let mut out = [0.0; SCOPE_LEN];
        for (i, slot) in out.iter_mut().enumerate() {
            let idx = (cursor + i) % SCOPE_LEN;
            *slot = f32::from_bits(self.scope_samples[idx].load(Ordering::Relaxed));
        }
        out
    }

    fn push_scope(&self, sample: f32) {
        let idx = self.scope_cursor.fetch_add(1, Ordering::Relaxed) % SCOPE_LEN;
        self.scope_samples[idx].store(sample.to_bits(), Ordering::Relaxed);
    }
}

/// Fast deterministic Xorshift64 PRNG (zero external dependencies).
struct XorShift64(u64);

impl XorShift64 {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// Uniform float in `[-1.0, 1.0]`.
    fn next_bipolar(&mut self) -> f32 {
        let v = (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        v * 2.0 - 1.0
    }

    /// Uniform float in `[0.0, 1.0]`.
    fn next_unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Paul Kellet 7-state pink noise filter (1/f spectrum).
#[derive(Default)]
struct PinkFilter {
    b0: f32,
    b1: f32,
    b2: f32,
    b3: f32,
    b4: f32,
    b5: f32,
    b6: f32,
}

impl PinkFilter {
    fn process(&mut self, white: f32) -> f32 {
        self.b0 = 0.99886 * self.b0 + white * 0.0555179;
        self.b1 = 0.99332 * self.b1 + white * 0.0750759;
        self.b2 = 0.96900 * self.b2 + white * 0.153_852;
        self.b3 = 0.86650 * self.b3 + white * 0.3104856;
        self.b4 = 0.55000 * self.b4 + white * 0.5329522;
        self.b5 = -0.7616 * self.b5 - white * 0.0168980;
        let out = self.b0 + self.b1 + self.b2 + self.b3 + self.b4 + self.b5 + self.b6 + white * 0.5362;
        self.b6 = white * 0.115926;
        out * 0.11
    }
}

/// Warm speech-masking Brownian noise filter with 380 Hz low-pass & DC block.
#[derive(Default)]
struct BrownFilter {
    integrator: f32,
    lp: f32,
    prev_in: f32,
    dc_out: f32,
}

impl BrownFilter {
    fn process(&mut self, white: f32) -> f32 {
        self.integrator = (self.integrator + white * 0.025).clamp(-1.0, 1.0);
        self.integrator *= 0.998;
        // One-pole low-pass around ~380 Hz at 48 kHz
        let alpha = 0.0485;
        self.lp += (self.integrator - self.lp) * alpha;
        // Gentle DC blocker (~20 Hz)
        let dc = self.lp - self.prev_in + 0.997 * self.dc_out;
        self.prev_in = self.lp;
        self.dc_out = dc;
        (dc * 2.2).clamp(-1.0, 1.0)
    }
}

/// Real-time stereo procedural ambient + mechanical escapement synthesizer.
pub struct ProceduralAmbientSource {
    shared: Arc<SynthShared>,
    rng: XorShift64,
    pink_l: PinkFilter,
    pink_r: PinkFilter,
    brown_l: BrownFilter,
    brown_r: BrownFilter,
    sample_idx: u64,
    emit_right: bool,
    pending_right: f32,
    current_gain: f32,
    drop_env: f32,
    drop_phase: f32,
    drop_freq: f32,
    drop_pan: f32,
    crackle_env: f32,
    crackle_phase: f32,
    crackle_freq: f32,
    crackle_pan: f32,
    hearth_lp_l: f32,
    hearth_lp_r: f32,
    phase_l_200: f32,
    phase_r_240: f32,
    phase_sub_100: f32,
    breath_phase: f32,
    last_tick_seen: u32,
    tick_age: Option<usize>,
    tick_parity: bool,
    scope_decim: usize,
}

impl ProceduralAmbientSource {
    pub fn new(shared: Arc<SynthShared>) -> Self {
        let last_tick_seen = shared.tick_trigger.load(Ordering::Relaxed);
        Self {
            shared,
            rng: XorShift64::new(0x517cc1b7_27220a95),
            pink_l: PinkFilter::default(),
            pink_r: PinkFilter::default(),
            brown_l: BrownFilter::default(),
            brown_r: BrownFilter::default(),
            sample_idx: 0,
            emit_right: false,
            pending_right: 0.0,
            current_gain: 0.0,
            drop_env: 0.0,
            drop_phase: 0.0,
            drop_freq: 1100.0,
            drop_pan: 0.5,
            crackle_env: 0.0,
            crackle_phase: 0.0,
            crackle_freq: 2200.0,
            crackle_pan: 0.5,
            hearth_lp_l: 0.0,
            hearth_lp_r: 0.0,
            phase_l_200: 0.0,
            phase_r_240: 0.0,
            phase_sub_100: 0.0,
            breath_phase: 0.0,
            last_tick_seen,
            tick_age: None,
            tick_parity: false,
            scope_decim: 0,
        }
    }

    /// Generates one stereo frame `(left, right)`. Exposed for deterministic unit testing.
    pub fn next_frame(&mut self) -> (f32, f32) {
        let mode = self.shared.mode();
        let target_gain = if self.shared.is_muted() || mode == Soundscape::Off {
            0.0
        } else {
            self.shared.volume()
        };
        // Exponential smoothing removes clicks when changing volume or modes.
        self.current_gain += (target_gain - self.current_gain) * 0.0004;

        let tick_now = self.shared.tick_trigger.load(Ordering::Relaxed);
        if tick_now != self.last_tick_seen {
            self.last_tick_seen = tick_now;
            if mode == Soundscape::MechanicalEscapement {
                self.tick_age = Some(0);
                self.tick_parity = !self.tick_parity;
            }
        }

        let (mut left, mut right) = match mode {
            Soundscape::Off => (0.0, 0.0),
            Soundscape::Campfire => self.gen_campfire(),
            Soundscape::PinkRain => self.gen_pink_rain(),
            Soundscape::BrownDeep => self.gen_brown_deep(),
            Soundscape::GammaBinaural => self.gen_gamma_binaural(),
            Soundscape::MechanicalEscapement => self.gen_escapement_tick(),
        };

        left = (left * self.current_gain).clamp(-0.95, 0.95);
        right = (right * self.current_gain).clamp(-0.95, 0.95);

        self.scope_decim += 1;
        if self.scope_decim >= SCOPE_DECIMATE {
            self.scope_decim = 0;
            self.shared.push_scope((left + right) * 0.5);
        }

        self.sample_idx = self.sample_idx.wrapping_add(1);
        (left, right)
    }

    fn gen_campfire(&mut self) -> (f32, f32) {
        // Warm low-pass hearth rumble (~160 Hz) swelling gently at 0.22 Hz
        self.breath_phase = (self.breath_phase + 0.22 / SAMPLE_RATE as f32) % 1.0;
        let swell = 0.72 + 0.28 * (self.breath_phase * TAU).sin();
        let wl = self.rng.next_bipolar();
        let wr = self.rng.next_bipolar();
        self.hearth_lp_l += (self.brown_l.process(wl) - self.hearth_lp_l) * 0.022;
        self.hearth_lp_r += (self.brown_r.process(wr) - self.hearth_lp_r) * 0.022;

        // Soft ember bed hiss
        let hiss_l = self.pink_l.process(self.rng.next_bipolar()) * 0.14;
        let hiss_r = self.pink_r.process(self.rng.next_bipolar()) * 0.14;

        let mut l = self.hearth_lp_l * 0.85 * swell + hiss_l;
        let mut r = self.hearth_lp_r * 0.85 * swell + hiss_r;

        // Stochastic crisp wood-crackle snaps (2–5 ms damped resonant bursts)
        if self.crackle_env < 0.002 && self.rng.next_unit() < 0.00055 {
            self.crackle_env = 0.26 + self.rng.next_unit() * 0.34;
            self.crackle_freq = 1600.0 + self.rng.next_unit() * 2200.0;
            self.crackle_pan = 0.15 + self.rng.next_unit() * 0.70;
            self.crackle_phase = 0.0;
        }
        if self.crackle_env > 0.001 {
            self.crackle_phase += self.crackle_freq / SAMPLE_RATE as f32;
            let burst = ((self.crackle_phase * TAU).sin() * 0.6
                + self.rng.next_bipolar() * 0.4)
                * self.crackle_env;
            l += burst * (1.0 - self.crackle_pan);
            r += burst * self.crackle_pan;
            self.crackle_env *= 0.986;
        }

        (l.clamp(-0.95, 0.95), r.clamp(-0.95, 0.95))
    }

    fn gen_pink_rain(&mut self) -> (f32, f32) {
        let wl = self.rng.next_bipolar();
        let wr = self.rng.next_bipolar();
        let mut l = self.pink_l.process(wl) * 0.65;
        let mut r = self.pink_r.process(wr) * 0.65;

        // Slow 0.07 Hz organic rain swell
        self.breath_phase = (self.breath_phase + 0.07 / SAMPLE_RATE as f32) % 1.0;
        let swell = 0.85 + 0.15 * (self.breath_phase * TAU).sin();
        l *= swell;
        r *= 0.85 + 0.15 * ((self.breath_phase + 0.25) * TAU).sin();

        // Occasional resonant rain micro-droplets
        if self.drop_env < 0.001 && self.rng.next_unit() < 0.00018 {
            self.drop_env = 0.14 + self.rng.next_unit() * 0.10;
            self.drop_freq = 820.0 + self.rng.next_unit() * 580.0;
            self.drop_pan = 0.2 + self.rng.next_unit() * 0.6;
            self.drop_phase = 0.0;
        }
        if self.drop_env > 0.0005 {
            self.drop_phase += self.drop_freq / SAMPLE_RATE as f32;
            let drop = (self.drop_phase * TAU).sin() * self.drop_env;
            l += drop * (1.0 - self.drop_pan);
            r += drop * self.drop_pan;
            self.drop_env *= 0.9968;
        }

        (l, r)
    }

    fn gen_brown_deep(&mut self) -> (f32, f32) {
        let wl = self.rng.next_bipolar();
        let wr = self.rng.next_bipolar();
        let l = self.brown_l.process(wl) * 0.72;
        let r = self.brown_r.process(wr) * 0.72;
        (l * 0.85 + r * 0.15, r * 0.85 + l * 0.15)
    }

    fn gen_gamma_binaural(&mut self) -> (f32, f32) {
        // 200 Hz left / 240 Hz right -> 40 Hz Gamma cognitive beat
        self.phase_l_200 = (self.phase_l_200 + 200.0 / SAMPLE_RATE as f32) % 1.0;
        self.phase_r_240 = (self.phase_r_240 + 240.0 / SAMPLE_RATE as f32) % 1.0;
        self.phase_sub_100 = (self.phase_sub_100 + 100.0 / SAMPLE_RATE as f32) % 1.0;

        let sub = (self.phase_sub_100 * TAU).sin() * 0.18;
        let warm_l = self.pink_l.process(self.rng.next_bipolar()) * 0.08;
        let warm_r = self.pink_r.process(self.rng.next_bipolar()) * 0.08;

        let l = (self.phase_l_200 * TAU).sin() * 0.34 + sub + warm_l;
        let r = (self.phase_r_240 * TAU).sin() * 0.34 + sub + warm_r;
        (l, r)
    }

    fn gen_escapement_tick(&mut self) -> (f32, f32) {
        let Some(age) = self.tick_age else {
            return (0.0, 0.0);
        };
        let len = (SAMPLE_RATE as f32 * 0.018) as usize;
        if age >= len {
            self.tick_age = None;
            return (0.0, 0.0);
        }
        let t = age as f32 / SAMPLE_RATE as f32;
        let base_f = if self.tick_parity { 2950.0 } else { 2680.0 };
        let over_f = if self.tick_parity { 4420.0 } else { 3980.0 };
        let env = (-t * 360.0).exp();
        let transient = (-t * 1400.0).exp() * self.rng.next_bipolar() * 0.25;
        let body = ((t * base_f * TAU).sin() * 0.55 + (t * over_f * TAU).sin() * 0.30) * env;
        let out = (body + transient) * 0.72;
        self.tick_age = Some(age + 1);
        (out, out)
    }
}

impl Iterator for ProceduralAmbientSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.emit_right {
            self.emit_right = false;
            Some(self.pending_right)
        } else {
            let (l, r) = self.next_frame();
            self.pending_right = r;
            self.emit_right = true;
            Some(l)
        }
    }
}

impl Source for ProceduralAmbientSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        2
    }

    fn sample_rate(&self) -> SampleRate {
        SAMPLE_RATE
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Finite pre-synthesized stereo one-shot buffer for clicks & chimes.
pub struct VecSource {
    samples: Vec<f32>,
    idx: usize,
}

impl VecSource {
    pub fn from_stereo(samples: Vec<f32>) -> Self {
        Self { samples, idx: 0 }
    }

    #[cfg(test)]
    pub fn as_slice(&self) -> &[f32] {
        &self.samples
    }
}

impl Iterator for VecSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let s = self.samples.get(self.idx).copied()?;
        self.idx += 1;
        Some(s)
    }
}

impl Source for VecSource {
    fn current_span_len(&self) -> Option<usize> {
        Some(self.samples.len().saturating_sub(self.idx))
    }

    fn channels(&self) -> ChannelCount {
        2
    }

    fn sample_rate(&self) -> SampleRate {
        SAMPLE_RATE
    }

    fn total_duration(&self) -> Option<Duration> {
        let frames = self.samples.len() / 2;
        Some(Duration::from_secs_f64(frames as f64 / SAMPLE_RATE as f64))
    }
}

/// Synthesizes a 22ms tactile mechanical chronograph button click.
pub fn synth_pusher_click(volume: f32) -> Vec<f32> {
    let frames = (SAMPLE_RATE as f32 * 0.022) as usize;
    let mut out = Vec::with_capacity(frames * 2);
    let mut phase = 0.0_f32;
    let mut rng = XorShift64::new(0xdead_beef_cafe_1234);
    for i in 0..frames {
        let t = i as f32 / SAMPLE_RATE as f32;
        let freq = 650.0 + 1150.0 * (-t * 180.0).exp();
        phase += freq / SAMPLE_RATE as f32;
        let env = (-t * 210.0).exp();
        let snap = (-t * 950.0).exp() * rng.next_bipolar() * 0.35;
        let s = (((phase * TAU).sin() * 0.55 * env) + snap) * volume * 0.55;
        let c = s.clamp(-0.9, 0.9);
        out.push(c);
        out.push(c);
    }
    out
}

/// Synthesizes a crisp double horological lap-split tick.
pub fn synth_lap_split(volume: f32) -> Vec<f32> {
    let frames = (SAMPLE_RATE as f32 * 0.075) as usize;
    let offset = (SAMPLE_RATE as f32 * 0.042) as usize;
    let mut out = vec![0.0; frames * 2];
    for (start, freq) in [(0usize, 2400.0_f32), (offset, 3150.0_f32)] {
        let pulse_len = (SAMPLE_RATE as f32 * 0.016) as usize;
        for i in 0..pulse_len {
            let idx = start + i;
            if idx >= frames {
                break;
            }
            let t = i as f32 / SAMPLE_RATE as f32;
            let env = (-t * 280.0).exp();
            let s = ((t * freq * TAU).sin() * env * volume * 0.48).clamp(-0.9, 0.9);
            out[idx * 2] += s;
            out[idx * 2 + 1] += s;
        }
    }
    out
}

/// Synthesizes a 2.2s bronze singing-bowl transition chime.
pub fn synth_singing_bowl_chime(volume: f32) -> Vec<f32> {
    let frames = (SAMPLE_RATE as f32 * 2.2) as usize;
    let mut out = Vec::with_capacity(frames * 2);
    let partials = [
        (261.63_f32, 0.45_f32, 1.4_f32),
        (524.5_f32, 0.25_f32, 1.85_f32),
        (789.2_f32, 0.14_f32, 2.4_f32),
        (1182.0_f32, 0.08_f32, 3.1_f32),
    ];
    for i in 0..frames {
        let t = i as f32 / SAMPLE_RATE as f32;
        let attack = (t / 0.014).min(1.0);
        let shimmer_l = 0.92 + 0.08 * (t * 2.5 * TAU).sin();
        let shimmer_r = 0.92 + 0.08 * ((t * 2.5 * TAU) + 1.2).sin();
        let mut sum = 0.0_f32;
        for (freq, amp, decay) in partials {
            sum += (t * freq * TAU).sin() * amp * (-t * decay).exp();
        }
        let base = sum * attack * volume * 0.65;
        out.push((base * shimmer_l).clamp(-0.9, 0.9));
        out.push((base * shimmer_r).clamp(-0.9, 0.9));
    }
    out
}

/// Synthesizes a 1.8s fifth chord celebrating entry into 1.25× Deep Flow.
pub fn synth_deep_flow_chord(volume: f32) -> Vec<f32> {
    let frames = (SAMPLE_RATE as f32 * 1.8) as usize;
    let mut out = Vec::with_capacity(frames * 2);
    let notes = [(293.66_f32, 0.0_f32), (440.0_f32, 0.09_f32), (587.33_f32, 0.18_f32)];
    for i in 0..frames {
        let t = i as f32 / SAMPLE_RATE as f32;
        let mut l = 0.0_f32;
        let mut r = 0.0_f32;
        for (idx, (freq, delay)) in notes.iter().enumerate() {
            if t >= *delay {
                let lt = t - *delay;
                let env = (lt / 0.02).min(1.0) * (-lt * 2.1).exp();
                let s = (lt * *freq * TAU).sin() * 0.28 * env;
                let pan = 0.35 + idx as f32 * 0.15;
                l += s * (1.0 - pan);
                r += s * pan;
            }
        }
        out.push((l * volume * 1.2).clamp(-0.9, 0.9));
        out.push((r * volume * 1.2).clamp(-0.9, 0.9));
    }
    out
}

/// Graceful audio controller that works silently on headless/busy audio devices.
pub struct AudioEngine {
    _stream: Option<OutputStream>,
    shared: Arc<SynthShared>,
    effects_enabled: bool,
}

impl AudioEngine {
    pub fn new() -> Self {
        let shared = Arc::new(SynthShared::default());
        let stream = match OutputStreamBuilder::open_default_stream() {
            Ok(s) => {
                s.mixer()
                    .add(ProceduralAmbientSource::new(Arc::clone(&shared)));
                Some(s)
            }
            Err(_) => None,
        };
        Self {
            _stream: stream,
            shared,
            effects_enabled: true,
        }
    }

    /// Headless constructor used for smoke/unit tests without touching OS audio.
    pub fn new_silent() -> Self {
        Self {
            _stream: None,
            shared: Arc::new(SynthShared::default()),
            effects_enabled: true,
        }
    }

    pub fn has_device(&self) -> bool {
        self._stream.is_some()
    }

    pub fn mode(&self) -> Soundscape {
        self.shared.mode()
    }

    pub fn set_mode(&self, mode: Soundscape) {
        self.shared.set_mode(mode);
    }

    pub fn volume(&self) -> f32 {
        self.shared.volume()
    }

    pub fn set_volume(&self, v: f32) {
        self.shared.set_volume(v);
    }

    pub fn is_muted(&self) -> bool {
        self.shared.is_muted()
    }

    pub fn toggle_mute(&self) {
        self.shared.set_muted(!self.shared.is_muted());
    }

    pub fn trigger_tick(&self) {
        self.shared.trigger_tick();
    }

    pub fn snapshot_scope(&self) -> [f32; SCOPE_LEN] {
        self.shared.snapshot_scope()
    }

    /// Populates the oscilloscope ring with a synthetic harmonic waveform for demo captures.
    pub fn seed_demo_waveform(&self) {
        for i in 0..SCOPE_LEN {
            let t = i as f32 / SCOPE_LEN as f32 * TAU * 3.0;
            let env = 0.65 + 0.35 * (i as f32 / SCOPE_LEN as f32 * std::f32::consts::PI).sin();
            let s = (t.sin() * 0.55 + (t * 3.0 + 0.4).sin() * 0.22 + (t * 5.0).sin() * 0.08)
                * env
                * 0.58;
            self.shared.push_scope(s);
        }
    }

    fn play_oneshot(&self, samples: Vec<f32>) {
        if !self.effects_enabled || self.is_muted() {
            return;
        }
        if let Some(stream) = &self._stream {
            stream.mixer().add(VecSource::from_stereo(samples));
        }
    }

    pub fn play_pusher_click(&self) {
        self.play_oneshot(synth_pusher_click(self.volume().max(0.2)));
    }

    pub fn play_lap_split(&self) {
        self.play_oneshot(synth_lap_split(self.volume().max(0.2)));
    }

    pub fn play_singing_bowl_chime(&self) {
        self.play_oneshot(synth_singing_bowl_chime(self.volume().max(0.3)));
    }

    pub fn play_deep_flow_chord(&self) {
        self.play_oneshot(synth_deep_flow_chord(self.volume().max(0.3)));
    }
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_clean_stereo(samples: &[f32]) {
        assert!(!samples.is_empty());
        assert!(samples.len().is_multiple_of(2));
        for &s in samples {
            assert!(s.is_finite(), "non-finite sample detected");
            assert!((-1.0..=1.0).contains(&s), "sample out of bounds: {s}");
        }
    }

    #[test]
    fn dsp_ambient_modes_and_oscilloscope() {
        let shared = Arc::new(SynthShared::default());
        shared.set_volume(0.8);
        let mut src = ProceduralAmbientSource::new(Arc::clone(&shared));

        for mode in [
            Soundscape::Campfire,
            Soundscape::PinkRain,
            Soundscape::BrownDeep,
            Soundscape::GammaBinaural,
        ] {
            shared.set_mode(mode);
            let mut max_abs = 0.0_f32;
            let mut diff_lr = 0.0_f32;
            for _ in 0..4800 {
                let (l, r) = src.next_frame();
                assert!(l.is_finite() && r.is_finite());
                assert!((-1.0..=1.0).contains(&l) && (-1.0..=1.0).contains(&r));
                max_abs = max_abs.max(l.abs()).max(r.abs());
                diff_lr = diff_lr.max((l - r).abs());
            }
            assert!(max_abs > 0.01, "{mode:?} produced silence");
            assert!(diff_lr > 0.001, "{mode:?} should have stereo decorrelation/beat");
        }

        // Mechanical escapement produces impulse when tick_trigger advances
        shared.set_mode(Soundscape::MechanicalEscapement);
        shared.trigger_tick();
        let mut tick_energy = 0.0_f32;
        for _ in 0..1000 {
            let (l, r) = src.next_frame();
            assert!(l.is_finite() && r.is_finite());
            tick_energy += l.abs() + r.abs();
        }
        assert!(tick_energy > 1.0, "escapement tick should produce audible impulse");

        let scope = shared.snapshot_scope();
        assert!(scope.iter().all(|s| s.is_finite() && (-1.0..=1.0).contains(s)));
        assert!(scope.iter().any(|s| s.abs() > 0.001));
    }

    #[test]
    fn oneshot_synthesizers_produce_valid_buffers() {
        assert_clean_stereo(&synth_pusher_click(0.7));
        assert_clean_stereo(&synth_lap_split(0.7));
        assert_clean_stereo(&synth_singing_bowl_chime(0.7));
        assert_clean_stereo(&synth_deep_flow_chord(0.7));

        let vs = VecSource::from_stereo(synth_pusher_click(0.5));
        assert_eq!(vs.channels(), 2);
        assert_eq!(vs.sample_rate(), SAMPLE_RATE);
        assert!(!vs.as_slice().is_empty());
    }
}
