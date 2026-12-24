use crate::audio::{AmbientChannel, AudioEngine};
use crate::engine::{
    ChronometerEngine, DEEP_FLOW_THRESHOLD_SECS, EngineEvent, LapRecord, Phase, StudyMode,
    flow_multiplier, format_clock_tenths, format_clock_whole, format_duration_human,
    lap_pace_deltas,
};
use crate::journal::{
    Journal, LiveStatusSnapshot, StudySession, notify_desktop, weekday_short,
};
use crate::pixel_scene::{SCENE_H, SCENE_W, SceneBank, SceneState};
use crate::theme::{Lang, Palette, ThemeKind, blend, hex, install_fonts};
use chrono::{Datelike, Local};
use eframe::egui;
use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Frame, Key, Layout, Margin, Pos2, Rect,
    RichText, Sense, Shape, Stroke, StrokeKind, TextEdit, TextureHandle, TextureOptions, Vec2,
    ViewportCommand, WindowLevel, pos2, vec2,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const GIF_FRAME_COUNT: usize = 28;
const CROSSFADE_SECS: f32 = 0.26;
const INTERACTION_SECS: f32 = 2.4;

/// Deterministic screenshot / GIF presets enabled via `--demo-shot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum DemoShot {
    Knight,
    Cat,
    Cyberpunk,
    Station,
    Orbit,
    Drawer,
    Tasks,
    Zen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DrawerTab {
    Tasks,
    Laps,
    Analytics,
    History,
}

#[derive(Debug, Clone)]
struct Toast {
    text: String,
    accent: Color32,
    expires_at: Instant,
}

pub struct VigilApp {
    engine: ChronometerEngine,
    audio: AudioEngine,
    journal: Journal,
    lang: Lang,
    theme: ThemeKind,
    prev_theme: Option<ThemeKind>,
    theme_changed_at: Option<Instant>,
    selected_subject_idx: usize,
    note_input: String,
    new_subject_input: String,
    new_task_input: String,
    adding_subject: bool,
    drawer_open: bool,
    drawer_tab: DrawerTab,
    zen_mode: bool,
    always_on_top: bool,
    show_help: bool,
    toast: Option<Toast>,
    last_live_push: Instant,
    started_at: Instant,
    distraction_gust_at: Option<Instant>,
    interaction_at: Option<Instant>,
    interaction_pos: Option<(i32, i32)>,
    scene_bank: SceneBank,
    scene_tex: Option<TextureHandle>,
    demo_mode: bool,
    demo_time_secs: f64,
    demo_is_break: bool,
    demo_interaction_pulse: f32,
    screenshot_requested: bool,
    gif_frames_done: Arc<AtomicUsize>,
    gif_inflight: Arc<AtomicBool>,
    gif_next_idx: usize,
}

