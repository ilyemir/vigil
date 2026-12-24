use crate::theme::Lang;
use serde::{Deserialize, Serialize};
use std::time::Instant;

/// Threshold (35 minutes) where Flowmodoro enters the 1.25× Deep Flow bonus zone.
pub const DEEP_FLOW_THRESHOLD_SECS: f64 = 2100.0;
pub const DEEP_FLOW_MULTIPLIER: f64 = 1.25;

/// Timing mode for the chronometer engine.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum StudyMode {
    /// Counts up indefinitely and converts focus time into an earned break.
    Flowmodoro { ratio: f64 },
    /// Pure precision stopwatch with Rattrapante split-second laps.
    Chronometer,
    /// Structured countdown blocks with automatic short/long break rotation.
    Pomodoro {
        work_mins: u32,
        short_break_mins: u32,
        long_break_mins: u32,
    },
}

impl Default for StudyMode {
    fn default() -> Self {
        Self::Flowmodoro { ratio: 5.0 }
    }
}

impl StudyMode {
    pub fn short_label_lang(&self, lang: Lang) -> String {
        match (lang, self) {
            (Lang::En, Self::Flowmodoro { ratio }) => format!("FLOW {}:1", ratio.round() as u32),
            (Lang::En, Self::Chronometer) => "CHRONO".to_string(),
            (Lang::Tr, Self::Flowmodoro { ratio }) => format!("AKIŞ {}:1", ratio.round() as u32),
            (Lang::Tr, Self::Chronometer) => "KRONOMETRE".to_string(),
            (
                _,
                Self::Pomodoro {
                    work_mins,
                    short_break_mins,
                    ..
                },
            ) => format!("POMO {work_mins}/{short_break_mins}"),
        }
    }

    pub fn short_label(&self) -> String {
        self.short_label_lang(Lang::En)
    }

    pub fn kind_id(&self) -> &'static str {
        match self {
            Self::Flowmodoro { .. } => "flowmodoro",
            Self::Chronometer => "chronometer",
            Self::Pomodoro { .. } => "pomodoro",
        }
    }

    pub fn is_flowmodoro(&self) -> bool {
        matches!(self, Self::Flowmodoro { .. })
    }

    pub fn is_chronometer(&self) -> bool {
        matches!(self, Self::Chronometer)
    }
}

/// Active timer phase.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    Focus,
    Break {
        duration_secs: f64,
        is_long: bool,
    },
}

impl Phase {
    pub fn is_break(&self) -> bool {
        matches!(self, Self::Break { .. })
    }

    pub fn is_focus(&self) -> bool {
        matches!(self, Self::Focus)
    }

    pub fn label(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => match self {
                Self::Focus => "FOCUS",
                Self::Break { is_long: true, .. } => "LONG BREAK",
                Self::Break { is_long: false, .. } => "BREAK",
            },
            Lang::Tr => match self {
                Self::Focus => "ODAK",
                Self::Break { is_long: true, .. } => "UZUN MOLA",
                Self::Break { is_long: false, .. } => "MOLA",
            },
        }
    }
}

/// Recorded Rattrapante split lap.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LapRecord {
    pub index: usize,
    pub split_secs: f64,
    pub cumulative_secs: f64,
    pub label: String,
}

/// Summary of a completed focus session ready to persist into `Journal`.
#[derive(Debug, Clone, PartialEq)]
pub struct CompletedFocusSummary {
    pub duration_secs: u64,
    pub mode_label: String,
    pub distractions: u32,
    pub purity_percent: u8,
    pub entered_deep_flow: bool,
    pub earned_break_secs: u64,
    pub laps_count: usize,
}

/// Events emitted by `ChronometerEngine::tick`.
#[derive(Debug, Clone, PartialEq)]
pub enum EngineEvent {
    SecondTick,
    EnteredDeepFlow,
    PhaseCompleted {
        completed_focus: Option<CompletedFocusSummary>,
        next_phase: Phase,
    },
}

