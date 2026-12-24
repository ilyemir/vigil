use crate::theme::{Lang, ThemeKind};
use rodio::{ChannelCount, OutputStream, OutputStreamBuilder, SampleRate, Source};
use std::f32::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::time::Duration;

pub const SAMPLE_RATE: u32 = 48_000;
pub const SCOPE_LEN: usize = 128;
const SCOPE_DECIMATE: usize = 375;
pub const CHANNEL_COUNT: usize = 6;

/// Six independently mixable procedural 48 kHz ambient channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmbientChannel {
    Campfire = 0,
    Rain = 1,
    CatPurr = 2,
    BrownDeep = 3,
    GammaBinaural = 4,
    Tick = 5,
}

impl AmbientChannel {
    pub const ALL: [Self; CHANNEL_COUNT] = [
        Self::Campfire,
        Self::Rain,
        Self::CatPurr,
        Self::BrownDeep,
        Self::GammaBinaural,
        Self::Tick,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => match self {
                Self::Campfire => "Campfire",
                Self::Rain => "Rain",
                Self::CatPurr => "Cat Purr",
                Self::BrownDeep => "Deep Hum",
                Self::GammaBinaural => "40Hz Gamma",
                Self::Tick => "Tick",
            },
            Lang::Tr => match self {
                Self::Campfire => "Kamp Ateşi",
                Self::Rain => "Yağmur",
                Self::CatPurr => "Kedi Mırıltısı",
                Self::BrownDeep => "Derin Uğultu",
                Self::GammaBinaural => "40Hz Gama",
                Self::Tick => "Tıkırtı",
            },
        }
    }

    pub fn short_label(self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => match self {
                Self::Campfire => "Fire",
                Self::Rain => "Rain",
                Self::CatPurr => "Purr",
                Self::BrownDeep => "Hum",
                Self::GammaBinaural => "Gamma",
                Self::Tick => "Tick",
            },
            Lang::Tr => match self {
                Self::Campfire => "Ateş",
                Self::Rain => "Yağmur",
                Self::CatPurr => "Kedi",
                Self::BrownDeep => "Uğultu",
                Self::GammaBinaural => "Gama",
                Self::Tick => "Tıkırtı",
            },
        }
    }
}

/// Curated multi-layer ambient mix tailored to each pixel-art world.
pub fn world_preset_levels(theme: ThemeKind) -> [f32; CHANNEL_COUNT] {
    match theme {
        ThemeKind::Knight => [0.78, 0.0, 0.0, 0.14, 0.0, 0.0],
        ThemeKind::Cat => [0.0, 0.62, 0.60, 0.0, 0.0, 0.0],
        ThemeKind::Cyberpunk => [0.0, 0.56, 0.0, 0.18, 0.36, 0.0],
        ThemeKind::Station => [0.0, 0.24, 0.0, 0.64, 0.0, 0.0],
        ThemeKind::Orbit => [0.0, 0.0, 0.0, 0.54, 0.38, 0.0],
    }
}

/// Lock-free atomic bridge between UI/engine and the real-time audio thread.
pub struct SynthShared {
    channel_levels: [AtomicU32; CHANNEL_COUNT],
    volume_bits: AtomicU32,
    muted: AtomicBool,
    tick_trigger: AtomicU32,
    scope_samples: [AtomicU32; SCOPE_LEN],
    scope_cursor: AtomicUsize,
}

impl Default for SynthShared {
    fn default() -> Self {
        Self {
            channel_levels: std::array::from_fn(|_| AtomicU32::new(0.0_f32.to_bits())),
            volume_bits: AtomicU32::new(0.55_f32.to_bits()),
            muted: AtomicBool::new(false),
            tick_trigger: AtomicU32::new(0),
            scope_samples: std::array::from_fn(|_| AtomicU32::new(0.0_f32.to_bits())),
            scope_cursor: AtomicUsize::new(0),
        }
    }
}

impl SynthShared {
    pub fn channel_level(&self, ch: AmbientChannel) -> f32 {
        f32::from_bits(self.channel_levels[ch.index()].load(Ordering::Relaxed)).clamp(0.0, 1.0)
    }