impl VigilApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        demo: Option<DemoShot>,
        lang_override: Option<Lang>,
    ) -> Self {
        install_fonts(&cc.egui_ctx);
        let today = Local::now().date_naive();

        let (
            theme,
            engine,
            audio,
            journal,
            selected_subject_idx,
            note_input,
            drawer_open,
            drawer_tab,
            zen_mode,
            demo_mode,
            demo_time_secs,
        ) = match demo {
            None => (
                ThemeKind::Knight,
                ChronometerEngine::default(),
                AudioEngine::new(),
                Journal::load(),
                0,
                String::new(),
                false,
                DrawerTab::Tasks,
                false,
                false,
                0.0,
            ),
            Some(DemoShot::Knight) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 5.0 });
                eng.seed_demo_state(2322.6, demo_laps_four(), vec![914.2]);
                let mut aud = AudioEngine::new_silent();
                aud.apply_world_preset(ThemeKind::Knight);
                aud.set_volume(0.60);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Knight,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    0,
                    "Calculus Set: Test 4".into(),
                    false,
                    DrawerTab::Tasks,
                    false,
                    true,
                    1.2,
                )
            }
            Some(DemoShot::Cat) => {
                let mut eng = ChronometerEngine::new(StudyMode::Pomodoro {
                    work_mins: 50,
                    short_break_mins: 10,
                    long_break_mins: 25,
                });
                eng.seed_demo_state(1124.4, vec![], vec![]);
                let mut aud = AudioEngine::new_silent();
                aud.apply_world_preset(ThemeKind::Cat);
                aud.set_volume(0.56);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Cat,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    3,
                    "Clean Code Ch. 4 Notes".into(),
                    false,
                    DrawerTab::Tasks,
                    false,
                    true,
                    2.15,
                )
            }
            Some(DemoShot::Cyberpunk) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 4.0 });
                eng.seed_demo_state(2658.2, demo_laps_four(), vec![]);
                let mut aud = AudioEngine::new_silent();
                aud.apply_world_preset(ThemeKind::Cyberpunk);
                aud.set_volume(0.50);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Cyberpunk,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    1,
                    "Rust Async & Memory Safety".into(),
                    false,
                    DrawerTab::Tasks,
                    false,
                    true,
                    2.4,
                )
            }
            Some(DemoShot::Station) => {
                let mut eng = ChronometerEngine::new(StudyMode::Chronometer);
                eng.seed_demo_state(1645.3, demo_laps_four(), vec![]);
                let mut aud = AudioEngine::new_silent();
                aud.apply_world_preset(ThemeKind::Station);
                aud.set_volume(0.48);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Station,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    2,
                    "Electromagnetism Summary".into(),
                    false,
                    DrawerTab::Tasks,
                    false,
                    true,
                    1.8,
                )
            }
            Some(DemoShot::Orbit) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 5.0 });
                eng.seed_demo_state(1934.7, vec![], vec![]);
                let mut aud = AudioEngine::new_silent();
                aud.apply_world_preset(ThemeKind::Orbit);
                aud.set_volume(0.48);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Orbit,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    4,
                    "Linear Algebra: Eigenvalues".into(),
                    false,
                    DrawerTab::Tasks,
                    false,
                    true,
                    0.45,
                )
            }
            Some(DemoShot::Drawer) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 5.0 });
                eng.seed_demo_state(2322.6, demo_laps_four(), vec![914.2]);
                let mut aud = AudioEngine::new_silent();
                aud.set_channel_level(AmbientChannel::Campfire, 0.72);
                aud.set_channel_level(AmbientChannel::Rain, 0.45);
                aud.set_channel_level(AmbientChannel::CatPurr, 0.35);
                aud.set_volume(0.58);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Knight,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    0,
                    "Calculus Set: Test 4".into(),
                    true,
                    DrawerTab::Analytics,
                    false,
                    true,
                    1.8,
                )
            }
            Some(DemoShot::Tasks) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 5.0 });
                eng.seed_demo_state(1425.0, vec![], vec![]);
                let mut aud = AudioEngine::new_silent();
                aud.apply_world_preset(ThemeKind::Cat);
                aud.set_volume(0.55);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Cat,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    0,
                    "Finish Calculus problem set 4".into(),
                    true,
                    DrawerTab::Tasks,
                    false,
                    true,
                    2.15,
                )
            }
            Some(DemoShot::Zen) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 5.0 });
                eng.seed_demo_state(2485.4, vec![], vec![]);
                let mut aud = AudioEngine::new_silent();
                aud.apply_world_preset(ThemeKind::Knight);
                aud.set_volume(0.50);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Knight,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    0,
                    String::new(),
                    false,
                    DrawerTab::Tasks,
                    true,
                    true,
                    1.5,
                )
            }
        };

        let lang = lang_override.unwrap_or(if demo_mode { Lang::En } else { journal.lang() });

        let actual_demo_time = if matches!(demo, Some(DemoShot::Cat))
            && std::env::var_os("VIGIL_GIF_DIR").is_some()
        {
            0.85
        } else {
            demo_time_secs
        };

        theme.palette().apply(&cc.egui_ctx);
        let app = Self {
            engine,
            audio,
            journal,
            lang,
            theme,
            prev_theme: None,
            theme_changed_at: None,
            selected_subject_idx,
            note_input,
            new_subject_input: String::new(),
            new_task_input: String::new(),
            adding_subject: false,
            drawer_open,
            drawer_tab,
            zen_mode,
            always_on_top: false,
            show_help: false,
            toast: None,
            last_live_push: Instant::now() - Duration::from_secs(10),
            started_at: Instant::now(),
            distraction_gust_at: None,
            interaction_at: None,
            interaction_pos: None,
            scene_bank: SceneBank::new(),
            scene_tex: None,
            demo_mode,
            demo_time_secs: actual_demo_time,
            demo_is_break: false,
            demo_interaction_pulse: 0.0,
            screenshot_requested: false,
            gif_frames_done: Arc::new(AtomicUsize::new(0)),
            gif_inflight: Arc::new(AtomicBool::new(false)),
            gif_next_idx: 0,
        };
        if !app.demo_mode {
            app.push_live_status(Instant::now());
        }
        app
    }

    fn tr<'a>(&self, en: &'a str, tr_text: &'a str) -> &'a str {
        if self.lang == Lang::En { en } else { tr_text }
    }

    fn active_subject_info(&self) -> (String, String, Color32) {
        let subj = self
            .journal
            .subjects()
            .get(self.selected_subject_idx)
            .or_else(|| self.journal.subjects().first());
        match subj {
            Some(s) => (s.id.clone(), s.name.clone(), hex(&s.color_hex)),
            None => (
                "general".into(),
                self.tr("General Study", "Genel Çalışma").into(),
                self.theme.palette().accent_sweep,
            ),
        }
    }

    fn show_toast(&mut self, text: impl Into<String>, accent: Color32, now: Instant) {
        self.toast = Some(Toast {
            text: text.into(),
            accent,
            expires_at: now + Duration::from_secs(3),
        });
    }

    fn select_theme(&mut self, theme: ThemeKind, ctx: &egui::Context, now: Instant) {
        if self.theme == theme {
            return;
        }
        self.prev_theme = Some(self.theme);
        self.theme_changed_at = Some(now);
        self.theme = theme;
        self.theme.palette().apply(ctx);
        // Align sound mix automatically only if audio is playing and user hasn't made a custom mix.
        if self.audio.any_active() && !self.audio.is_customized() {
            self.audio.apply_world_preset(theme);
        }
    }

    fn handle_scene_click(&mut self, click_pos: Pos2, viewport: Rect, now: Instant) {
        let uv = scene_aspect_fill_uv(viewport);
        let nx = ((click_pos.x - viewport.left()) / viewport.width().max(1.0)).clamp(0.0, 1.0);
        let ny = ((click_pos.y - viewport.top()) / viewport.height().max(1.0)).clamp(0.0, 1.0);
        let u = uv.left() + nx * uv.width();
        let v = uv.top() + ny * uv.height();
        let sx = (u * SCENE_W as f32).round() as i32;
        let sy = (v * SCENE_H as f32).round() as i32;

        self.interaction_at = Some(now);
        self.interaction_pos = Some((sx, sy));

        match self.theme {
            ThemeKind::Cat => {
                self.audio.play_cat_purr_chirp();
                if (136..=308).contains(&sx) && (168..=252).contains(&sy) {
                    self.show_toast(self.tr("Purrr...", "Mırrr..."), self.theme.palette().deep_flow, now);
                }
            }
            ThemeKind::Knight => {
                self.audio.play_fire_stoke();
            }
            _ => {
                self.audio.play_pusher_click();
            }
        }
    }

    fn save_completed_summary(
        &mut self,
        summary: crate::engine::CompletedFocusSummary,
        now: Instant,
    ) {
        let (subject_id, subject_name, _) = self.active_subject_info();
        let session = StudySession {
            id: format!("ses-{}", Local::now().timestamp_millis()),
            subject_id,
            subject_name: subject_name.clone(),
            note: self.note_input.trim().to_string(),
            mode_label: summary.mode_label,
            duration_secs: summary.duration_secs,
            distractions: summary.distractions,
            purity_percent: summary.purity_percent,
            entered_deep_flow: summary.entered_deep_flow,
            earned_break_secs: summary.earned_break_secs,
            laps_count: summary.laps_count,
            finished_at: Local::now(),
        };
        self.journal.record_session(session);
        let msg = if self.lang == Lang::En {
            format!(
                "Saved: {} ({}, {}%)",
                subject_name,
                format_duration_human(summary.duration_secs, self.lang),
                summary.purity_percent
            )
        } else {
            format!(
                "Kaydedildi: {} ({}, %{})",
                subject_name,
                format_duration_human(summary.duration_secs, self.lang),
                summary.purity_percent
            )
        };
        self.show_toast(msg, self.theme.palette().rattrapante, now);
    }

    fn push_live_status(&self, now: Instant) {
        let (_, subject_name, _) = self.active_subject_info();
        let display_secs = self.engine.display_secs(now).ceil() as u64;
        let snap = LiveStatusSnapshot {
            active: true,
            running: self.engine.is_running(),
            phase: self.engine.phase().label(self.lang).to_string(),
            mode: self.engine.mode().short_label_lang(self.lang),
            subject: subject_name,
            note: self.note_input.trim().to_string(),
            display_time: format_clock_whole(display_secs),
            elapsed_secs: self.engine.elapsed_secs(now).floor() as u64,
            earned_break_secs: self.engine.current_earned_break_secs(now).floor() as u64,
            purity_percent: self.engine.current_purity_percent(now),
            deep_flow: self.engine.deep_flow_active(now),
            updated_unix: Local::now().timestamp(),
        };
        snap.write_atomic();
    }

    fn toggle_start_pause(&mut self, now: Instant) {
        self.engine.toggle(now);
        if self.engine.is_running() {
            self.interaction_at = Some(now);
        }
        self.audio.play_pusher_click();
        self.push_live_status(now);
        self.last_live_push = now;
    }

    fn trigger_lap(&mut self, now: Instant) {
        if let Some(lap) = self.engine.record_lap(now, None) {
            self.audio.play_lap_split();
            self.drawer_tab = DrawerTab::Laps;
            self.show_toast(
                format!(
                    "{} {:02}: {}",
                    self.tr("Lap", "Tur"),
                    lap.index,
                    format_clock_tenths(lap.split_secs)
                ),
                self.theme.palette().rattrapante,
                now,
            );
        } else {
            self.show_toast(
                self.tr("Start the timer to split a lap.", "Tur bölmek için kronometreyi başlatın."),
                self.theme.palette().text_secondary,
                now,
            );
        }
    }

    fn trigger_break(&mut self, now: Instant) {
        if self.engine.phase().is_break() {
            self.engine.skip_break(now);
            self.audio.play_pusher_click();
            self.show_toast(
                self.tr("Back to focus.", "Odağa dönüldü."),
                self.theme.palette().accent_sweep,
                now,
            );
            self.push_live_status(now);
            self.last_live_push = now;
            return;
        }
        if let Some(summary) = self.engine.start_earned_break(now) {
            let earned = summary.earned_break_secs;
            self.save_completed_summary(summary, now);
            self.audio.play_singing_bowl_chime();
            notify_desktop(
                self.tr("Break Started", "Mola Başladı"),
                &format!(
                    "{}: {}",
                    self.tr("Earned break", "Kazanılan mola"),
                    format_duration_human(earned, self.lang)
                ),
            );
            self.push_live_status(now);
            self.last_live_push = now;
        } else {
            self.show_toast(
                self.tr("Focus at least 1m to earn a break.", "Mola kazanmak için en az 1 dk çalışın."),
                self.theme.palette().text_secondary,
                now,
            );
        }
    }

    fn trigger_distraction(&mut self, now: Instant) {
        let count = self.engine.mark_distraction(now);
        self.distraction_gust_at = Some(now);
        self.audio.play_pusher_click();
        let purity = self.engine.current_purity_percent(now);
        let msg = if self.lang == Lang::En {
            format!("Distraction #{count} (Purity {purity}%)")
        } else {
            format!("Dikkat dağıldı #{count} (Saflık %{purity})")
        };
        self.show_toast(msg, self.theme.palette().break_accent, now);
        self.push_live_status(now);
        self.last_live_push = now;
    }

    fn trigger_finish_save(&mut self, now: Instant) {
        if let Some(summary) = self.engine.finish_and_save(now) {
            self.save_completed_summary(summary, now);
            self.audio.play_singing_bowl_chime();
        } else if self.engine.phase().is_break() {
            self.engine.skip_break(now);
            self.audio.play_pusher_click();
        } else {
            self.show_toast(
                self.tr("Focus at least 10s to save.", "Kaydetmek için en az 10 sn çalışın."),
                self.theme.palette().text_secondary,
                now,
            );
        }
        self.push_live_status(now);
        self.last_live_push = now;
    }

    fn trigger_reset(&mut self, now: Instant) {
        self.engine.reset(now);
        self.audio.play_pusher_click();
        self.push_live_status(now);
        self.last_live_push = now;
    }

    fn toggle_zen(&mut self, ctx: &egui::Context) {
        self.zen_mode = !self.zen_mode;
        if self.zen_mode {
            self.drawer_open = false;
        }
        let size = if self.zen_mode {
            vec2(640.0, 360.0)
        } else {
            vec2(1280.0, 720.0)
        };
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
    }

    fn toggle_always_on_top(&mut self, ctx: &egui::Context) {
        self.always_on_top = !self.always_on_top;
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        }));
    }

    fn handle_engine_events(&mut self, events: Vec<EngineEvent>, now: Instant) {
        for ev in events {
            match ev {
                EngineEvent::SecondTick => self.audio.trigger_tick(),
                EngineEvent::EnteredDeepFlow => {
                    self.audio.play_deep_flow_chord();
                    self.interaction_at = Some(now);
                    self.show_toast(
                        self.tr(
                            "Deep Flow active: 1.25x break multiplier.",
                            "Derin Akış aktif: 1.25x mola çarpanı.",
                        ),
                        self.theme.palette().deep_flow,
                        now,
                    );
                    notify_desktop(
                        self.tr("Deep Flow", "Derin Akış"),
                        self.tr(
                            "Past 35 minutes. Earning breaks at 1.25x.",
                            "35 dakikayı aştınız. Artık 1.25x mola kazanıyorsunuz.",
                        ),
                    );
                }
                EngineEvent::PhaseCompleted {
                    completed_focus,
                    next_phase,
                } => {
                    if let Some(summary) = completed_focus {
                        self.save_completed_summary(summary, now);
                    }
                    self.audio.play_singing_bowl_chime();
                    match next_phase {
                        Phase::Break {
                            duration_secs,
                            is_long,
                        } => {
                            let title = if is_long {
                                self.tr("Long Break", "Uzun Mola")
                            } else {
                                self.tr("Break Ready", "Mola Hazır")
                            };
                            notify_desktop(
                                title,
                                &format!(
                                    "{}: {}",
                                    self.tr("Duration", "Süre"),
                                    format_duration_human(duration_secs.round() as u64, self.lang)
                                ),
                            );
                        }
                        Phase::Focus => {
                            self.show_toast(
                                self.tr("Break over. Ready for next block.", "Mola bitti, yeni bloğa hazır."),
                                self.theme.palette().accent_sweep,
                                now,
                            );
                            notify_desktop(
                                self.tr("Break Over", "Mola Bitti"),
                                self.tr(
                                    "Ready to start your next focus block.",
                                    "Yeni odak bloğuna başlayabilirsiniz.",
                                ),
                            );
                        }
                    }
                    self.push_live_status(now);
                    self.last_live_push = now;
                }
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, now: Instant) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let mut toggle = false;
        let mut lap = false;
        let mut brk = false;
        let mut dist = false;
        let mut save = false;
        let mut reset = false;
        let mut zen = false;
        let mut pin = false;
        let mut cycle_theme = false;
        let mut toggle_drawer = false;
        let mut help = false;
        let mut escape = false;
        let mut cycle_sound = false;
        let mut subject_key: Option<usize> = None;

        ctx.input(|i| {
            if i.key_pressed(Key::Space) {
                toggle = true;
            }
            if i.key_pressed(Key::L) {
                lap = true;
            }
            if i.key_pressed(Key::B) {
                brk = true;
            }
            if i.key_pressed(Key::D) {
                dist = true;
            }
            if i.key_pressed(Key::S) || i.key_pressed(Key::Enter) {
                save = true;
            }
            if i.key_pressed(Key::R) {
                reset = true;
            }
            if i.key_pressed(Key::Z) {
                zen = true;
            }
            if i.key_pressed(Key::P) {
                pin = true;
            }
            if i.key_pressed(Key::G) {
                cycle_theme = true;
            }
            if i.key_pressed(Key::Tab) {
                toggle_drawer = true;
            }
            if i.key_pressed(Key::M) {
                cycle_sound = true;
            }
            if i.key_pressed(Key::Questionmark) || i.key_pressed(Key::F1) {
                help = true;
            }
            if i.key_pressed(Key::Escape) {
                escape = true;
            }
            for (idx, k) in [
                Key::Num1,
                Key::Num2,
                Key::Num3,
                Key::Num4,
                Key::Num5,
                Key::Num6,
                Key::Num7,
                Key::Num8,
                Key::Num9,
            ]
            .iter()
            .enumerate()
            {
                if i.key_pressed(*k) {
                    subject_key = Some(idx);
                }
            }
        });

        if escape {
            if self.show_help {
                self.show_help = false;
                return;
            }
            if self.drawer_open {
                self.drawer_open = false;
                return;
            }
        }
        if help {
            self.show_help = !self.show_help;
        }
        if toggle_drawer && !self.zen_mode {
            self.drawer_open = !self.drawer_open;
        }
        if toggle {
            self.toggle_start_pause(now);
        }
        if lap {
            self.trigger_lap(now);
        }
        if brk {
            self.trigger_break(now);
        }
        if dist {
            self.trigger_distraction(now);
        }
        if save {
            self.trigger_finish_save(now);
        }
        if reset {
            self.trigger_reset(now);
        }
        if zen {
            self.toggle_zen(ctx);
        }
        if pin {
            self.toggle_always_on_top(ctx);
        }
        if cycle_theme {
            self.select_theme(self.theme.next(), ctx, now);
        }
        if cycle_sound {
            let summary = self.audio.cycle_quick_mix(self.theme, self.lang);
            self.audio.play_pusher_click();
            self.show_toast(
                format!("{}: {summary}", self.tr("Sound", "Ses")),
                self.theme.palette().accent_sweep,
                now,
            );
        }
        if let Some(idx) = subject_key
            && idx < self.journal.subjects().len()
        {
            self.selected_subject_idx = idx;
            let name = self.journal.subjects()[idx].name.clone();
            self.show_toast(
                format!("{}: {name}", self.tr("Subject", "Ders")),
                self.active_subject_info().2,
                now,
            );
            self.push_live_status(now);
        }
    }

    fn update_scene_texture(&mut self, ctx: &egui::Context, now: Instant) {
        let anim_time = if self.demo_mode {
            self.demo_time_secs
        } else {
            now.duration_since(self.started_at).as_secs_f64()
        };
        let gust = match self.distraction_gust_at {
            Some(ts) => {
                let age = now.duration_since(ts).as_secs_f32();
                if age < 1.8 { 1.0 - age / 1.8 } else { 0.0 }
            }
            None => 0.0,
        };
        let pulse = if self.demo_mode {
            self.demo_interaction_pulse
        } else {
            match self.interaction_at {
                Some(ts) => {
                    let age = now.duration_since(ts).as_secs_f32();
                    if age < INTERACTION_SECS {
                        1.0 - age / INTERACTION_SECS
                    } else {
                        0.0
                    }
                }
                None => 0.0,
            }
        };
        let blend_t = match self.theme_changed_at {
            Some(ts) => {
                let t = (now.duration_since(ts).as_secs_f32() / CROSSFADE_SECS).clamp(0.0, 1.0);
                if t >= 1.0 {
                    self.prev_theme = None;
                    self.theme_changed_at = None;
                }
                t
            }
            None => 1.0,
        };
        let state = SceneState {
            time_secs: anim_time,
            running: self.engine.is_running(),
            deep_flow: self.engine.deep_flow_active(now),
            is_break: self.demo_is_break || self.engine.phase().is_break(),
            distraction_gust: gust,
            interaction_pulse: pulse,
            interaction_pos: self.interaction_pos,
            theme: self.theme,
        };
        let img = self.scene_bank.render_blended(state, self.prev_theme, blend_t);
        match &mut self.scene_tex {
            Some(tex) => tex.set(img, TextureOptions::NEAREST),
            None => {
                self.scene_tex = Some(ctx.load_texture("world_scene", img, TextureOptions::NEAREST));
            }
        }
    }

    fn paint_full_bleed_scene(&self, painter: &egui::Painter, viewport: Rect) {
        let Some(tex) = &self.scene_tex else {
            painter.rect_filled(viewport, CornerRadius::ZERO, self.theme.palette().chassis);
            return;
        };
        let uv = scene_aspect_fill_uv(viewport);
        painter.image(tex.id(), viewport, uv, Color32::WHITE);
    }

    fn draw_top_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette, now: Instant) {
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.label(
                RichText::new("VIGIL")
                    .font(FontId::monospace(14.5))
                    .color(p.text_primary),
            );
            ui.add_space(14.0);

            if !self.zen_mode {
                for theme in ThemeKind::ALL {
                    let sel = self.theme == theme;
                    if text_nav_button(ui, theme.label(self.lang), sel, p).clicked() {
                        self.select_theme(theme, ctx, now);
                    }
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(4.0);
                if text_nav_button(ui, "?", self.show_help, p)
                    .on_hover_text(self.tr("Shortcuts (F1)", "Kısayollar (F1)"))
                    .clicked()
                {
                    self.show_help = !self.show_help;
                }
                if text_nav_button(
                    ui,
                    if self.zen_mode {
                        self.tr("Expand", "Genişlet")
                    } else {
                        "Zen"
                    },
                    self.zen_mode,
                    p,
                )
                .on_hover_text(self.tr("Compact mode (Z)", "Kompakt mod (Z)"))
                .clicked()
                {
                    self.toggle_zen(ctx);
                }
                if text_nav_button(
                    ui,
                    if self.always_on_top {
                        self.tr("Pinned", "Sabit")
                    } else {
                        self.tr("Pin", "Sabitle")
                    },
                    self.always_on_top,
                    p,
                )
                .on_hover_text(self.tr("Always on top (P)", "Her zaman üstte tut (P)"))
                .clicked()
                {
                    self.toggle_always_on_top(ctx);
                }
                if !self.zen_mode {
                    if text_nav_button(ui, self.tr("Journal", "Günlük"), self.drawer_open, p)
                        .on_hover_text(self.tr(
                            "Tasks, laps, analytics and sound mixer (Tab)",
                            "Görevler, tur, analiz ve ses mikseri (Tab)",
                        ))
                        .clicked()
                    {
                        self.drawer_open = !self.drawer_open;
                    }
                    ui.add_space(10.0);

                    let modes: [(StudyMode, &str); 3] = [
                        (
                            StudyMode::Pomodoro {
                                work_mins: 50,
                                short_break_mins: 10,
                                long_break_mins: 25,
                            },
                            "Pomo",
                        ),
                        (StudyMode::Chronometer, self.tr("Chrono", "Krono")),
                        (StudyMode::Flowmodoro { ratio: 5.0 }, self.tr("Flow", "Akış")),
                    ];
                    for (target, label) in modes {
                        let sel = self.engine.mode().kind_id() == target.kind_id();
                        if text_nav_button(ui, label, sel, p).clicked() {
                            self.engine.set_mode(target, now);
                            self.audio.play_pusher_click();
                            self.push_live_status(now);
                        }
                    }
                }
            });
        });
    }

    fn draw_lower_anchor(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        p: Palette,
        now: Instant,
    ) -> Rect {
        let elapsed = self.engine.elapsed_secs(now);
        let display_secs = self.engine.display_secs(now);
        let deep = self.engine.deep_flow_active(now);
        let is_break = self.demo_is_break || self.engine.phase().is_break();
        let (_, subject_name, subject_color) = self.active_subject_info();

        let anchor_h = if self.zen_mode { 126.0 } else { 156.0 };
        let anchor_rect = Rect::from_min_max(
            pos2(area.left() + 24.0, area.bottom() - anchor_h - 16.0),
            pos2(area.right() - 24.0, area.bottom() - 16.0),
        );

        ui.scope_builder(egui::UiBuilder::new().max_rect(anchor_rect), |ui| {
            ui.vertical(|ui| {
                let purity = self.engine.current_purity_percent(now);
                let status = match (self.lang, self.engine.phase(), self.engine.mode()) {
                    (Lang::En, Phase::Break { is_long: true, .. }, _) => {
                        format!("{subject_name}  /  Long break")
                    }
                    (Lang::En, Phase::Break { is_long: false, .. }, _) => {
                        format!("{subject_name}  /  Break")
                    }
                    (Lang::Tr, Phase::Break { is_long: true, .. }, _) => {
                        format!("{subject_name}  /  Uzun mola")
                    }
                    (Lang::Tr, Phase::Break { is_long: false, .. }, _) => {
                        format!("{subject_name}  /  Mola")
                    }
                    (Lang::En, Phase::Focus, StudyMode::Flowmodoro { .. }) => {
                        let earned = self.engine.current_earned_break_secs(now).round() as u64;
                        if deep {
                            format!(
                                "{subject_name}  /  Deep Flow {:.2}x  /  Break +{}  /  Purity {purity}%",
                                flow_multiplier(elapsed),
                                format_clock_whole(earned),
                            )
                        } else {
                            let rem = (DEEP_FLOW_THRESHOLD_SECS - elapsed).max(0.0).ceil() as u64;
                            format!(
                                "{subject_name}  /  Break +{}  /  Purity {purity}%  /  1.25x in {}",
                                format_clock_whole(earned),
                                format_clock_whole(rem)
                            )
                        }
                    }
                    (Lang::Tr, Phase::Focus, StudyMode::Flowmodoro { .. }) => {
                        let earned = self.engine.current_earned_break_secs(now).round() as u64;
                        if deep {
                            format!(
                                "{subject_name}  /  Derin Akış {:.2}x  /  Mola +{}  /  Saflık %{purity}",
                                flow_multiplier(elapsed),
                                format_clock_whole(earned),
                            )
                        } else {
                            let rem = (DEEP_FLOW_THRESHOLD_SECS - elapsed).max(0.0).ceil() as u64;
                            format!(
                                "{subject_name}  /  Mola +{}  /  Saflık %{purity}  /  1.25x için {}",
                                format_clock_whole(earned),
                                format_clock_whole(rem)
                            )
                        }
                    }
                    (Lang::En, Phase::Focus, StudyMode::Chronometer) => {
                        format!(
                            "{subject_name}  /  {} laps  /  Purity {purity}%",
                            self.engine.laps().len(),
                        )
                    }
                    (Lang::Tr, Phase::Focus, StudyMode::Chronometer) => {
                        format!(
                            "{subject_name}  /  {} tur  /  Saflık %{purity}",
                            self.engine.laps().len(),
                        )
                    }
                    (Lang::En, Phase::Focus, StudyMode::Pomodoro { .. }) => {
                        format!(
                            "{subject_name}  /  Cycle {}/4  /  Purity {purity}%",
                            (self.engine.completed_cycles_in_set() % 4) + 1,
                        )
                    }
                    (Lang::Tr, Phase::Focus, StudyMode::Pomodoro { .. }) => {
                        format!(
                            "{subject_name}  /  Döngü {}/4  /  Saflık %{purity}",
                            (self.engine.completed_cycles_in_set() % 4) + 1,
                        )
                    }
                };

                ui.horizontal(|ui| {
                    let (sq, _) = ui.allocate_exact_size(vec2(8.0, 14.0), Sense::hover());
                    ui.painter().rect_filled(
                        Rect::from_center_size(sq.center(), vec2(6.0, 6.0)),
                        CornerRadius::ZERO,
                        if deep { p.deep_flow } else { subject_color },
                    );
                    let st_font = FontId::proportional(if self.zen_mode { 11.5 } else { 13.0 });
                    let st_col = if deep { p.deep_flow } else { p.text_primary };
                    let (st_r, _) = ui.allocate_exact_size(
                        vec2(ui.available_width(), 16.0),
                        Sense::hover(),
                    );
                    ui.painter().text(
                        st_r.left_center() + vec2(1.0, 1.0),
                        Align2::LEFT_CENTER,
                        &status,
                        st_font.clone(),
                        Color32::from_black_alpha(195),
                    );
                    ui.painter().text(
                        st_r.left_center(),
                        Align2::LEFT_CENTER,
                        &status,
                        st_font,
                        st_col,
                    );
                });

                let clock_text = format_clock_tenths(display_secs);
                let clock_size = if self.zen_mode { 36.0 } else { 48.0 };
                let clock_color = if is_break {
                    p.break_accent
                } else if deep {
                    p.deep_flow
                } else {
                    p.text_primary
                };
                let (c_rect, _) = ui.allocate_exact_size(
                    vec2(ui.available_width(), clock_size + 8.0),
                    Sense::hover(),
                );
                let font = FontId::monospace(clock_size);
                ui.painter().text(
                    c_rect.left_center() + vec2(2.0, 2.0),
                    Align2::LEFT_CENTER,
                    &clock_text,
                    font.clone(),
                    Color32::from_black_alpha(180),
                );
                ui.painter().text(
                    c_rect.left_center(),
                    Align2::LEFT_CENTER,
                    &clock_text,
                    font,
                    clock_color,
                );

                let prog_frac = match (self.engine.phase(), self.engine.mode()) {
                    (Phase::Break { duration_secs, .. }, _) => {
                        (display_secs / duration_secs.max(1.0)).clamp(0.0, 1.0) as f32
                    }
                    (Phase::Focus, StudyMode::Pomodoro { work_mins, .. }) => {
                        (elapsed / (work_mins as f64 * 60.0).max(1.0)).clamp(0.0, 1.0) as f32
                    }
                    (Phase::Focus, StudyMode::Flowmodoro { .. }) => {
                        (elapsed / DEEP_FLOW_THRESHOLD_SECS).clamp(0.0, 1.0) as f32
                    }
                    (Phase::Focus, StudyMode::Chronometer) => ((elapsed % 60.0) / 60.0) as f32,
                };
                let bar_w = if self.zen_mode { 240.0 } else { 360.0 };
                let (bar_r, _) = ui.allocate_exact_size(vec2(bar_w, 3.0), Sense::hover());
                ui.painter()
                    .rect_filled(bar_r, CornerRadius::ZERO, p.hairline.gamma_multiply(0.75));
                if prog_frac > 0.0 {
                    ui.painter().rect_filled(
                        Rect::from_min_size(bar_r.min, vec2(bar_r.width() * prog_frac, 3.0)),
                        CornerRadius::ZERO,
                        if deep { p.deep_flow } else { p.accent_sweep },
                    );
                }

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    let primary_label = if self.engine.is_running() {
                        self.tr("Pause", "Duraklat")
                    } else {
                        self.tr("Start", "Başlat")
                    };
                    let primary_fill = if is_break {
                        p.break_accent
                    } else if deep {
                        p.deep_flow
                    } else {
                        p.accent_sweep
                    };
                    let primary = egui::Button::new(
                        RichText::new(primary_label)
                            .font(FontId::proportional(13.5))
                            .color(p.chassis),
                    )
                    .fill(primary_fill)
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(2))
                    .min_size(vec2(96.0, 32.0));
                    if ui
                        .add(primary)
                        .on_hover_text(self.tr("Start / Pause (Space)", "Başlat / Duraklat (Boşluk)"))
                        .clicked()
                    {
                        self.toggle_start_pause(now);
                    }

                    ui.add_space(6.0);

                    if self.engine.phase().is_break() {
                        if quiet_action(ui, self.tr("Back to Focus", "Odağa Dön"), p)
                            .on_hover_text(self.tr("End break (B)", "Molayı bitir (B)"))
                            .clicked()
                        {
                            self.trigger_break(now);
                        }
                    } else if self.engine.mode().is_flowmodoro() {
                        let earned = self.engine.current_earned_break_secs(now).round() as u64;
                        let lbl = if earned >= 12 {
                            format!(
                                "{} +{}",
                                self.tr("Break", "Mola"),
                                format_clock_whole(earned)
                            )
                        } else {
                            self.tr("Break", "Mola").into()
                        };
                        if quiet_action(ui, &lbl, p)
                            .on_hover_text(self.tr("Take earned break (B)", "Kazanılan molaya geç (B)"))
                            .clicked()
                        {
                            self.trigger_break(now);
                        }
                    }

                    if !self.zen_mode && !self.engine.phase().is_break() {
                        if quiet_action(ui, self.tr("Lap", "Tur"), p)
                            .on_hover_text(self.tr("Split lap (L)", "Tur böl (L)"))
                            .clicked()
                        {
                            self.trigger_lap(now);
                        }
                        let d_count = self.engine.distraction_count();
                        let d_base = self.tr("Distracted", "Dağıldı");
                        let d_lbl = if d_count > 0 {
                            format!("{d_base} ({d_count})")
                        } else {
                            d_base.into()
                        };
                        if quiet_action(ui, &d_lbl, p)
                            .on_hover_text(self.tr("Mark distraction (D)", "Dikkat dağıldı (D)"))
                            .clicked()
                        {
                            self.trigger_distraction(now);
                        }
                    }

                    if quiet_action(ui, self.tr("Save", "Kaydet"), p)
                        .on_hover_text(self.tr("Finish and save (S)", "Bitir ve kaydet (S)"))
                        .clicked()
                    {
                        self.trigger_finish_save(now);
                    }
                    if !self.zen_mode
                        && quiet_action(ui, self.tr("Reset", "Sıfırla"), p)
                            .on_hover_text(self.tr("Reset (R)", "Sıfırla (R)"))
                            .clicked()
                    {
                        self.trigger_reset(now);
                    }

                    if !self.zen_mode && !self.drawer_open {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let summary = self.audio.active_summary(self.lang);
                            let s_lbl = format!("{}: {summary}", self.tr("Sound", "Ses"));
                            if quiet_action(ui, &s_lbl, p)
                                .on_hover_text(self.tr(
                                    "Cycle sound mix (M) or open Journal > Sound Mixer",
                                    "Ses karışımını değiştir (M) veya Günlük > Ses Mikseri",
                                ))
                                .clicked()
                            {
                                self.audio.cycle_quick_mix(self.theme, self.lang);
                                self.audio.play_pusher_click();
                            }

                            let note_hint = self.tr("Add session note...", "Görev notu ekle...");
                            ui.add_space(10.0);
                            ui.add_sized(
                                [230.0, 26.0],
                                TextEdit::singleline(&mut self.note_input)
                                    .frame(Frame::new().fill(Color32::TRANSPARENT))
                                    .hint_text(note_hint)
                                    .font(FontId::proportional(12.5)),
                            );
                        });
                    }
                });

                if let Some(toast) = &self.toast
                    && now < toast.expires_at
                {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&toast.text)
                            .font(FontId::proportional(12.0))
                            .color(toast.accent),
                    );
                }
            });
        });

        anchor_rect
    }

    fn draw_drawer(&mut self, ui: &mut egui::Ui, drawer_rect: Rect, p: Palette, now: Instant) {
        let painter = ui.painter();
        painter.rect_filled(drawer_rect, CornerRadius::ZERO, p.panel.gamma_multiply(0.95));
        painter.line_segment(
            [drawer_rect.left_top(), drawer_rect.left_bottom()],
            Stroke::new(1.0, p.hairline),
        );

        let inner = drawer_rect.shrink2(vec2(16.0, 10.0));
        let today = Local::now().date_naive();
        let live_focus = if self.engine.phase().is_focus() {
            self.engine.elapsed_secs(now).floor() as u64
        } else {
            0
        };
        let today_total = self.journal.today_focus_secs(today) + live_focus;
        let goal_secs = self.journal.daily_goal_mins() as u64 * 60;
        let streak = self.journal.streak_days(today);
        let avg_purity = self.journal.average_purity_percent(Some(7), today);
        let rank = self.journal.knight_rank(live_focus);

        // Pin the 6-channel Sound Mixer + live oscilloscope cleanly at the bottom of the drawer
        let mixer_h = 140.0_f32;
        let mixer_rect = Rect::from_min_max(
            pos2(inner.left(), (inner.bottom() - mixer_h).max(inner.top() + 300.0)),
            inner.max,
        );
        let upper_rect = Rect::from_min_max(inner.min, pos2(inner.right(), mixer_rect.top() - 6.0));

        ui.scope_builder(egui::UiBuilder::new().max_rect(upper_rect), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            // Drawer header: RPG Rank, Language Toggle (EN/TR) & Close
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{}.{}  {}",
                        self.tr("Lv", "Sv"),
                        rank.level,
                        rank.title(self.lang)
                    ))
                    .font(FontId::proportional(13.0))
                    .color(p.deep_flow),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if text_nav_button(ui, self.tr("Close", "Kapat"), false, p).clicked() {
                        self.drawer_open = false;
                    }
                    if text_nav_button(ui, self.lang.code(), false, p)
                        .on_hover_text(self.tr("Switch language (EN / TR)", "Dil değiştir (EN / TR)"))
                        .clicked()
                    {
                        self.lang = self.lang.toggle();
                        self.journal.set_lang(self.lang);
                        self.push_live_status(now);
                    }
                });
            });
            let total_h = (self.journal.total_focus_secs() + live_focus) / 3600;
            let h_unit = self.tr("h", "s");
            let streak_line = if self.lang == Lang::En {
                format!("Streak: {streak}d  /  Purity {avg_purity}%")
            } else {
                format!("Seri: {streak} gün  /  Saflık %{avg_purity}")
            };
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(streak_line)
                        .font(FontId::proportional(10.8))
                        .color(p.text_secondary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{total_h}{h_unit} / {}{h_unit} XP", rank.next_level_hours))
                            .font(FontId::monospace(9.0))
                            .color(p.text_muted),
                    );
                });
            });
            ui.add_space(2.0);
            draw_flat_bar(ui, rank.xp_progress, p.deep_flow, p.elevated, 4.0);

            hairline_spacer(ui, p, 5.0);

            // Daily Goal
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{}: {} / {}",
                        self.tr("Today", "Bugün"),
                        format_duration_human(today_total, self.lang),
                        format_duration_human(goal_secs, self.lang)
                    ))
                    .font(FontId::proportional(11.8))
                    .color(p.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .small_button("+")
                        .on_hover_text(self.tr("Goal +30m", "Hedef +30 dk"))
                        .clicked()
                    {
                        let cur = self.journal.daily_goal_mins();
                        self.journal.set_daily_goal_mins(cur + 30);
                        let _ = self.journal.save();
                    }
                    if ui
                        .small_button("-")
                        .on_hover_text(self.tr("Goal -30m", "Hedef -30 dk"))
                        .clicked()
                    {
                        let cur = self.journal.daily_goal_mins();
                        self.journal.set_daily_goal_mins(cur.saturating_sub(30));
                        let _ = self.journal.save();
                    }
                });
            });
            ui.add_space(2.0);
            let goal_pct = (today_total as f32 / goal_secs.max(1) as f32).clamp(0.0, 1.0);
            draw_flat_bar(
                ui,
                goal_pct,
                if goal_pct >= 1.0 { p.rattrapante } else { p.accent_sweep },
                p.elevated,
                5.0,
            );

            hairline_spacer(ui, p, 5.0);

            // Subjects
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(self.tr("Subjects", "Dersler"))
                        .font(FontId::proportional(11.8))
                        .color(p.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if text_nav_button(
                        ui,
                        if self.adding_subject {
                            self.tr("Cancel", "Vazgeç")
                        } else {
                            self.tr("+ Add", "+ Ekle")
                        },
                        false,
                        p,
                    )
                    .clicked()
                    {
                        self.adding_subject = !self.adding_subject;
                    }
                });
            });
            ui.add_space(3.0);
            let subjects = self.journal.subjects().to_vec();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 4.0);
                for (idx, subj) in subjects.iter().enumerate() {
                    let sel = idx == self.selected_subject_idx;
                    let dot_c = hex(&subj.color_hex);
                    if subject_chip_button(ui, &subj.name, dot_c, sel, p)
                        .on_hover_text(format!("{}: {}", self.tr("Shortcut", "Kısayol"), idx + 1))
                        .clicked()
                    {
                        self.selected_subject_idx = idx;
                        self.push_live_status(now);
                    }
                }
            });
            if self.adding_subject {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let subj_hint = self.tr("New subject name", "Yeni ders adı");
                    let resp = ui.add_sized(
                        [ui.available_width() - 56.0, 22.0],
                        TextEdit::singleline(&mut self.new_subject_input)
                            .hint_text(subj_hint),
                    );
                    let submitted = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    if (ui.small_button(self.tr("Add", "Ekle")).clicked() || submitted)
                        && let Some(created) = self.journal.add_subject(&self.new_subject_input)
                    {
                        let _ = self.journal.save();
                        if let Some(pos) = self
                            .journal
                            .subjects()
                            .iter()
                            .position(|s| s.id == created.id)
                        {
                            self.selected_subject_idx = pos;
                        }
                        self.new_subject_input.clear();
                        self.adding_subject = false;
                    }
                });
            }

            hairline_spacer(ui, p, 5.0);

            // 4 Drawer Tabs
            ui.horizontal(|ui| {
                for (tab, label) in [
                    (DrawerTab::Tasks, self.tr("Tasks", "Görevler")),
                    (DrawerTab::Laps, self.tr("Laps", "Turlar")),
                    (DrawerTab::Analytics, self.tr("12 Weeks", "12 Hafta")),
                    (DrawerTab::History, self.tr("Sessions", "Oturumlar")),
                ] {
                    if text_nav_button(ui, label, self.drawer_tab == tab, p).clicked() {
                        self.drawer_tab = tab;
                    }
                }
            });
            ui.add_space(4.0);

            let tab_h = ui.available_height().max(110.0);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), tab_h),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_clip_rect(ui.max_rect());
                    match self.drawer_tab {
                        DrawerTab::Tasks => self.draw_tasks_tab(ui, p, now),
                        DrawerTab::Laps => self.draw_laps_tab(ui, p),
                        DrawerTab::Analytics => self.draw_analytics_tab(ui, p, now),
                        DrawerTab::History => self.draw_history_tab(ui, p),
                    }
                },
            );
        });

        // Subtle separator line directly above the pinned Sound Mixer
        ui.painter().line_segment(
            [pos2(mixer_rect.left(), mixer_rect.top() - 3.0), pos2(mixer_rect.right(), mixer_rect.top() - 3.0)],
            Stroke::new(1.0, p.hairline.gamma_multiply(0.85)),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(mixer_rect), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            self.draw_sound_mixer(ui, p);
        });
    }

    fn draw_tasks_tab(&mut self, ui: &mut egui::Ui, p: Palette, now: Instant) {
        ui.horizontal(|ui| {
            let input_w = (ui.available_width() - 56.0).max(120.0);
            let task_hint = self.tr("Add a task...", "Yeni görev ekle...");
            let resp = ui.add_sized(
                [input_w, 24.0],
                TextEdit::singleline(&mut self.new_task_input)
                    .hint_text(task_hint)
                    .font(FontId::proportional(11.5)),
            );
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if (ui.small_button(self.tr("Add", "Ekle")).clicked() || enter)
                && self.journal.add_task(&self.new_task_input).is_some()
            {
                self.new_task_input.clear();
                self.audio.play_pusher_click();
            }
        });
        ui.add_space(6.0);

        let tasks = self.journal.tasks().to_vec();
        if tasks.is_empty() {
            ui.add_space(14.0);
            ui.label(
                RichText::new(self.tr(
                    "Add tasks for this session. Completed items play a chime.",
                    "Bu oturum için görev ekleyin. Tamamlananlar sesli onay verir.",
                ))
                .font(FontId::proportional(11.5))
                .color(p.text_muted),
            );
            return;
        }

        let mut toggle_id: Option<String> = None;
        let mut delete_id: Option<String> = None;
        let mut focus_title: Option<String> = None;

        egui::ScrollArea::vertical()
            .max_height((ui.available_height() - 22.0).max(90.0))
            .show(ui, |ui| {
                for task in &tasks {
                    ui.horizontal(|ui| {
                        let (cb_rect, cb_resp) =
                            ui.allocate_exact_size(vec2(14.0, 14.0), Sense::click());
                        let cp = ui.painter();
                        cp.rect_filled(
                            cb_rect,
                            CornerRadius::same(1),
                            if task.done { p.rattrapante } else { p.elevated },
                        );
                        cp.rect_stroke(
                            cb_rect,
                            CornerRadius::same(1),
                            Stroke::new(1.0, if task.done { p.rattrapante } else { p.hairline }),
                            StrokeKind::Inside,
                        );
                        if task.done {
                            // Paint crisp pixel checkmark (no Unicode glyph dependency)
                            let c = p.chassis;
                            cp.line_segment(
                                [cb_rect.left_center() + vec2(3.0, 0.5), cb_rect.center() + vec2(-0.5, 3.5)],
                                Stroke::new(1.8, c),
                            );
                            cp.line_segment(
                                [cb_rect.center() + vec2(-0.5, 3.5), cb_rect.right_top() + vec2(-2.5, 3.5)],
                                Stroke::new(1.8, c),
                            );
                        }
                        if cb_resp.clicked() {
                            toggle_id = Some(task.id.clone());
                        }

                        let text_col = if task.done { p.text_muted } else { p.text_primary };
                        let mut rt = RichText::new(&task.title)
                            .font(FontId::proportional(11.8))
                            .color(text_col);
                        if task.done {
                            rt = rt.strikethrough();
                        }
                        let max_lbl_w = (ui.available_width() - 62.0).max(80.0);
                        let mut lbl_clicked = false;
                        ui.allocate_ui_with_layout(
                            vec2(max_lbl_w, 18.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                let resp = ui.add(
                                    egui::Label::new(rt).truncate().sense(Sense::click()),
                                );
                                lbl_clicked = resp.clicked();
                            },
                        );
                        if lbl_clicked {
                            toggle_id = Some(task.id.clone());
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .small_button("x")
                                .on_hover_text(self.tr("Delete task", "Görevi sil"))
                                .clicked()
                            {
                                delete_id = Some(task.id.clone());
                            }
                            if !task.done
                                && ui
                                    .small_button(self.tr("Focus", "Odak"))
                                    .on_hover_text(self.tr(
                                        "Set as active session note",
                                        "Bu görevi aktif not olarak seç",
                                    ))
                                    .clicked()
                            {
                                focus_title = Some(task.title.clone());
                            }
                        });
                    });
                    ui.add_space(4.0);
                }
            });

        if let Some(id) = toggle_id
            && let Some(done) = self.journal.toggle_task(&id)
        {
            if done {
                self.audio.play_task_complete();
                self.interaction_at = Some(now);
                self.show_toast(self.tr("Task completed.", "Görev tamamlandı."), p.rattrapante, now);
            } else {
                self.audio.play_pusher_click();
            }
        }
        if let Some(id) = delete_id {
            self.journal.delete_task(&id);
        }
        if let Some(title) = focus_title {
            self.note_input = title.clone();
            self.show_toast(format!("{}: {title}", self.tr("Focus", "Odak")), p.accent_sweep, now);
            self.push_live_status(now);
        }

        if tasks.iter().any(|t| t.done) {
            ui.add_space(2.0);
            if text_nav_button(
                ui,
                self.tr("Clear completed", "Tamamlananları temizle"),
                false,
                p,
            )
            .clicked()
            {
                self.journal.clear_completed_tasks();
            }
        }
    }

    fn draw_sound_mixer(&mut self, ui: &mut egui::Ui, p: Palette) {
        let mut master_vol = self.audio.volume();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(self.tr("Sound Mixer", "Ses Mikseri"))
                    .font(FontId::proportional(11.5))
                    .color(p.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add_sized([72.0, 14.0], egui::Slider::new(&mut master_vol, 0.0..=1.0).show_value(false))
                    .on_hover_text(self.tr("Master volume", "Ana ses seviyesi"))
                    .changed()
                {
                    self.audio.set_volume(master_vol);
                }
                if text_nav_button(
                    ui,
                    if self.audio.is_muted() {
                        self.tr("Unmute", "Aç")
                    } else {
                        self.tr("Mute", "Sus")
                    },
                    self.audio.is_muted(),
                    p,
                )
                .clicked()
                {
                    self.audio.toggle_mute();
                }
                if text_nav_button(ui, self.tr("World", "Dünya"), false, p)
                    .on_hover_text(self.tr(
                        "Load recommended mix for this world",
                        "Bu dünyanın önerilen ses miksini yükle",
                    ))
                    .clicked()
                {
                    self.audio.apply_world_preset(self.theme);
                    self.audio.play_pusher_click();
                }
            });
        });
        ui.add_space(3.0);

        // 3 rows x 2 columns of independent channel sliders
        let col_w = (ui.available_width() - 10.0) * 0.5;
        let pairs: [(AmbientChannel, AmbientChannel); 3] = [
            (AmbientChannel::Campfire, AmbientChannel::Rain),
            (AmbientChannel::CatPurr, AmbientChannel::BrownDeep),
            (AmbientChannel::GammaBinaural, AmbientChannel::Tick),
        ];
        for (l_ch, r_ch) in pairs {
            ui.horizontal(|ui| {
                self.draw_channel_slider(ui, l_ch, col_w, p);
                ui.add_space(10.0);
                self.draw_channel_slider(ui, r_ch, col_w, p);
            });
            ui.add_space(1.0);
        }

        // Live oscilloscope waveform
        ui.add_space(2.0);
        let (srect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
        let sp = ui.painter();
        sp.rect_filled(srect, CornerRadius::ZERO, p.scope_bg);
        let mid_y = srect.center().y;
        let samples = self.audio.snapshot_scope();
        let line_col = if !self.audio.any_active() || self.audio.is_muted() {
            p.text_muted.gamma_multiply(0.35)
        } else {
            p.accent_sweep
        };
        let usable_w = (srect.width() - 8.0).max(1.0);
        let amp = (srect.height() * 0.42).max(2.0);
        let pts: Vec<Pos2> = samples
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let x = srect.left() + 4.0 + (i as f32 / (samples.len() - 1) as f32) * usable_w;
                let y = mid_y - (s.clamp(-0.9, 0.9) * amp * 2.2).clamp(-amp, amp);
                pos2(x, y)
            })
            .collect();
        sp.add(Shape::line(pts, Stroke::new(1.5, line_col)));
    }

    fn draw_channel_slider(&mut self, ui: &mut egui::Ui, ch: AmbientChannel, width: f32, p: Palette) {
        let mut level = self.audio.channel_level(ch);
        let active = level > 0.01;
        ui.allocate_ui_with_layout(
            vec2(width, 18.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                let lbl_col = if active { p.accent_sweep } else { p.text_muted };
                let lbl = ui
                    .add_sized(
                        [54.0, 16.0],
                        egui::Label::new(
                            RichText::new(ch.short_label(self.lang))
                                .font(FontId::proportional(10.8))
                                .color(lbl_col),
                        )
                        .sense(Sense::click()),
                    )
                    .on_hover_text(ch.label(self.lang));
                if lbl.clicked() {
                    let next = if active { 0.0 } else { 0.60 };
                    self.audio.set_channel_level(ch, next);
                    self.audio.play_pusher_click();
                    level = next;
                }
                let slider_w = (width - 60.0).max(40.0);
                if ui
                    .add_sized(
                        [slider_w, 14.0],
                        egui::Slider::new(&mut level, 0.0..=1.0).show_value(false),
                    )
                    .changed()
                {
                    self.audio.set_channel_level(ch, level);
                }
            },
        );
    }

    fn draw_laps_tab(&self, ui: &mut egui::Ui, p: Palette) {
        let laps = self.engine.laps();
        if laps.is_empty() {
            ui.add_space(16.0);
            ui.label(
                RichText::new(self.tr(
                    "No laps yet. Press L or click Lap while running.",
                    "Henüz tur bölünmedi. Çalışırken L tuşuna veya Tur düğmesine basın.",
                ))
                .font(FontId::proportional(11.5))
                .color(p.text_muted),
            );
            return;
        }
        let deltas = lap_pace_deltas(laps);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (idx, lap) in laps.iter().enumerate().rev() {
                let d = deltas[idx];
                let d_str = if laps.len() == 1 {
                    "-".into()
                } else if d < -0.05 {
                    format!("-{}", format_clock_tenths(d.abs()))
                } else if d > 0.05 {
                    format!("+{}", format_clock_tenths(d))
                } else {
                    "±0.0".into()
                };
                let d_col = if laps.len() == 1 {
                    p.text_muted
                } else if d < -0.05 {
                    p.rattrapante
                } else if d > 0.05 {
                    p.accent_sweep
                } else {
                    p.text_secondary
                };
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{:02}", lap.index))
                            .font(FontId::monospace(10.0))
                            .color(p.text_muted),
                    );
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(format_clock_tenths(lap.split_secs))
                            .font(FontId::monospace(10.5))
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format_clock_tenths(lap.cumulative_secs))
                                .font(FontId::monospace(9.5))
                                .color(p.text_muted),
                        );
                        ui.add_space(12.0);
                        ui.label(RichText::new(d_str).font(FontId::monospace(9.5)).color(d_col));
                    });
                });
                ui.add_space(4.0);
            }
        });
    }

    fn draw_analytics_tab(&mut self, ui: &mut egui::Ui, p: Palette, now: Instant) {
        let today = Local::now().date_naive();
        let heatmap = self.journal.last_84_days_heatmap(today);

        let cols = 12usize;
        let rows = 7usize;
        let gap = 2.0_f32;
        let cell = ((ui.available_width() - 30.0 - gap * (cols - 1) as f32) / cols as f32)
            .clamp(8.0, 9.5);
        let grid_h = rows as f32 * cell + (rows - 1) as f32 * gap;
        let (grid_rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), grid_h), Sense::hover());
        let pointer = ui.ctx().pointer_hover_pos();
        let mut hovered_info: Option<String> = None;

        for (i, (date, secs)) in heatmap.iter().enumerate() {
            let col = i / 7;
            let row = i % 7;
            if col == 0 && (row == 0 || row == 2 || row == 4 || row == 6) {
                ui.painter().text(
                    pos2(
                        grid_rect.left(),
                        grid_rect.top() + row as f32 * (cell + gap) + cell * 0.5,
                    ),
                    Align2::LEFT_CENTER,
                    weekday_short(date.weekday(), self.lang),
                    FontId::proportional(9.5),
                    p.text_muted,
                );
            }
            let r = Rect::from_min_size(
                pos2(
                    grid_rect.left() + 26.0 + col as f32 * (cell + gap),
                    grid_rect.top() + row as f32 * (cell + gap),
                ),
                vec2(cell, cell),
            );
            let intensity = match *secs {
                0 => 0.0,
                1..=1799 => 0.30,
                1800..=3599 => 0.55,
                3600..=7199 => 0.80,
                _ => 1.0,
            };
            let fill = if *date > today {
                p.elevated.gamma_multiply(0.30)
            } else if intensity == 0.0 {
                p.elevated
            } else {
                blend(p.elevated, p.accent_sweep, intensity)
            };
            ui.painter().rect_filled(r, CornerRadius::ZERO, fill);
            if *date == today {
                ui.painter().rect_stroke(
                    r,
                    CornerRadius::ZERO,
                    Stroke::new(1.5, p.deep_flow),
                    StrokeKind::Inside,
                );
            }
            if let Some(pos) = pointer
                && r.contains(pos)
                && *date <= today
            {
                hovered_info = Some(format!(
                    "{}: {}",
                    date.format("%d.%m.%Y"),
                    format_duration_human(*secs, self.lang)
                ));
            }
        }
        ui.add_space(2.0);
        ui.label(
            RichText::new(
                hovered_info.unwrap_or_else(|| self.tr("Hover a cell for details", "Kutu üzerine gelin").into()),
            )
            .font(FontId::proportional(10.2))
            .color(p.text_muted),
        );

        ui.add_space(3.0);
        let breakdown = self.journal.subject_breakdown(Some(30), today);
        if !breakdown.is_empty() {
            let (sbar, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 5.0), Sense::hover());
            let mut x = sbar.left();
            for st in &breakdown {
                let w = (sbar.width() * st.share).max(3.0);
                ui.painter().rect_filled(
                    Rect::from_min_size(pos2(x, sbar.top()), vec2(w, sbar.height())),
                    CornerRadius::ZERO,
                    hex(&st.color_hex),
                );
                x += w;
            }
            ui.add_space(3.0);
            for st in breakdown.iter().take(2) {
                ui.horizontal(|ui| {
                    let (d, _) = ui.allocate_exact_size(vec2(8.0, 12.0), Sense::hover());
                    ui.painter().rect_filled(
                        Rect::from_center_size(d.center(), vec2(6.0, 6.0)),
                        CornerRadius::ZERO,
                        hex(&st.color_hex),
                    );
                    ui.label(
                        RichText::new(&st.name)
                            .font(FontId::proportional(10.8))
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(if self.lang == Lang::En {
                                format!(
                                    "{} ({}%)",
                                    format_duration_human(st.total_secs, self.lang),
                                    (st.share * 100.0).round() as u32
                                )
                            } else {
                                format!(
                                    "{} (%{})",
                                    format_duration_human(st.total_secs, self.lang),
                                    (st.share * 100.0).round() as u32
                                )
                            })
                            .font(FontId::proportional(10.4))
                            .color(p.text_secondary),
                        );
                    });
                });
            }
        }

        ui.add_space(5.0);
        ui.horizontal(|ui| {
            if compact_quiet_action(ui, self.tr("Copy MD", "MD Kopyala"), p).clicked() {
                let md = self.journal.render_markdown_report(today, self.lang);
                ui.ctx().copy_text(md);
                self.show_toast(
                    self.tr("Markdown report copied.", "Markdown raporu kopyalandı."),
                    p.rattrapante,
                    now,
                );
            }
            if compact_quiet_action(ui, self.tr("Save CSV", "CSV Kaydet"), p).clicked() {
                let csv = self.journal.render_csv();
                let out_path = self
                    .journal
                    .path()
                    .with_file_name(format!("vigil-report-{today}.csv"));
                match std::fs::write(&out_path, csv) {
                    Ok(()) => self.show_toast(
                        format!("{}: {}", self.tr("Saved", "Kaydedildi"), out_path.display()),
                        p.rattrapante,
                        now,
                    ),
                    Err(e) => self.show_toast(format!("{}: {e}", self.tr("Error", "Hata")), p.break_accent, now),
                }
            }
        });
    }

    fn draw_history_tab(&self, ui: &mut egui::Ui, p: Palette) {
        let sessions = self.journal.sessions();
        if sessions.is_empty() {
            ui.add_space(16.0);
            ui.label(
                RichText::new(self.tr(
                    "No sessions yet. Saved study blocks appear here.",
                    "Henüz oturum yok. Kaydedilen çalışmalar burada görünür.",
                ))
                .font(FontId::proportional(11.5))
                .color(p.text_muted),
            );
            return;
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for s in sessions.iter().rev().take(40) {
                let subj_color = self
                    .journal
                    .subjects()
                    .iter()
                    .find(|sub| sub.id == s.subject_id || sub.name == s.subject_name)
                    .map(|sub| hex(&sub.color_hex))
                    .unwrap_or(p.accent_sweep);
                ui.horizontal(|ui| {
                    let (d, _) = ui.allocate_exact_size(vec2(8.0, 14.0), Sense::hover());
                    ui.painter().rect_filled(
                        Rect::from_center_size(d.center(), vec2(6.0, 6.0)),
                        CornerRadius::ZERO,
                        subj_color,
                    );
                    ui.label(
                        RichText::new(&s.subject_name)
                            .font(FontId::proportional(11.8))
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format_duration_human(s.duration_secs, self.lang))
                                .font(FontId::proportional(11.2))
                                .color(p.text_secondary),
                        );
                    });
                });
                ui.label(
                    RichText::new(if self.lang == Lang::En {
                        format!(
                            "{} / {} / Purity {}%",
                            s.finished_at.format("%d.%m %H:%M"),
                            s.mode_label,
                            s.purity_percent
                        )
                    } else {
                        format!(
                            "{} / {} / Saflık %{}",
                            s.finished_at.format("%d.%m %H:%M"),
                            s.mode_label,
                            s.purity_percent
                        )
                    })
                    .font(FontId::proportional(10.2))
                    .color(p.text_muted),
                );
                ui.add_space(5.0);
            }
        });
    }

    fn draw_help_window(&mut self, ctx: &egui::Context, p: Palette) {
        let mut open = self.show_help;
        let rows: [(&str, &str); 13] = if self.lang == Lang::En {
            [
                ("Space", "Start / Pause"),
                ("Tab", "Toggle journal, tasks & mixer drawer"),
                ("G", "Cycle world (5 HD themes)"),
                ("Click", "Interact with scene (cat / fire / meteor)"),
                ("L", "Split lap"),
                ("B", "Take earned break or return to focus"),
                ("D", "Mark distraction"),
                ("S / Enter", "Save session"),
                ("R", "Reset"),
                ("M", "Cycle sound mix"),
                ("1-9", "Select subject"),
                ("Z", "Zen compact mode (640x360)"),
                ("P", "Always on top"),
            ]
        } else {
            [
                ("Boşluk", "Başlat / Duraklat"),
                ("Tab", "Günlük, görev ve ses mikseri paneli"),
                ("G", "Dünya değiştir (5 tema)"),
                ("Tıkla", "Sahneyle etkileşim (kedi / ateş / meteor)"),
                ("L", "Tur böl"),
                ("B", "Kazanılan molaya geç veya odağa dön"),
                ("D", "Dikkat dağıldı işaretle"),
                ("S / Enter", "Oturumu kaydet"),
                ("R", "Sıfırla"),
                ("M", "Ses karışımını değiştir"),
                ("1-9", "Ders seçimi"),
                ("Z", "Zen kompakt mod (640x360)"),
                ("P", "Her zaman üstte tut"),
            ]
        };
        egui::Window::new(self.tr("Shortcuts", "Kısayollar"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                for (k, desc) in rows {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{k:<10}"))
                                .font(FontId::proportional(12.0))
                                .color(p.accent_sweep),
                        );
                        ui.label(
                            RichText::new(desc)
                                .font(FontId::proportional(12.0))
                                .color(p.text_primary),
                        );
                    });
                }
            });
        self.show_help = open;
    }
}