/// Computes earned break seconds for Flowmodoro.
///
/// - First 35:00 (`2100s`): linear `focus / ratio`.
/// - Beyond 35:00: `1.25×` Deep Flow bonus on additional seconds.
pub fn earned_break_secs(focus_secs: f64, ratio: f64) -> f64 {
    if focus_secs <= 0.0 || ratio <= 0.0 {
        return 0.0;
    }
    let clamped_ratio = ratio.max(1.0);
    let base_secs = focus_secs.min(DEEP_FLOW_THRESHOLD_SECS);
    let deep_secs = (focus_secs - DEEP_FLOW_THRESHOLD_SECS).max(0.0);
    (base_secs + deep_secs * DEEP_FLOW_MULTIPLIER) / clamped_ratio
}

/// Active break earning multiplier (`1.0` normally, `1.25` at/above 35:00).
pub fn flow_multiplier(focus_secs: f64) -> f64 {
    if focus_secs >= DEEP_FLOW_THRESHOLD_SECS {
        DEEP_FLOW_MULTIPLIER
    } else {
        1.0
    }
}

/// Computes relative pace deltas (`split - mean_split`) for lap splits.
/// Negative means faster than average, positive means slower.
pub fn lap_pace_deltas(laps: &[LapRecord]) -> Vec<f64> {
    if laps.is_empty() {
        return Vec::new();
    }
    let sum: f64 = laps.iter().map(|l| l.split_secs).sum();
    let mean = sum / laps.len() as f64;
    laps.iter().map(|l| l.split_secs - mean).collect()
}

/// Computes Focus Purity percentage normalized per 30-minute study blocks.
pub fn focus_purity_percent(focus_secs: f64, distractions: usize) -> u8 {
    if distractions == 0 {
        return 100;
    }
    let effective_blocks = (focus_secs / 1800.0).max(0.5);
    let density = distractions as f64 / effective_blocks;
    (100.0 * (-0.18 * density).exp()).round().clamp(15.0, 99.0) as u8
}

/// Formats seconds as `MM:SS.d` under 1 hour, or `HH:MM:SS.d` at/over 1 hour.
pub fn format_clock_tenths(secs: f64) -> String {
    let safe = secs.max(0.0);
    let total_tenths = (safe * 10.0).floor() as u64;
    let tenths = total_tenths % 10;
    let total_secs = total_tenths / 10;
    let s = total_secs % 60;
    let m = (total_secs / 60) % 60;
    let h = total_secs / 3600;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}.{tenths}")
    } else {
        format!("{m:02}:{s:02}.{tenths}")
    }
}

/// Formats whole seconds as `MM:SS` under 1 hour, or `HH:MM:SS` at/over 1 hour.
pub fn format_clock_whole(secs: u64) -> String {
    let s = secs % 60;
    let m = (secs / 60) % 60;
    let h = secs / 3600;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// Formats a duration concisely in English or Turkish (e.g. `2h 14m` / `2s 14dk`).
pub fn format_duration_human(secs: u64, lang: Lang) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    match lang {
        Lang::En => {
            if h > 0 {
                format!("{h}h {m:02}m")
            } else if m > 0 {
                if s > 0 {
                    format!("{m}m {s:02}s")
                } else {
                    format!("{m}m")
                }
            } else {
                format!("{s}s")
            }
        }
        Lang::Tr => {
            if h > 0 {
                format!("{h}s {m:02}dk")
            } else if m > 0 {
                if s > 0 {
                    format!("{m}dk {s:02}sn")
                } else {
                    format!("{m}dk")
                }
            } else {
                format!("{s}sn")
            }
        }
    }
}

#[cfg(test)]
pub fn format_duration_human_tr(secs: u64) -> String {
    format_duration_human(secs, Lang::Tr)
}

/// Pure, deterministic timing engine parameterized by `Instant` for exact testing.
#[derive(Debug, Clone)]
pub struct ChronometerEngine {
    mode: StudyMode,
    phase: Phase,
    running: bool,
    started_at: Option<Instant>,
    accumulated_secs: f64,
    last_whole_second: u64,
    deep_flow_announced: bool,
    laps: Vec<LapRecord>,
    distraction_marks: Vec<f64>,
    completed_cycles_in_set: u32,
}