    pub fn set_channel_level(&self, ch: AmbientChannel, v: f32) {
        self.channel_levels[ch.index()].store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn set_levels(&self, levels: [f32; CHANNEL_COUNT]) {
        for (i, v) in levels.into_iter().enumerate() {
            self.channel_levels[i].store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        }
    }

    #[cfg(test)]
    pub fn clear_all_channels(&self) {
        self.set_levels([0.0; CHANNEL_COUNT]);
    }

    pub fn any_active(&self) -> bool {
        self.channel_levels
            .iter()
            .any(|a| f32::from_bits(a.load(Ordering::Relaxed)) > 0.005)
    }

    pub fn active_summary(&self, lang: Lang) -> String {
        if self.is_muted() {
            return match lang {
                Lang::En => "Muted".into(),
                Lang::Tr => "Kapalı".into(),
            };
        }
        let active: Vec<AmbientChannel> = AmbientChannel::ALL
            .into_iter()
            .filter(|&c| self.channel_level(c) > 0.01)
            .collect();
        match active.as_slice() {
            [] => match lang {
                Lang::En => "Off".into(),
                Lang::Tr => "Sessiz".into(),
            },
            [one] => one.label(lang).into(),
            [a, b] => format!("{} + {}", a.short_label(lang), b.short_label(lang)),
            many => match lang {
                Lang::En => format!("{} Layers", many.len()),
                Lang::Tr => format!("{} Katman", many.len()),
            },
        }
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

    fn next_bipolar(&mut self) -> f32 {
        let v = (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        v * 2.0 - 1.0
    }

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
        let alpha = 0.0485;
        self.lp += (self.integrator - self.lp) * alpha;
        let dc = self.lp - self.prev_in + 0.997 * self.dc_out;
        self.prev_in = self.lp;
        self.dc_out = dc;
        (dc * 2.2).clamp(-1.0, 1.0)
    }
}

/// Real-time stereo multi-layer procedural ambient + mechanical escapement mixer.
pub struct ProceduralAmbientSource {
    shared: Arc<SynthShared>,
    rng: XorShift64,
    pink_rain_l: PinkFilter,
    pink_rain_r: PinkFilter,
    pink_fire_l: PinkFilter,
    pink_fire_r: PinkFilter,
    pink_purr: PinkFilter,
    pink_gamma_l: PinkFilter,
    pink_gamma_r: PinkFilter,
    brown_deep_l: BrownFilter,
    brown_deep_r: BrownFilter,
    brown_fire_l: BrownFilter,
    brown_fire_r: BrownFilter,
    sample_idx: u64,
    emit_right: bool,
    pending_right: f32,
    master_gain: f32,
    channel_gains: [f32; CHANNEL_COUNT],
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
    purr_phase: f32,
    purr_breath_phase: f32,
    purr_lp: f32,
    phase_l_200: f32,
    phase_r_240: f32,
    phase_sub_100: f32,
    fire_breath_phase: f32,
    rain_breath_phase: f32,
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
            pink_rain_l: PinkFilter::default(),
            pink_rain_r: PinkFilter::default(),
            pink_fire_l: PinkFilter::default(),
            pink_fire_r: PinkFilter::default(),
            pink_purr: PinkFilter::default(),
            pink_gamma_l: PinkFilter::default(),
            pink_gamma_r: PinkFilter::default(),
            brown_deep_l: BrownFilter::default(),
            brown_deep_r: BrownFilter::default(),
            brown_fire_l: BrownFilter::default(),
            brown_fire_r: BrownFilter::default(),
            sample_idx: 0,
            emit_right: false,
            pending_right: 0.0,
            master_gain: 0.0,
            channel_gains: [0.0; CHANNEL_COUNT],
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
            purr_phase: 0.0,
            purr_breath_phase: 0.0,
            purr_lp: 0.0,
            phase_l_200: 0.0,
            phase_r_240: 0.0,
            phase_sub_100: 0.0,
            fire_breath_phase: 0.0,
            rain_breath_phase: 0.0,
            last_tick_seen,
            tick_age: None,
            tick_parity: false,
            scope_decim: 0,
        }
    }