impl eframe::App for VigilApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = Instant::now();
        let events = self.engine.tick(now);
        self.handle_engine_events(events, now);
        self.handle_shortcuts(&ctx, now);

        if let Some(toast) = &self.toast
            && now >= toast.expires_at
        {
            self.toast = None;
        }

        if !self.demo_mode
            && self.engine.is_running()
            && now.duration_since(self.last_live_push) >= Duration::from_secs(1)
        {
            self.push_live_status(now);
            self.last_live_push = now;
        }

        self.update_scene_texture(&ctx, now);
        let p = self.theme.palette();

        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.chassis).inner_margin(Margin::ZERO))
            .show(ui, |ui| {
                let viewport = ui.max_rect();
                self.paint_full_bleed_scene(ui.painter(), viewport);

                // Top floating navigation bar
                let top_bar = Rect::from_min_max(
                    pos2(viewport.left() + 16.0, viewport.top() + 10.0),
                    pos2(viewport.right() - 16.0, viewport.top() + 40.0),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(top_bar), |ui| {
                    self.draw_top_bar(ui, &ctx, p, now);
                });

                // Quiet lower-third anchor shrinks when right drawer is open
                let anchor_right = if self.drawer_open && !self.zen_mode {
                    (viewport.right() - 364.0).max(viewport.left() + 360.0)
                } else {
                    viewport.right()
                };
                let anchor_area = Rect::from_min_max(
                    pos2(viewport.left(), viewport.top() + 44.0),
                    pos2(anchor_right, viewport.bottom()),
                );
                let anchor_rect = self.draw_lower_anchor(ui, anchor_area, p, now);

                // On-demand right slide-over drawer
                let drawer_rect = if self.drawer_open && !self.zen_mode {
                    let dr = Rect::from_min_max(
                        pos2(
                            (viewport.right() - 364.0).max(viewport.left() + 320.0),
                            viewport.top() + 44.0,
                        ),
                        viewport.max,
                    );
                    self.draw_drawer(ui, dr, p, now);
                    Some(dr)
                } else {
                    None
                };

                // Interactive background scene clicks (cat purr/wake, campfire stoke, meteor)
                let clicked_pos = ctx.input(|i| {
                    if i.pointer.primary_clicked() {
                        i.pointer.interact_pos()
                    } else {
                        None
                    }
                });
                if let Some(pos) = clicked_pos
                    && !self.show_help
                    && viewport.contains(pos)
                    && !top_bar.contains(pos)
                    && !anchor_rect.contains(pos)
                    && drawer_rect.is_none_or(|dr| !dr.contains(pos))
                {
                    self.handle_scene_click(pos, viewport, now);
                }
            });

        if self.show_help {
            self.draw_help_window(&ctx, p);
        }

        // Demo multi-frame GIF capture or single PNG capture
        if self.demo_mode
            && let Ok(gif_dir) = std::env::var("VIGIL_GIF_DIR")
        {
            let done = self.gif_frames_done.load(Ordering::SeqCst);
            if done >= GIF_FRAME_COUNT {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            } else if ctx.cumulative_pass_nr() >= 4
                && self.gif_next_idx < GIF_FRAME_COUNT
                && !self.gif_inflight.swap(true, Ordering::SeqCst)
            {
                let frame_idx = self.gif_next_idx;
                self.gif_next_idx += 1;
                let path = format!("{gif_dir}/frame_{frame_idx:02}.raw");
                let inflight = Arc::clone(&self.gif_inflight);
                let done_counter = Arc::clone(&self.gif_frames_done);
                let wake_ctx = ctx.clone();
                ctx.request_screenshot(move |img| {
                    write_raw_color_image(&path, &img);
                    done_counter.fetch_add(1, Ordering::SeqCst);
                    inflight.store(false, Ordering::SeqCst);
                    wake_ctx.request_repaint();
                });
                self.demo_time_secs += 0.14;
                if matches!(self.theme, ThemeKind::Cat) && (10..=20).contains(&frame_idx) {
                    self.demo_interaction_pulse = 1.0 - (frame_idx - 10) as f32 / 11.0;
                } else {
                    self.demo_interaction_pulse = 0.0;
                }
            }
            ctx.request_repaint();
        } else if self.demo_mode
            && !self.screenshot_requested
            && let Ok(raw_path) = std::env::var("VIGIL_SHOT_RAW")
        {
            if ctx.cumulative_pass_nr() >= 4 {
                self.screenshot_requested = true;
                let close_ctx = ctx.clone();
                ctx.request_screenshot(move |img| {
                    write_raw_color_image(&raw_path, &img);
                    close_ctx.send_viewport_cmd(ViewportCommand::Close);
                });
            }
            ctx.request_repaint();
        } else {
            let delay = if self.prev_theme.is_some() || self.toast.is_some() {
                24
            } else {
                45
            };
            ctx.request_repaint_after(Duration::from_millis(delay));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if !self.demo_mode {
            let _ = self.journal.save();
            LiveStatusSnapshot::clear_inactive();
        }
    }
}