impl Default for ChronometerEngine {
    fn default() -> Self {
        Self::new(StudyMode::default())
    }
}

impl ChronometerEngine {
    pub fn new(mode: StudyMode) -> Self {
        Self {
            mode,
            phase: Phase::Focus,
            running: false,
            started_at: None,
            accumulated_secs: 0.0,
            last_whole_second: 0,
            deep_flow_announced: false,
            laps: Vec::new(),
            distraction_marks: Vec::new(),
            completed_cycles_in_set: 0,
        }
    }

    pub fn mode(&self) -> StudyMode {
        self.mode
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn laps(&self) -> &[LapRecord] {
        &self.laps
    }

    pub fn distraction_count(&self) -> usize {
        self.distraction_marks.len()
    }

    pub fn completed_cycles_in_set(&self) -> u32 {
        self.completed_cycles_in_set
    }

    pub fn deep_flow_active(&self, now: Instant) -> bool {
        self.mode.is_flowmodoro()
            && self.phase.is_focus()
            && self.elapsed_secs(now) >= DEEP_FLOW_THRESHOLD_SECS
    }

    /// Seeds a deterministic mid-session state for screenshots and visual previews.
    pub fn seed_demo_state(
        &mut self,
        elapsed_secs: f64,
        laps: Vec<LapRecord>,
        distractions: Vec<f64>,
    ) {
        self.phase = Phase::Focus;
        self.running = true;
        self.started_at = Some(Instant::now());
        self.accumulated_secs = elapsed_secs;
        self.last_whole_second = elapsed_secs.floor() as u64;
        self.deep_flow_announced =
            self.mode.is_flowmodoro() && elapsed_secs >= DEEP_FLOW_THRESHOLD_SECS;
        self.laps = laps;
        self.distraction_marks = distractions;
    }

    /// Raw elapsed seconds in the current phase.
    pub fn elapsed_secs(&self, now: Instant) -> f64 {
        let active = match self.started_at {
            Some(start) if self.running => now.saturating_duration_since(start).as_secs_f64(),
            _ => 0.0,
        };
        self.accumulated_secs + active
    }

    /// Target duration for countdown phases (`None` for count-up phases).
    pub fn target_duration_secs(&self) -> Option<f64> {
        match (self.phase, self.mode) {
            (Phase::Break { duration_secs, .. }, _) => Some(duration_secs),
            (Phase::Focus, StudyMode::Pomodoro { work_mins, .. }) => {
                Some(work_mins as f64 * 60.0)
            }
            (Phase::Focus, _) => None,
        }
    }

    /// Seconds shown on the primary digital clock (counts up or down depending on mode/phase).
    pub fn display_secs(&self, now: Instant) -> f64 {
        let elapsed = self.elapsed_secs(now);
        match self.target_duration_secs() {
            Some(target) => (target - elapsed).max(0.0),
            None => elapsed,
        }
    }

    /// Earned break seconds for the current focus phase (meaningful in Flowmodoro).
    pub fn current_earned_break_secs(&self, now: Instant) -> f64 {
        match (self.phase, self.mode) {
            (Phase::Focus, StudyMode::Flowmodoro { ratio }) => {
                earned_break_secs(self.elapsed_secs(now), ratio)
            }
            _ => 0.0,
        }
    }

    /// Focus purity percentage for the active phase.
    pub fn current_purity_percent(&self, now: Instant) -> u8 {
        focus_purity_percent(self.elapsed_secs(now), self.distraction_marks.len())
    }

    /// Elapsed seconds inside the currently running lap (for the Rattrapante ghost hand).
    pub fn current_lap_elapsed_secs(&self, now: Instant) -> f64 {
        let elapsed = self.elapsed_secs(now);
        let last_cum = self.laps.last().map_or(0.0, |l| l.cumulative_secs);
        (elapsed - last_cum).max(0.0)
    }

    /// Changes mode cleanly, resetting the current phase clock.
    pub fn set_mode(&mut self, mode: StudyMode, now: Instant) {
        if self.mode == mode {
            return;
        }
        let was_running = self.running;
        self.mode = mode;
        self.reset_phase_internal(Phase::Focus, false, now);
        if was_running && mode.is_chronometer() {
            // Keep stopped on mode change for predictable UX.
        }
    }

    /// Starts or resumes the active phase.
    pub fn start(&mut self, now: Instant) {
        if !self.running {
            self.running = true;
            self.started_at = Some(now);
        }
    }

    /// Pauses the active phase, preserving accumulated time.
    pub fn pause(&mut self, now: Instant) {
        if self.running {
            self.accumulated_secs = self.elapsed_secs(now);
            self.running = false;
            self.started_at = None;
        }
    }

    /// Toggles running state and returns the new `is_running` flag.
    pub fn toggle(&mut self, now: Instant) -> bool {
        if self.running {
            self.pause(now);
        } else {
            self.start(now);
        }
        self.running
    }

    /// Resets the current timer back to Focus `00:00` (or full Pomodoro duration).
    pub fn reset(&mut self, now: Instant) {
        self.reset_phase_internal(Phase::Focus, false, now);
    }

    /// Records a Rattrapante split lap while in Focus phase.
    pub fn record_lap(&mut self, now: Instant, custom_label: Option<String>) -> Option<LapRecord> {
        if !self.phase.is_focus() {
            return None;
        }
        let cumulative = self.elapsed_secs(now);
        let prev = self.laps.last().map_or(0.0, |l| l.cumulative_secs);
        let split = (cumulative - prev).max(0.0);
        if cumulative <= 0.05 && self.laps.is_empty() {
            return None;
        }
        let index = self.laps.len() + 1;
        let label = custom_label
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| format!("Lap {index:02}"));
        let record = LapRecord {
            index,
            split_secs: split,
            cumulative_secs: cumulative,
            label,
        };
        self.laps.push(record.clone());
        Some(record)
    }