    /// Generates one stereo frame `(left, right)`. Exposed for deterministic unit testing.
    pub fn next_frame(&mut self) -> (f32, f32) {
        let target_master = if self.shared.is_muted() {
            0.0
        } else {
            self.shared.volume()
        };
        self.master_gain += (target_master - self.master_gain) * 0.0008;

        for (i, ch) in AmbientChannel::ALL.into_iter().enumerate() {
            let target = self.shared.channel_level(ch);
            self.channel_gains[i] += (target - self.channel_gains[i]) * 0.0008;
        }

        let tick_now = self.shared.tick_trigger.load(Ordering::Relaxed);
        if tick_now != self.last_tick_seen {
            self.last_tick_seen = tick_now;
            if self.shared.channel_level(AmbientChannel::Tick) > 0.01 {
                self.tick_age = Some(0);
                self.tick_parity = !self.tick_parity;
            }
        }

        let mut sum_l = 0.0_f32;
        let mut sum_r = 0.0_f32;

        if self.channel_gains[0] > 0.0005 {
            let (l, r) = self.gen_campfire();
            sum_l += l * self.channel_gains[0];
            sum_r += r * self.channel_gains[0];
        }
        if self.channel_gains[1] > 0.0005 {
            let (l, r) = self.gen_pink_rain();
            sum_l += l * self.channel_gains[1];
            sum_r += r * self.channel_gains[1];
        }
        if self.channel_gains[2] > 0.0005 {
            let (l, r) = self.gen_cat_purr();
            sum_l += l * self.channel_gains[2];
            sum_r += r * self.channel_gains[2];
        }
        if self.channel_gains[3] > 0.0005 {
            let (l, r) = self.gen_brown_deep();
            sum_l += l * self.channel_gains[3];
            sum_r += r * self.channel_gains[3];
        }
        if self.channel_gains[4] > 0.0005 {
            let (l, r) = self.gen_gamma_binaural();
            sum_l += l * self.channel_gains[4];
            sum_r += r * self.channel_gains[4];
        }
        if self.channel_gains[5] > 0.0005 || self.tick_age.is_some() {
            let (l, r) = self.gen_escapement_tick();
            sum_l += l * self.channel_gains[5];
            sum_r += r * self.channel_gains[5];
        }

        // Smooth soft-knee saturation prevents clipping even when all 6 layers run at 100%.
        let left = (sum_l * self.master_gain).tanh() * 0.92;
        let right = (sum_r * self.master_gain).tanh() * 0.92;

        self.scope_decim += 1;
        if self.scope_decim >= SCOPE_DECIMATE {
            self.scope_decim = 0;
            self.shared.push_scope((left + right) * 0.5);
        }

        self.sample_idx = self.sample_idx.wrapping_add(1);
        (left, right)
    }