fn scene_aspect_fill_uv(viewport: Rect) -> Rect {
    let scene_aspect = SCENE_W as f32 / SCENE_H as f32;
    let view_aspect = viewport.width() / viewport.height().max(1.0);
    if view_aspect > scene_aspect {
        let crop_h = scene_aspect / view_aspect;
        let y0 = (1.0 - crop_h) * 0.5;
        Rect::from_min_max(pos2(0.0, y0), pos2(1.0, y0 + crop_h))
    } else {
        let crop_w = view_aspect / scene_aspect;
        let x0 = (1.0 - crop_w) * 0.5;
        Rect::from_min_max(pos2(x0, 0.0), pos2(x0 + crop_w, 1.0))
    }
}

fn demo_laps_four() -> Vec<LapRecord> {
    vec![
        LapRecord {
            index: 1,
            split_secs: 512.4,
            cumulative_secs: 512.4,
            label: "Tur 01".into(),
        },
        LapRecord {
            index: 2,
            split_secs: 648.1,
            cumulative_secs: 1160.5,
            label: "Tur 02".into(),
        },
        LapRecord {
            index: 3,
            split_secs: 589.2,
            cumulative_secs: 1749.7,
            label: "Tur 03".into(),
        },
        LapRecord {
            index: 4,
            split_secs: 540.3,
            cumulative_secs: 2290.0,
            label: "Tur 04".into(),
        },
    ]
}