    /// Logs a distraction marker at the current elapsed timestamp.
    pub fn mark_distraction(&mut self, now: Instant) -> usize {
        if self.phase.is_focus() {
            let ts = self.elapsed_secs(now);
            self.distraction_marks.push(ts);
        }
        self.distraction_marks.len()
    }

    /// Switches from Flowmodoro Focus into an earned Break countdown.
    /// Returns `Some(CompletedFocusSummary)` if focus time was `>= 60.0s` (or `None` if under 60s).
    pub fn start_earned_break(&mut self, now: Instant) -> Option<CompletedFocusSummary> {
        if !self.phase.is_focus() {
            return None;
        }
        let focus_secs = self.elapsed_secs(now);
        let ratio = match self.mode {
            StudyMode::Flowmodoro { ratio } => ratio,
            _ => 5.0,
        };
        let raw_earned = earned_break_secs(focus_secs, ratio);
        if focus_secs < 60.0 {
            return None;
        }
        let break_duration = raw_earned.max(30.0);
        let summary = self.build_focus_summary(focus_secs, break_duration.round() as u64);
        self.completed_cycles_in_set = self.completed_cycles_in_set.saturating_add(1);
        self.reset_phase_internal(
            Phase::Break {
                duration_secs: break_duration,
                is_long: false,
            },
            true,
            now,
        );
        Some(summary)
    }

    /// Finishes the current Focus phase, resets cleanly to Focus `00:00`,
    /// and returns a summary if at least `10.0s` were studied.
    pub fn finish_and_save(&mut self, now: Instant) -> Option<CompletedFocusSummary> {
        if self.phase.is_break() {
            self.reset_phase_internal(Phase::Focus, false, now);
            return None;
        }
        let focus_secs = self.elapsed_secs(now);
        if focus_secs < 10.0 {
            return None;
        }
        let earned = match self.mode {
            StudyMode::Flowmodoro { ratio } => earned_break_secs(focus_secs, ratio).round() as u64,
            _ => 0,
        };
        let summary = self.build_focus_summary(focus_secs, earned);
        self.reset_phase_internal(Phase::Focus, false, now);
        Some(summary)
    }

    /// Skips an active break and returns straight to a stopped Focus phase.
    pub fn skip_break(&mut self, now: Instant) {
        if self.phase.is_break() {
            self.reset_phase_internal(Phase::Focus, false, now);
        }
    }