    fn gen_campfire(&mut self) -> (f32, f32) {
        self.fire_breath_phase = (self.fire_breath_phase + 0.22 / SAMPLE_RATE as f32) % 1.0;
        let swell = 0.72 + 0.28 * (self.fire_breath_phase * TAU).sin();
        let wl = self.rng.next_bipolar();
        let wr = self.rng.next_bipolar();
        self.hearth_lp_l += (self.brown_fire_l.process(wl) - self.hearth_lp_l) * 0.022;
        self.hearth_lp_r += (self.brown_fire_r.process(wr) - self.hearth_lp_r) * 0.022;

        let hiss_l = self.pink_fire_l.process(self.rng.next_bipolar()) * 0.14;
        let hiss_r = self.pink_fire_r.process(self.rng.next_bipolar()) * 0.14;

        let mut l = self.hearth_lp_l * 0.85 * swell + hiss_l;
        let mut r = self.hearth_lp_r * 0.85 * swell + hiss_r;

        if self.crackle_env < 0.002 && self.rng.next_unit() < 0.00055 {
            self.crackle_env = 0.28 + self.rng.next_unit() * 0.34;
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
        let mut l = self.pink_rain_l.process(wl) * 0.62;
        let mut r = self.pink_rain_r.process(wr) * 0.62;

        self.rain_breath_phase = (self.rain_breath_phase + 0.07 / SAMPLE_RATE as f32) % 1.0;
        let swell = 0.85 + 0.15 * (self.rain_breath_phase * TAU).sin();
        l *= swell;
        r *= 0.85 + 0.15 * ((self.rain_breath_phase + 0.25) * TAU).sin();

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

    /// Cozy 26 Hz rhythmic sleeping-cat purr with inhale/exhale breathing modulation.
    fn gen_cat_purr(&mut self) -> (f32, f32) {
        self.purr_breath_phase = (self.purr_breath_phase + 0.28 / SAMPLE_RATE as f32) % 1.0;
        let breath_wave = (self.purr_breath_phase * TAU).sin();
        // Smooth asymmetric inhale/exhale envelope (warmer/fuller on inhale, softer on exhale)
        let breath_env = 0.26 + 0.74 * ((breath_wave * 0.5 + 0.5).powf(1.35));
        let freq = 25.5 + 1.8 * (breath_wave * 0.5 + 0.5);
        self.purr_phase = (self.purr_phase + freq / SAMPLE_RATE as f32) % 1.0;

        let p = self.purr_phase * TAU;
        // Soft fundamental + warm 2nd & 3rd harmonics create the gentle throat rumble
        let harmonic = p.sin() * 0.55 + (p * 2.0).sin() * 0.28 + (p * 3.0).sin() * 0.14;
        // Slight soft rattling texture gated by the 26 Hz purr phase
        let rattle_gate = (p.sin() * 0.5 + 0.5).powi(2);
        let breath_air = self.pink_purr.process(self.rng.next_bipolar()) * 0.42 * rattle_gate;
        let raw = (harmonic * 0.44 + breath_air) * breath_env;
        // Low-pass filter (~240 Hz) keeps the purr soft, warm, and non-fatiguing
        self.purr_lp += (raw - self.purr_lp) * 0.032;

        let l = self.purr_lp * 0.96 + breath_air * 0.04;
        let r = self.purr_lp * 0.90 + breath_air * 0.07;
        (l.clamp(-0.9, 0.9), r.clamp(-0.9, 0.9))
    }

    fn gen_brown_deep(&mut self) -> (f32, f32) {
        let wl = self.rng.next_bipolar();
        let wr = self.rng.next_bipolar();
        let l = self.brown_deep_l.process(wl) * 0.70;
        let r = self.brown_deep_r.process(wr) * 0.70;
        (l * 0.85 + r * 0.15, r * 0.85 + l * 0.15)
    }

    fn gen_gamma_binaural(&mut self) -> (f32, f32) {
        // 200 Hz left / 240 Hz right -> 40 Hz Gamma cognitive beat
        self.phase_l_200 = (self.phase_l_200 + 200.0 / SAMPLE_RATE as f32) % 1.0;
        self.phase_r_240 = (self.phase_r_240 + 240.0 / SAMPLE_RATE as f32) % 1.0;
        self.phase_sub_100 = (self.phase_sub_100 + 100.0 / SAMPLE_RATE as f32) % 1.0;

        let sub = (self.phase_sub_100 * TAU).sin() * 0.16;
        let warm_l = self.pink_gamma_l.process(self.rng.next_bipolar()) * 0.06;
        let warm_r = self.pink_gamma_r.process(self.rng.next_bipolar()) * 0.06;

        let l = (self.phase_l_200 * TAU).sin() * 0.30 + sub + warm_l;
        let r = (self.phase_r_240 * TAU).sin() * 0.30 + sub + warm_r;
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
        let s = (((phase * TAU).sin() * 0.55 * env) + snap) * volume * 0.52;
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
            let s = ((t * freq * TAU).sin() * env * volume * 0.45).clamp(-0.9, 0.9);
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

/// Synthesizes a 1.8s fifth chord celebrating entry into 1.25x Deep Flow.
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

/// Gentle two-note ascending chime when completing a study task.
pub fn synth_task_complete(volume: f32) -> Vec<f32> {
    let frames = (SAMPLE_RATE as f32 * 0.48) as usize;
    let mut out = Vec::with_capacity(frames * 2);
    let notes = [(523.25_f32, 0.0_f32), (659.25_f32, 0.09_f32)];
    for i in 0..frames {
        let t = i as f32 / SAMPLE_RATE as f32;
        let mut s = 0.0_f32;
        for (freq, delay) in notes {
            if t >= delay {
                let lt = t - delay;
                let env = (lt / 0.012).min(1.0) * (-lt * 9.0).exp();
                s += ((lt * freq * TAU).sin() * 0.72 + (lt * freq * 2.0 * TAU).sin() * 0.16) * env;
            }
        }
        let c = (s * volume * 0.36).clamp(-0.9, 0.9);
        out.push(c);
        out.push(c);
    }
    out
}

/// Cozy soft feline trill/purr pulse when clicking the sleeping cat.
pub fn synth_cat_purr_chirp(volume: f32) -> Vec<f32> {
    let frames = (SAMPLE_RATE as f32 * 0.36) as usize;
    let mut out = Vec::with_capacity(frames * 2);
    let mut phase = 0.0_f32;
    let mut trill = 0.0_f32;
    for i in 0..frames {
        let t = i as f32 / SAMPLE_RATE as f32;
        let frac = t / 0.36;
        let base_f = 340.0 + 180.0 * frac + (t * 28.0 * TAU).sin() * 18.0;
        phase += base_f / SAMPLE_RATE as f32;
        trill += 27.0 / SAMPLE_RATE as f32;
        let env = (frac * std::f32::consts::PI).sin().powf(0.8);
        let purr_mod = 0.65 + 0.35 * (trill * TAU).sin();
        let s = (phase * TAU).sin() * env * purr_mod * volume * 0.24;
        let c = s.clamp(-0.85, 0.85);
        out.push(c);
        out.push(c);
    }
    out
}

/// Crisp warm ember crackle flourish when clicking the knight's campfire.
pub fn synth_fire_stoke(volume: f32) -> Vec<f32> {
    let frames = (SAMPLE_RATE as f32 * 0.28) as usize;
    let mut out = Vec::with_capacity(frames * 2);
    let mut rng = XorShift64::new(0xca7f_12e5_9876_5432);
    let mut lp = 0.0_f32;
    let mut pop_env = 0.0_f32;
    let mut pop_phase = 0.0_f32;
    let mut pop_freq = 1800.0_f32;
    for i in 0..frames {
        let t = i as f32 / SAMPLE_RATE as f32;
        let whoosh_env = (t / 0.04).min(1.0) * (-t * 10.5).exp();
        let white = rng.next_bipolar();
        lp += (white - lp) * 0.09;
        if pop_env < 0.02 && rng.next_unit() < 0.0022 {
            pop_env = 0.32 + rng.next_unit() * 0.25;
            pop_freq = 1700.0 + rng.next_unit() * 1900.0;
            pop_phase = 0.0;
        }
        let mut pop = 0.0_f32;
        if pop_env > 0.005 {
            pop_phase += pop_freq / SAMPLE_RATE as f32;
            pop = (pop_phase * TAU).sin() * pop_env;
            pop_env *= 0.985;
        }
        let l = ((lp * whoosh_env * 0.8 + pop * 0.6) * volume * 0.55).clamp(-0.9, 0.9);
        let r = ((lp * whoosh_env * 0.7 + pop * 0.8) * volume * 0.55).clamp(-0.9, 0.9);
        out.push(l);
        out.push(r);
    }
    out
}

/// Graceful audio controller that works silently on headless/busy audio devices.
pub struct AudioEngine {
    _stream: Option<OutputStream>,
    shared: Arc<SynthShared>,
    effects_enabled: bool,
    preset_idx: usize,
    customized: bool,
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
            preset_idx: 0,
            customized: false,
        }
    }

    pub fn new_silent() -> Self {
        Self {
            _stream: None,
            shared: Arc::new(SynthShared::default()),
            effects_enabled: true,
            preset_idx: 0,
            customized: false,
        }
    }

    pub fn channel_level(&self, ch: AmbientChannel) -> f32 {
        self.shared.channel_level(ch)
    }

    pub fn set_channel_level(&mut self, ch: AmbientChannel, v: f32) {
        self.shared.set_channel_level(ch, v);
        self.customized = true;
    }

    pub fn apply_world_preset(&mut self, theme: ThemeKind) {
        self.shared.set_levels(world_preset_levels(theme));
        self.customized = false;
    }

    pub fn is_customized(&self) -> bool {
        self.customized
    }

    pub fn any_active(&self) -> bool {
        self.shared.any_active()
    }

    pub fn active_summary(&self, lang: Lang) -> String {
        self.shared.active_summary(lang)
    }

    /// Cycles through curated cozy mixes for quick bottom-bar / `M` / TUI switching.
    pub fn cycle_quick_mix(&mut self, current_theme: ThemeKind, lang: Lang) -> String {
        let presets: [[f32; CHANNEL_COUNT]; 6] = [
            [0.0; CHANNEL_COUNT],
            [0.78, 0.0, 0.0, 0.14, 0.0, 0.0],
            [0.0, 0.62, 0.60, 0.0, 0.0, 0.0],
            [0.0, 0.56, 0.0, 0.16, 0.36, 0.0],
            [0.0, 0.22, 0.0, 0.68, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0, 0.0, 0.72],
        ];
        if !self.any_active() {
            let levels = world_preset_levels(current_theme);
            self.shared.set_levels(levels);
            self.customized = false;
            self.preset_idx = match current_theme {
                ThemeKind::Knight => 1,
                ThemeKind::Cat => 2,
                ThemeKind::Cyberpunk => 3,
                ThemeKind::Station | ThemeKind::Orbit => 4,
            };
            return self.active_summary(lang);
        }
        self.preset_idx = (self.preset_idx + 1) % presets.len();
        self.shared.set_levels(presets[self.preset_idx]);
        self.customized = false;
        self.active_summary(lang)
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
        self.play_oneshot(synth_pusher_click(self.volume().max(0.22)));
    }

    pub fn play_lap_split(&self) {
        self.play_oneshot(synth_lap_split(self.volume().max(0.22)));
    }

    pub fn play_singing_bowl_chime(&self) {
        self.play_oneshot(synth_singing_bowl_chime(self.volume().max(0.32)));
    }

    pub fn play_deep_flow_chord(&self) {
        self.play_oneshot(synth_deep_flow_chord(self.volume().max(0.32)));
    }

    pub fn play_task_complete(&self) {
        self.play_oneshot(synth_task_complete(self.volume().max(0.28)));
    }

    pub fn play_cat_purr_chirp(&self) {
        self.play_oneshot(synth_cat_purr_chirp(self.volume().max(0.30)));
    }

    pub fn play_fire_stoke(&self) {
        self.play_oneshot(synth_fire_stoke(self.volume().max(0.28)));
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
    fn all_ambient_channels_and_simultaneous_mixing_are_clean() {
        let shared = Arc::new(SynthShared::default());
        shared.set_volume(0.85);
        let mut src = ProceduralAmbientSource::new(Arc::clone(&shared));

        for ch in [
            AmbientChannel::Campfire,
            AmbientChannel::Rain,
            AmbientChannel::CatPurr,
            AmbientChannel::BrownDeep,
            AmbientChannel::GammaBinaural,
        ] {
            shared.clear_all_channels();
            shared.set_channel_level(ch, 0.85);
            let mut max_abs = 0.0_f32;
            for _ in 0..8000 {
                let (l, r) = src.next_frame();
                assert!(l.is_finite() && r.is_finite());
                assert!((-1.0..=1.0).contains(&l) && (-1.0..=1.0).contains(&r));
                max_abs = max_abs.max(l.abs()).max(r.abs());
            }
            assert!(max_abs > 0.008, "{ch:?} produced silence");
        }

        // Simultaneous 6-channel mix at max level must remain bounded & soft-limited
        shared.set_levels([1.0, 1.0, 1.0, 1.0, 1.0, 1.0]);
        shared.trigger_tick();
        for _ in 0..4800 {
            let (l, r) = src.next_frame();
            assert!(l.is_finite() && r.is_finite());
            assert!((-1.0..=1.0).contains(&l) && (-1.0..=1.0).contains(&r));
        }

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
        assert_clean_stereo(&synth_task_complete(0.7));
        assert_clean_stereo(&synth_cat_purr_chirp(0.7));
        assert_clean_stereo(&synth_fire_stoke(0.7));

        let vs = VecSource::from_stereo(synth_pusher_click(0.5));
        assert_eq!(vs.channels(), 2);
        assert_eq!(vs.sample_rate(), SAMPLE_RATE);
        assert!(!vs.as_slice().is_empty());
    }
}