fn write_raw_color_image(path: &str, img: &egui::ColorImage) {
    let [w, h] = img.resolution();
    let mut buf = Vec::with_capacity(8 + w * h * 4);
    buf.extend_from_slice(&(w as u32).to_le_bytes());
    buf.extend_from_slice(&(h as u32).to_le_bytes());
    for px in img.pixels() {
        buf.extend_from_slice(&px.to_array());
    }
    let _ = std::fs::write(path, buf);
}

fn text_nav_button(ui: &mut egui::Ui, label: &str, active: bool, p: Palette) -> egui::Response {
    let font = FontId::proportional(11.8);
    let col = if active { p.accent_sweep } else { p.text_secondary };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, col);
    let desired = galley.size() + vec2(10.0, 6.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(2),
            Color32::from_white_alpha(18),
        );
    }
    if active {
        ui.painter().line_segment(
            [
                pos2(rect.left() + 5.0, rect.bottom() - 1.0),
                pos2(rect.right() - 5.0, rect.bottom() - 1.0),
            ],
            Stroke::new(2.0, p.accent_sweep),
        );
    }
    ui.painter().galley(
        pos2(rect.left() + 5.0, rect.center().y - galley.size().y * 0.5),
        galley,
        col,
    );
    resp
}

fn quiet_action(ui: &mut egui::Ui, label: &str, p: Palette) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .font(FontId::proportional(12.2))
            .color(p.text_primary),
    )
    .fill(p.panel.gamma_multiply(0.76))
    .stroke(Stroke::new(1.0, p.hairline))
    .corner_radius(CornerRadius::same(2))
    .min_size(vec2(0.0, 30.0));
    ui.add(btn)
}