    /// Advances internal observers and emits discrete events.
    pub fn tick(&mut self, now: Instant) -> Vec<EngineEvent> {
        let mut events = Vec::new();
        if !self.running {
            return events;
        }

        let elapsed = self.elapsed_secs(now);
        let whole = elapsed.floor() as u64;
        if whole > self.last_whole_second {
            self.last_whole_second = whole;
            events.push(EngineEvent::SecondTick);
        }

        if self.mode.is_flowmodoro()
            && self.phase.is_focus()
            && !self.deep_flow_announced
            && elapsed >= DEEP_FLOW_THRESHOLD_SECS
        {
            self.deep_flow_announced = true;
            events.push(EngineEvent::EnteredDeepFlow);
        }

        if let Some(target) = self.target_duration_secs()
            && elapsed >= target
        {
            match self.phase {
                Phase::Focus => {
                    // Pomodoro work block completed.
                    let (short_b, long_b) = match self.mode {
                        StudyMode::Pomodoro {
                            short_break_mins,
                            long_break_mins,
                            ..
                        } => (short_break_mins, long_break_mins),
                        _ => (5, 15),
                    };
                    self.completed_cycles_in_set = self.completed_cycles_in_set.saturating_add(1);
                    let is_long = self.completed_cycles_in_set.is_multiple_of(4);
                    let break_secs = (if is_long { long_b } else { short_b }) as f64 * 60.0;
                    let summary = self.build_focus_summary(target, break_secs.round() as u64);
                    let next_phase = Phase::Break {
                        duration_secs: break_secs,
                        is_long,
                    };
                    self.reset_phase_internal(next_phase, false, now);
                    events.push(EngineEvent::PhaseCompleted {
                        completed_focus: Some(summary),
                        next_phase,
                    });
                }
                Phase::Break { .. } => {
                    let next_phase = Phase::Focus;
                    self.reset_phase_internal(next_phase, false, now);
                    events.push(EngineEvent::PhaseCompleted {
                        completed_focus: None,
                        next_phase,
                    });
                }
            }
        }

        events
    }

    fn build_focus_summary(&self, focus_secs: f64, earned_break: u64) -> CompletedFocusSummary {
        CompletedFocusSummary {
            duration_secs: focus_secs.round() as u64,
            mode_label: self.mode.short_label(),
            distractions: self.distraction_marks.len() as u32,
            purity_percent: focus_purity_percent(focus_secs, self.distraction_marks.len()),
            entered_deep_flow: self.mode.is_flowmodoro() && focus_secs >= DEEP_FLOW_THRESHOLD_SECS,
            earned_break_secs: earned_break,
            laps_count: self.laps.len(),
        }
    }

    fn reset_phase_internal(&mut self, next_phase: Phase, auto_start: bool, now: Instant) {
        self.phase = next_phase;
        self.running = auto_start;
        self.started_at = if auto_start { Some(now) } else { None };
        self.accumulated_secs = 0.0;
        self.last_whole_second = 0;
        self.deep_flow_announced = false;
        self.laps.clear();
        self.distraction_marks.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn flowmodoro_earned_break_and_deep_flow_bonus() {
        // 25 min focus at 5:1 -> 5 min (300s) earned break
        assert!((earned_break_secs(1500.0, 5.0) - 300.0).abs() < 1e-6);
        assert_eq!(flow_multiplier(1500.0), 1.0);

        // 35 min threshold at 5:1 -> 7 min (420s)
        assert!((earned_break_secs(2100.0, 5.0) - 420.0).abs() < 1e-6);
        assert_eq!(flow_multiplier(2100.0), 1.25);

        // 55 min focus (35m base + 20m deep at 1.25x = 25m eff -> 60m eff / 5 = 12m = 720s)
        assert!((earned_break_secs(3300.0, 5.0) - 720.0).abs() < 1e-6);

        // Engine emits EnteredDeepFlow once and transitions to break countdown
        let t0 = Instant::now();
        let mut engine = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 5.0 });
        engine.start(t0);

        let e1 = engine.tick(t0 + Duration::from_secs(2099));
        assert!(e1.contains(&EngineEvent::SecondTick));
        assert!(!e1.contains(&EngineEvent::EnteredDeepFlow));

        let e2 = engine.tick(t0 + Duration::from_secs(2100));
        assert!(e2.contains(&EngineEvent::EnteredDeepFlow));

        // Never emitted twice in same session
        let e3 = engine.tick(t0 + Duration::from_secs(2105));
        assert!(!e3.contains(&EngineEvent::EnteredDeepFlow));

        let summary = engine
            .start_earned_break(t0 + Duration::from_secs(3300))
            .expect("should record completed focus");
        assert_eq!(summary.duration_secs, 3300);
        assert!(summary.entered_deep_flow);
        assert_eq!(summary.earned_break_secs, 720);
        assert!(engine.phase().is_break());
        assert!(engine.is_running());

        let done = engine.tick(t0 + Duration::from_secs(3300 + 720));
        assert!(done.iter().any(|ev| matches!(
            ev,
            EngineEvent::PhaseCompleted {
                completed_focus: None,
                next_phase: Phase::Focus
            }
        )));
    }

    #[test]
    fn rattrapante_laps_and_pace_deltas() {
        let t0 = Instant::now();
        let mut engine = ChronometerEngine::new(StudyMode::Chronometer);
        engine.start(t0);

        let l1 = engine.record_lap(t0 + Duration::from_secs(100), None).unwrap();
        let l2 = engine
            .record_lap(t0 + Duration::from_secs(250), Some("Türev Test 2".into()))
            .unwrap();
        let l3 = engine.record_lap(t0 + Duration::from_secs(340), None).unwrap();

        assert_eq!(l1.split_secs as u64, 100);
        assert_eq!(l2.split_secs as u64, 150);
        assert_eq!(l2.label, "Türev Test 2");
        assert_eq!(l3.split_secs as u64, 90);

        let deltas = lap_pace_deltas(engine.laps());
        // Mean is (100 + 150 + 90) / 3 = 113.333...
        assert!(deltas[0] < 0.0);
        assert!(deltas[1] > 0.0);
        assert!(deltas[2] < 0.0);

        let cur = engine.current_lap_elapsed_secs(t0 + Duration::from_secs(365));
        assert!((cur - 25.0).abs() < 1e-6);
    }

    #[test]
    fn pomodoro_four_cycle_long_break() {
        let mut now = Instant::now();
        let mut engine = ChronometerEngine::new(StudyMode::Pomodoro {
            work_mins: 25,
            short_break_mins: 5,
            long_break_mins: 15,
        });

        for cycle in 1..=4 {
            engine.start(now);
            now += Duration::from_secs(25 * 60);
            let evs = engine.tick(now);
            let completed = evs.iter().find_map(|e| match e {
                EngineEvent::PhaseCompleted {
                    completed_focus,
                    next_phase,
                } => Some((completed_focus.clone(), *next_phase)),
                _ => None,
            });
            let (summary, next_phase) = completed.expect("focus should complete");
            assert!(summary.is_some());
            if cycle < 4 {
                assert_eq!(
                    next_phase,
                    Phase::Break {
                        duration_secs: 300.0,
                        is_long: false
                    }
                );
            } else {
                assert_eq!(
                    next_phase,
                    Phase::Break {
                        duration_secs: 900.0,
                        is_long: true
                    }
                );
            }
            engine.skip_break(now);
        }
    }

    #[test]
    fn focus_purity_and_formatting() {
        assert_eq!(focus_purity_percent(1800.0, 0), 100);
        let one_d = focus_purity_percent(1800.0, 1);
        let five_d = focus_purity_percent(1800.0, 5);
        assert!(one_d < 100 && one_d > five_d);
        assert!(five_d >= 15);

        assert_eq!(format_clock_tenths(65.4), "01:05.4");
        assert_eq!(format_clock_tenths(3661.9), "01:01:01.9");
        assert_eq!(format_duration_human_tr(7400), "2s 03dk");
        assert_eq!(format_duration_human_tr(125), "2dk 05sn");
        assert_eq!(format_duration_human_tr(42), "42sn");
    }
}