fn compact_quiet_action(ui: &mut egui::Ui, label: &str, p: Palette) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .font(FontId::proportional(11.0))
            .color(p.text_primary),
    )
    .fill(p.panel.gamma_multiply(0.76))
    .stroke(Stroke::new(1.0, p.hairline))
    .corner_radius(CornerRadius::same(2))
    .min_size(vec2(0.0, 24.0));
    ui.add(btn)
}

fn subject_chip_button(
    ui: &mut egui::Ui,
    name: &str,
    dot_color: Color32,
    selected: bool,
    p: Palette,
) -> egui::Response {
    let font = FontId::proportional(11.0);
    let col = if selected { p.text_primary } else { p.text_secondary };
    let galley = ui.painter().layout_no_wrap(name.to_string(), font, col);
    let pad_x = 6.0;
    let dot_sz = 5.0;
    let dot_gap = 5.0;
    let desired = vec2(pad_x * 2.0 + dot_sz + dot_gap + galley.size().x, 20.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let fill = if selected {
        blend(p.elevated, dot_color, 0.22)
    } else if resp.hovered() {
        blend(p.elevated, dot_color, 0.12)
    } else {
        p.elevated.gamma_multiply(0.7)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(2), fill);
    if selected {
        painter.rect_stroke(
            rect,
            CornerRadius::same(2),
            Stroke::new(1.0, dot_color),
            StrokeKind::Inside,
        );
    }
    let dot_center = pos2(rect.left() + pad_x + dot_sz * 0.5, rect.center().y);
    painter.rect_filled(
        Rect::from_center_size(dot_center, vec2(dot_sz, dot_sz)),
        CornerRadius::ZERO,
        dot_color,
    );
    painter.galley(
        pos2(
            dot_center.x + dot_sz * 0.5 + dot_gap,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        p.text_primary,
    );
    resp
}

fn draw_flat_bar(ui: &mut egui::Ui, frac: f32, fill: Color32, track: Color32, h: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, track);
    let f = frac.clamp(0.0, 1.0);
    if f > 0.0 {
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min, vec2(rect.width() * f, h)),
            CornerRadius::ZERO,
            fill,
        );
    }
}

fn hairline_spacer(ui: &mut egui::Ui, p: Palette, gap: f32) {
    ui.add_space(gap * 0.5);
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().line_segment(
        [line.left_center(), line.right_center()],
        Stroke::new(1.0, p.hairline.gamma_multiply(0.8)),
    );
    ui.add_space(gap * 0.5);
}

fn build_app_icon() -> egui::IconData {
    const ART: [&str; 16] = [
        "................",
        ".......Y........",
        "......YYO.......",
        ".....OYYY.......",
        "....OOYWYO...S..",
        "....OYYWYO......",
        "...ROYWWWOR.....",
        "...ROYYYYOR.....",
        "...ROOWWOOR.....",
        "..RROOYYOORR....",
        "...RRROORRR.....",
        "..BBBBRRBBBB....",
        ".BBbBBRRBBbBB...",
        "..B..GGGG..B....",
        "....GGggGG......",
        "................",
    ];
    let scale = 4usize;
    let size = (16 * scale) as u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for (py, row) in ART.iter().enumerate() {
        for (px, ch) in row.bytes().enumerate() {
            let col = match ch {
                b'W' => [0xFF, 0xF7, 0xC2, 0xFF],
                b'Y' => [0xF7, 0xCE, 0x52, 0xFF],
                b'O' => [0xF0, 0x9B, 0x36, 0xFF],
                b'R' => [0xB5, 0x3B, 0x1B, 0xFF],
                b'S' => [0xFF, 0xE6, 0x80, 0xFF],
                b'B' => [0x5A, 0x33, 0x20, 0xFF],
                b'b' => [0x36, 0x1E, 0x13, 0xFF],
                b'G' => [0x4E, 0x48, 0x57, 0xFF],
                b'g' => [0x2D, 0x2A, 0x36, 0xFF],
                _ => [0x12, 0x11, 0x14, 0xFF],
            };
            for dy in 0..scale {
                for dx in 0..scale {
                    let idx = ((py * scale + dy) * size as usize + (px * scale + dx)) * 4;
                    rgba[idx..idx + 4].copy_from_slice(&col);
                }
            }
        }
    }
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

pub fn run_gui_with_demo(demo: Option<DemoShot>, lang_override: Option<Lang>) -> eframe::Result<()> {
    let initial_size = match demo {
        Some(DemoShot::Zen) => [640.0, 360.0],
        _ => [1280.0, 720.0],
    };
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("VIGIL")
            .with_inner_size(initial_size)
            .with_min_inner_size([640.0, 360.0])
            .with_icon(Arc::new(build_app_icon())),
        ..Default::default()
    };
    eframe::run_native(
        "VIGIL",
        native_options,
        Box::new(move |cc| Ok(Box::new(VigilApp::new(cc, demo, lang_override)))),
    )
}
