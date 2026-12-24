use crate::audio::{AudioEngine, Soundscape};
use crate::engine::{
    ChronometerEngine, DEEP_FLOW_THRESHOLD_SECS, EngineEvent, LapRecord, Phase, StudyMode,
    flow_multiplier, format_clock_tenths, format_clock_whole, format_duration_human_tr,
    lap_pace_deltas,
};
use crate::journal::{
    Journal, LiveStatusSnapshot, StudySession, notify_desktop, weekday_short_tr,
};
use crate::pixel_scene::{SCENE_H, SCENE_W, SceneBank, SceneState};
use crate::theme::{Palette, ThemeKind, blend, hex, install_fonts};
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

const GIF_FRAME_COUNT: usize = 20;

/// Deterministic screenshot / GIF presets enabled via `--demo-shot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum DemoShot {
    Knight,
    Cat,
    Cyberpunk,
    Station,
    Library,
    Drawer,
    Zen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DrawerTab {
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

pub struct KadranApp {
    engine: ChronometerEngine,
    audio: AudioEngine,
    journal: Journal,
    theme: ThemeKind,
    selected_subject_idx: usize,
    note_input: String,
    new_subject_input: String,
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
    scene_bank: SceneBank,
    scene_tex: Option<TextureHandle>,
    demo_mode: bool,
    demo_time_secs: f64,
    demo_is_break: bool,
    screenshot_requested: bool,
    gif_frames_done: Arc<AtomicUsize>,
    gif_inflight: Arc<AtomicBool>,
    gif_next_idx: usize,
}

impl KadranApp {
    pub fn new(cc: &eframe::CreationContext<'_>, demo: Option<DemoShot>) -> Self {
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
        ) = match demo {
            None => (
                ThemeKind::Knight,
                ChronometerEngine::default(),
                AudioEngine::new(),
                Journal::load(),
                0,
                String::new(),
                false,
                DrawerTab::Laps,
                false,
                false,
            ),
            Some(DemoShot::Knight) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 5.0 });
                eng.seed_demo_state(2322.6, demo_laps_four(), vec![914.2]);
                let aud = AudioEngine::new_silent();
                aud.set_mode(Soundscape::Campfire);
                aud.set_volume(0.55);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Knight,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    0,
                    "Türev Fasikülü: Test 4".into(),
                    false,
                    DrawerTab::Laps,
                    false,
                    true,
                )
            }
            Some(DemoShot::Cat) => {
                let mut eng = ChronometerEngine::new(StudyMode::Pomodoro {
                    work_mins: 50,
                    short_break_mins: 10,
                    long_break_mins: 25,
                });
                eng.seed_demo_state(1124.4, vec![], vec![]);
                let aud = AudioEngine::new_silent();
                aud.set_mode(Soundscape::PinkRain);
                aud.set_volume(0.48);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Cat,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    3,
                    "Temiz Kod Bölüm 4 Notları".into(),
                    false,
                    DrawerTab::Laps,
                    false,
                    true,
                )
            }
            Some(DemoShot::Cyberpunk) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 4.0 });
                eng.seed_demo_state(2658.2, demo_laps_four(), vec![]);
                let aud = AudioEngine::new_silent();
                aud.set_mode(Soundscape::GammaBinaural);
                aud.set_volume(0.45);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Cyberpunk,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    1,
                    "Rust Async ve Bellek Güvenliği".into(),
                    false,
                    DrawerTab::Laps,
                    false,
                    true,
                )
            }
            Some(DemoShot::Station) => {
                let mut eng = ChronometerEngine::new(StudyMode::Chronometer);
                eng.seed_demo_state(1645.3, demo_laps_four(), vec![]);
                let aud = AudioEngine::new_silent();
                aud.set_mode(Soundscape::BrownDeep);
                aud.set_volume(0.42);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Station,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    2,
                    "Elektromanyetizma Özeti".into(),
                    false,
                    DrawerTab::Laps,
                    false,
                    true,
                )
            }
            Some(DemoShot::Library) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 5.0 });
                eng.seed_demo_state(1934.7, vec![], vec![]);
                let aud = AudioEngine::new_silent();
                aud.set_mode(Soundscape::MechanicalEscapement);
                aud.set_volume(0.40);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Library,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    4,
                    "Lineer Cebir: Özdeğer Soruları".into(),
                    false,
                    DrawerTab::Laps,
                    false,
                    true,
                )
            }
            Some(DemoShot::Drawer) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 5.0 });
                eng.seed_demo_state(2322.6, demo_laps_four(), vec![914.2]);
                let aud = AudioEngine::new_silent();
                aud.set_mode(Soundscape::Campfire);
                aud.set_volume(0.55);
                aud.seed_demo_waveform();
                (
                    ThemeKind::Knight,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    0,
                    "Türev Fasikülü: Test 4".into(),
                    true,
                    DrawerTab::Analytics,
                    false,
                    true,
                )
            }
            Some(DemoShot::Zen) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 5.0 });
                eng.seed_demo_state(2485.4, vec![], vec![]);
                let aud = AudioEngine::new_silent();
                aud.set_mode(Soundscape::Campfire);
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
                    DrawerTab::Laps,
                    true,
                    true,
                )
            }
        };

        theme.palette().apply(&cc.egui_ctx);
        let app = Self {
            engine,
            audio,
            journal,
            theme,
            selected_subject_idx,
            note_input,
            new_subject_input: String::new(),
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
            scene_bank: SceneBank::new(),
            scene_tex: None,
            demo_mode,
            demo_time_secs: 2.35,
            demo_is_break: false,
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

    fn active_subject_info(&self) -> (String, String, Color32) {
        let subj = self
            .journal
            .subjects()
            .get(self.selected_subject_idx)
            .or_else(|| self.journal.subjects().first());
        match subj {
            Some(s) => (s.id.clone(), s.name.clone(), hex(&s.color_hex)),
            None => (
                "genel".into(),
                "Genel Çalışma".into(),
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

    fn select_theme(&mut self, theme: ThemeKind, ctx: &egui::Context) {
        if self.theme == theme {
            return;
        }
        self.theme = theme;
        self.theme.palette().apply(ctx);
        // Gently align ambient audio only when user already has an ambient mode running.
        if self.audio.mode() != Soundscape::Off {
            let suggested = match theme {
                ThemeKind::Knight => Soundscape::Campfire,
                ThemeKind::Cat => Soundscape::PinkRain,
                ThemeKind::Cyberpunk => Soundscape::GammaBinaural,
                ThemeKind::Station => Soundscape::BrownDeep,
                ThemeKind::Library => Soundscape::MechanicalEscapement,
            };
            self.audio.set_mode(suggested);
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
        self.show_toast(
            format!(
                "Kaydedildi: {} ({}, %{})",
                subject_name,
                format_duration_human_tr(summary.duration_secs),
                summary.purity_percent
            ),
            self.theme.palette().rattrapante,
            now,
        );
    }

    fn push_live_status(&self, now: Instant) {
        let (_, subject_name, _) = self.active_subject_info();
        let display_secs = self.engine.display_secs(now).ceil() as u64;
        let snap = LiveStatusSnapshot {
            active: true,
            running: self.engine.is_running(),
            phase: self.engine.phase().label_tr().to_string(),
            mode: self.engine.mode().short_label(),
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
        self.audio.play_pusher_click();
        self.push_live_status(now);
        self.last_live_push = now;
    }

    fn trigger_lap(&mut self, now: Instant) {
        if let Some(lap) = self.engine.record_lap(now, None) {
            self.audio.play_lap_split();
            self.drawer_tab = DrawerTab::Laps;
            self.show_toast(
                format!("Tur {:02}: {}", lap.index, format_clock_tenths(lap.split_secs)),
                self.theme.palette().rattrapante,
                now,
            );
        } else {
            self.show_toast(
                "Tur bölmek için kronometreyi başlatın.",
                self.theme.palette().text_secondary,
                now,
            );
        }
    }

    fn trigger_break(&mut self, now: Instant) {
        if self.engine.phase().is_break() {
            self.engine.skip_break(now);
            self.audio.play_pusher_click();
            self.show_toast("Odağa dönüldü.", self.theme.palette().accent_sweep, now);
            self.push_live_status(now);
            self.last_live_push = now;
            return;
        }
        if let Some(summary) = self.engine.start_earned_break(now) {
            let earned = summary.earned_break_secs;
            self.save_completed_summary(summary, now);
            self.audio.play_singing_bowl_chime();
            notify_desktop(
                "Mola Başladı",
                &format!("Kazanılan mola: {}", format_duration_human_tr(earned)),
            );
            self.push_live_status(now);
            self.last_live_push = now;
        } else {
            self.show_toast(
                "Mola kazanmak için en az 1 dk çalışın.",
                self.theme.palette().text_secondary,
                now,
            );
        }
    }

    fn trigger_distraction(&mut self, now: Instant) {
        let count = self.engine.mark_distraction(now);
        self.distraction_gust_at = Some(now);
        self.audio.play_pusher_click();
        self.show_toast(
            format!(
                "Dikkat dağıldı #{count} (Saflık %{})",
                self.engine.current_purity_percent(now)
            ),
            self.theme.palette().break_accent,
            now,
        );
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
                "Kaydetmek için en az 10 sn çalışın.",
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
                    self.show_toast(
                        "Derin Akış aktif: 1.25× mola çarpanı.",
                        self.theme.palette().deep_flow,
                        now,
                    );
                    notify_desktop(
                        "Derin Akış",
                        "35 dakikayı aştınız. Artık 1.25× mola kazanıyorsunuz.",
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
                            let title = if is_long { "Uzun Mola" } else { "Mola Hazır" };
                            notify_desktop(
                                title,
                                &format!(
                                    "Süre: {}",
                                    format_duration_human_tr(duration_secs.round() as u64)
                                ),
                            );
                        }
                        Phase::Focus => {
                            self.show_toast(
                                "Mola bitti, yeni bloğa hazır.",
                                self.theme.palette().accent_sweep,
                                now,
                            );
                            notify_desktop("Mola Bitti", "Yeni odak bloğuna başlayabilirsiniz.");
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
            self.select_theme(self.theme.next(), ctx);
        }
        if cycle_sound {
            let next = self.audio.mode().next();
            self.audio.set_mode(next);
            self.show_toast(
                format!("Ses: {}", next.label_tr()),
                self.theme.palette().accent_sweep,
                now,
            );
        }
        if let Some(idx) = subject_key
            && idx < self.journal.subjects().len()
        {
            self.selected_subject_idx = idx;
            let name = self.journal.subjects()[idx].name.clone();
            self.show_toast(format!("Ders: {name}"), self.active_subject_info().2, now);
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
        let img = self.scene_bank.render(SceneState {
            time_secs: anim_time,
            running: self.engine.is_running(),
            deep_flow: self.engine.deep_flow_active(now),
            is_break: self.demo_is_break || self.engine.phase().is_break(),
            distraction_gust: gust,
            theme: self.theme,
        });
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
        let scene_aspect = SCENE_W as f32 / SCENE_H as f32;
        let view_aspect = viewport.width() / viewport.height().max(1.0);
        let uv = if view_aspect > scene_aspect {
            let crop_h = scene_aspect / view_aspect;
            let y0 = (1.0 - crop_h) * 0.5;
            Rect::from_min_max(pos2(0.0, y0), pos2(1.0, y0 + crop_h))
        } else {
            let crop_w = view_aspect / scene_aspect;
            let x0 = (1.0 - crop_w) * 0.5;
            Rect::from_min_max(pos2(x0, 0.0), pos2(x0 + crop_w, 1.0))
        };
        painter.image(tex.id(), viewport, uv, Color32::WHITE);
    }

    fn draw_top_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette, now: Instant) {
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.label(
                RichText::new("KADRAN")
                    .font(FontId::monospace(14.0))
                    .color(p.text_primary),
            );
            ui.add_space(14.0);

            if !self.zen_mode {
                for theme in ThemeKind::ALL {
                    let sel = self.theme == theme;
                    if text_nav_button(ui, theme.label_tr(), sel, p).clicked() {
                        self.select_theme(theme, ctx);
                    }
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(4.0);
                if text_nav_button(ui, "?", self.show_help, p)
                    .on_hover_text("Kısayollar (F1)")
                    .clicked()
                {
                    self.show_help = !self.show_help;
                }
                if text_nav_button(ui, if self.zen_mode { "Genişlet" } else { "Zen" }, self.zen_mode, p)
                    .on_hover_text("Kompakt mod (Z)")
                    .clicked()
                {
                    self.toggle_zen(ctx);
                }
                if text_nav_button(ui, if self.always_on_top { "Sabit" } else { "Sabitle" }, self.always_on_top, p)
                    .on_hover_text("Her zaman üstte tut (P)")
                    .clicked()
                {
                    self.toggle_always_on_top(ctx);
                }
                if !self.zen_mode {
                    if text_nav_button(ui, "Günlük", self.drawer_open, p)
                        .on_hover_text("Ders, tur, analiz ve ses paneli (Tab)")
                        .clicked()
                    {
                        self.drawer_open = !self.drawer_open;
                    }
                    ui.add_space(10.0);

                    // Inline mode selector (compact, right-to-left order)
                    let modes: [(StudyMode, &str); 3] = [
                        (
                            StudyMode::Pomodoro {
                                work_mins: 50,
                                short_break_mins: 10,
                                long_break_mins: 25,
                            },
                            "Pomo",
                        ),
                        (StudyMode::Chronometer, "Krono"),
                        (StudyMode::Flowmodoro { ratio: 5.0 }, "Akış"),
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
    ) {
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
                // Status line directly above clock (subject dot + active metric)
                let purity = self.engine.current_purity_percent(now);
                let status = match (self.engine.phase(), self.engine.mode()) {
                    (Phase::Break { is_long: true, .. }, _) => {
                        format!("{subject_name}  /  Uzun mola")
                    }
                    (Phase::Break { is_long: false, .. }, _) => {
                        format!("{subject_name}  /  Mola")
                    }
                    (Phase::Focus, StudyMode::Flowmodoro { .. }) => {
                        let earned = self.engine.current_earned_break_secs(now).round() as u64;
                        if deep {
                            format!(
                                "{subject_name}  /  Derin Akış {:.2}×  /  Mola +{}  /  Saflık %{}",
                                flow_multiplier(elapsed),
                                format_clock_whole(earned),
                                purity
                            )
                        } else {
                            let rem = (DEEP_FLOW_THRESHOLD_SECS - elapsed).max(0.0).ceil() as u64;
                            format!(
                                "{subject_name}  /  Mola +{}  /  Saflık %{}  /  1.25× için {}",
                                format_clock_whole(earned),
                                purity,
                                format_clock_whole(rem)
                            )
                        }
                    }
                    (Phase::Focus, StudyMode::Chronometer) => {
                        format!(
                            "{subject_name}  /  {} tur  /  Saflık %{}",
                            self.engine.laps().len(),
                            purity
                        )
                    }
                    (Phase::Focus, StudyMode::Pomodoro { .. }) => {
                        format!(
                            "{subject_name}  /  Döngü {}/4  /  Saflık %{}",
                            (self.engine.completed_cycles_in_set() % 4) + 1,
                            purity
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
                        Color32::from_black_alpha(190),
                    );
                    ui.painter().text(
                        st_r.left_center(),
                        Align2::LEFT_CENTER,
                        &status,
                        st_font,
                        st_col,
                    );
                });

                // Large pixel clock with crisp 2px shadow directly over scene scrim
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
                    Color32::from_black_alpha(175),
                );
                ui.painter().text(
                    c_rect.left_center(),
                    Align2::LEFT_CENTER,
                    &clock_text,
                    font,
                    clock_color,
                );

                // Minimal underline progress rule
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

                // Controls row: ONE solid deliberate accent CTA + flat quiet secondary actions
                ui.horizontal(|ui| {
                    let primary_label = if self.engine.is_running() {
                        "Duraklat"
                    } else {
                        "Başlat"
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
                        .on_hover_text("Başlat / Duraklat (Boşluk)")
                        .clicked()
                    {
                        self.toggle_start_pause(now);
                    }

                    ui.add_space(6.0);

                    if self.engine.phase().is_break() {
                        if quiet_action(ui, "Odağa Dön", p)
                            .on_hover_text("Molayı bitir (B)")
                            .clicked()
                        {
                            self.trigger_break(now);
                        }
                    } else if self.engine.mode().is_flowmodoro() {
                        let earned = self.engine.current_earned_break_secs(now).round() as u64;
                        let lbl = if earned >= 12 {
                            format!("Mola +{}", format_clock_whole(earned))
                        } else {
                            "Mola".into()
                        };
                        if quiet_action(ui, &lbl, p)
                            .on_hover_text("Kazanılan molaya geç (B)")
                            .clicked()
                        {
                            self.trigger_break(now);
                        }
                    }

                    if !self.zen_mode && !self.engine.phase().is_break() {
                        if quiet_action(ui, "Tur", p)
                            .on_hover_text("Tur böl (L)")
                            .clicked()
                        {
                            self.trigger_lap(now);
                        }
                        let d_count = self.engine.distraction_count();
                        let d_lbl = if d_count > 0 {
                            format!("Dağıldı ({d_count})")
                        } else {
                            "Dağıldı".into()
                        };
                        if quiet_action(ui, &d_lbl, p)
                            .on_hover_text("Dikkat dağıldı (D)")
                            .clicked()
                        {
                            self.trigger_distraction(now);
                        }
                    }

                    if quiet_action(ui, "Kaydet", p)
                        .on_hover_text("Bitir ve kaydet (S)")
                        .clicked()
                    {
                        self.trigger_finish_save(now);
                    }
                    if !self.zen_mode
                        && quiet_action(ui, "Sıfırla", p)
                            .on_hover_text("Sıfırla (R)")
                            .clicked()
                    {
                        self.trigger_reset(now);
                    }

                    if !self.zen_mode && !self.drawer_open {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let mode_lbl = self.audio.mode().label_tr();
                            let s_lbl = if self.audio.is_muted() {
                                "Ses: Kapalı".to_string()
                            } else {
                                format!("Ses: {mode_lbl}")
                            };
                            if quiet_action(ui, &s_lbl, p)
                                .on_hover_text("Ortam sesini değiştir (M)")
                                .clicked()
                            {
                                let next = self.audio.mode().next();
                                self.audio.set_mode(next);
                                self.audio.play_pusher_click();
                            }

                            ui.add_space(10.0);
                            ui.add_sized(
                                [230.0, 26.0],
                                TextEdit::singleline(&mut self.note_input)
                                    .frame(Frame::new().fill(Color32::TRANSPARENT))
                                    .hint_text("Görev notu ekle...")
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
    }

    fn draw_drawer(&mut self, ui: &mut egui::Ui, drawer_rect: Rect, p: Palette, now: Instant) {
        let painter = ui.painter();
        painter.rect_filled(drawer_rect, CornerRadius::ZERO, p.panel.gamma_multiply(0.95));
        painter.line_segment(
            [drawer_rect.left_top(), drawer_rect.left_bottom()],
            Stroke::new(1.0, p.hairline),
        );

        let inner = drawer_rect.shrink2(vec2(18.0, 14.0));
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

        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            // Drawer header
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Sv.{}  {}", rank.level, rank.title_tr))
                        .font(FontId::proportional(14.0))
                        .color(p.deep_flow),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if text_nav_button(ui, "Kapat", false, p).clicked() {
                        self.drawer_open = false;
                    }
                });
            });
            ui.add_space(4.0);
            let total_h = (self.journal.total_focus_secs() + live_focus) / 3600;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Seri: {streak} gün"))
                        .font(FontId::proportional(11.5))
                        .color(p.text_secondary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{total_h}s / {}s XP", rank.next_level_hours))
                            .font(FontId::monospace(9.5))
                            .color(p.text_muted),
                    );
                });
            });
            ui.add_space(4.0);
            draw_flat_bar(ui, rank.xp_progress, p.deep_flow, p.elevated, 4.0);

            hairline_spacer(ui, p, 12.0);

            // Daily Goal
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Bugün: {} / {}",
                        format_duration_human_tr(today_total),
                        format_duration_human_tr(goal_secs)
                    ))
                    .font(FontId::proportional(12.5))
                    .color(p.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("+").on_hover_text("Hedef +30 dk").clicked() {
                        let cur = self.journal.daily_goal_mins();
                        self.journal.set_daily_goal_mins(cur + 30);
                        let _ = self.journal.save();
                    }
                    if ui.small_button("−").on_hover_text("Hedef −30 dk").clicked() {
                        let cur = self.journal.daily_goal_mins();
                        self.journal.set_daily_goal_mins(cur.saturating_sub(30));
                        let _ = self.journal.save();
                    }
                });
            });
            ui.add_space(5.0);
            let goal_pct = (today_total as f32 / goal_secs.max(1) as f32).clamp(0.0, 1.0);
            draw_flat_bar(
                ui,
                goal_pct,
                if goal_pct >= 1.0 { p.rattrapante } else { p.accent_sweep },
                p.elevated,
                6.0,
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!("Haftalık ort. saflık: %{avg_purity}"))
                    .font(FontId::proportional(11.0))
                    .color(p.text_muted),
            );

            hairline_spacer(ui, p, 12.0);

            // Subjects (flat typographic list, no card walls)
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Dersler")
                        .font(FontId::proportional(12.5))
                        .color(p.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if text_nav_button(
                        ui,
                        if self.adding_subject { "Vazgeç" } else { "+ Ekle" },
                        false,
                        p,
                    )
                    .clicked()
                    {
                        self.adding_subject = !self.adding_subject;
                    }
                });
            });
            ui.add_space(6.0);
            let subjects = self.journal.subjects().to_vec();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for (idx, subj) in subjects.iter().enumerate() {
                    let sel = idx == self.selected_subject_idx;
                    let dot_c = hex(&subj.color_hex);
                    if subject_chip_button(ui, &subj.name, dot_c, sel, p)
                        .on_hover_text(format!("Kısayol: {}", idx + 1))
                        .clicked()
                    {
                        self.selected_subject_idx = idx;
                        self.push_live_status(now);
                    }
                }
            });
            if self.adding_subject {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let resp = ui.add_sized(
                        [ui.available_width() - 60.0, 24.0],
                        TextEdit::singleline(&mut self.new_subject_input)
                            .hint_text("Yeni ders adı"),
                    );
                    let submitted = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    if (ui.small_button("Ekle").clicked() || submitted)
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

            hairline_spacer(ui, p, 12.0);

            // Tabs
            ui.horizontal(|ui| {
                for (tab, label) in [
                    (DrawerTab::Laps, "Turlar"),
                    (DrawerTab::Analytics, "12 Hafta"),
                    (DrawerTab::History, "Oturumlar"),
                ] {
                    if text_nav_button(ui, label, self.drawer_tab == tab, p).clicked() {
                        self.drawer_tab = tab;
                    }
                }
            });
            ui.add_space(8.0);

            let tab_h = (ui.available_height() - 102.0).clamp(160.0, 270.0);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), tab_h),
                Layout::top_down(Align::LEFT),
                |ui| match self.drawer_tab {
                    DrawerTab::Laps => self.draw_laps_tab(ui, p),
                    DrawerTab::Analytics => self.draw_analytics_tab(ui, p, now),
                    DrawerTab::History => self.draw_history_tab(ui, p),
                },
            );

            hairline_spacer(ui, p, 8.0);

            // Acoustic DSP strip anchored at drawer footer
            let current_mode = self.audio.mode();
            let mut vol = self.audio.volume();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Ortam Sesi")
                        .font(FontId::proportional(11.5))
                        .color(p.text_secondary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_sized([92.0, 14.0], egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false))
                        .changed()
                    {
                        self.audio.set_volume(vol);
                    }
                    if text_nav_button(
                        ui,
                        if self.audio.is_muted() { "Aç" } else { "Kapat" },
                        self.audio.is_muted(),
                        p,
                    )
                    .clicked()
                    {
                        self.audio.toggle_mute();
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 4.0);
                for mode in Soundscape::ALL {
                    let sel = current_mode == mode;
                    if text_nav_button(ui, mode.label_tr(), sel, p).clicked() {
                        self.audio.set_mode(mode);
                        self.audio.play_pusher_click();
                    }
                }
            });
            ui.add_space(6.0);
            let (srect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
            let sp = ui.painter();
            sp.rect_filled(srect, CornerRadius::ZERO, p.scope_bg);
            let mid_y = srect.center().y;
            let samples = self.audio.snapshot_scope();
            let line_col = if current_mode == Soundscape::Off || self.audio.is_muted() {
                p.text_muted.gamma_multiply(0.4)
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
        });
    }

    fn draw_laps_tab(&self, ui: &mut egui::Ui, p: Palette) {
        let laps = self.engine.laps();
        if laps.is_empty() {
            ui.add_space(20.0);
            ui.label(
                RichText::new("Henüz tur bölünmedi. Çalışırken L tuşuna veya Tur düğmesine basın.")
                    .font(FontId::proportional(12.0))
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
            .clamp(9.0, 12.0);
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
                    weekday_short_tr(date.weekday()),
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
                    format_duration_human_tr(*secs)
                ));
            }
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(hovered_info.unwrap_or_else(|| "Kutu üzerine gelin".into()))
                .font(FontId::proportional(11.0))
                .color(p.text_muted),
        );

        ui.add_space(6.0);
        let breakdown = self.journal.subject_breakdown(Some(30), today);
        if !breakdown.is_empty() {
            let (sbar, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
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
            ui.add_space(4.0);
            for st in breakdown.iter().take(3) {
                ui.horizontal(|ui| {
                    let (d, _) = ui.allocate_exact_size(vec2(8.0, 14.0), Sense::hover());
                    ui.painter().rect_filled(
                        Rect::from_center_size(d.center(), vec2(6.0, 6.0)),
                        CornerRadius::ZERO,
                        hex(&st.color_hex),
                    );
                    ui.label(
                        RichText::new(&st.name)
                            .font(FontId::proportional(11.5))
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} (%{})",
                                format_duration_human_tr(st.total_secs),
                                (st.share * 100.0).round() as u32
                            ))
                            .font(FontId::proportional(11.0))
                            .color(p.text_secondary),
                        );
                    });
                });
            }
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if quiet_action(ui, "MD Kopyala", p).clicked() {
                let md = self.journal.render_markdown_report(today);
                ui.ctx().copy_text(md);
                self.show_toast("Markdown raporu kopyalandı.", p.rattrapante, now);
            }
            if quiet_action(ui, "CSV Kaydet", p).clicked() {
                let csv = self.journal.render_csv();
                let out_path = self
                    .journal
                    .path()
                    .with_file_name(format!("kadran-rapor-{today}.csv"));
                match std::fs::write(&out_path, csv) {
                    Ok(()) => self.show_toast(
                        format!("Kaydedildi: {}", out_path.display()),
                        p.rattrapante,
                        now,
                    ),
                    Err(e) => self.show_toast(format!("Hata: {e}"), p.break_accent, now),
                }
            }
        });
    }

    fn draw_history_tab(&self, ui: &mut egui::Ui, p: Palette) {
        let sessions = self.journal.sessions();
        if sessions.is_empty() {
            ui.add_space(20.0);
            ui.label(
                RichText::new("Henüz oturum yok. Kaydedilen çalışmalar burada görünür.")
                    .font(FontId::proportional(12.0))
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
                            .font(FontId::proportional(12.0))
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format_duration_human_tr(s.duration_secs))
                                .font(FontId::proportional(11.5))
                                .color(p.text_secondary),
                        );
                    });
                });
                ui.label(
                    RichText::new(format!(
                        "{} / {} / Saflık %{}",
                        s.finished_at.format("%d.%m %H:%M"),
                        s.mode_label,
                        s.purity_percent
                    ))
                    .font(FontId::proportional(10.5))
                    .color(p.text_muted),
                );
                ui.add_space(6.0);
            }
        });
    }

    fn draw_help_window(&mut self, ctx: &egui::Context, p: Palette) {
        let mut open = self.show_help;
        egui::Window::new("Kısayollar")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                for (k, desc) in [
                    ("Boşluk", "Başlat / Duraklat"),
                    ("Tab", "Günlük panelini aç veya kapat"),
                    ("G", "Dünya değiştir (5 tema)"),
                    ("L", "Tur böl"),
                    ("B", "Kazanılan molaya geç veya odağa dön"),
                    ("D", "Dikkat dağıldı işaretle"),
                    ("S / Enter", "Oturumu kaydet"),
                    ("R", "Sıfırla"),
                    ("M", "Ortam sesini değiştir"),
                    ("1-9", "Ders seçimi"),
                    ("Z", "Zen kompakt mod (640×360)"),
                    ("P", "Her zaman üstte tut"),
                ] {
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

impl eframe::App for KadranApp {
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

                // Calm lower-third anchor shrinks slightly when right drawer is open
                let anchor_right = if self.drawer_open && !self.zen_mode {
                    (viewport.right() - 360.0).max(viewport.left() + 360.0)
                } else {
                    viewport.right()
                };
                let anchor_area = Rect::from_min_max(
                    pos2(viewport.left(), viewport.top() + 44.0),
                    pos2(anchor_right, viewport.bottom()),
                );
                self.draw_lower_anchor(ui, anchor_area, p, now);

                // On-demand right slide-over drawer
                if self.drawer_open && !self.zen_mode {
                    let drawer_rect = Rect::from_min_max(
                        pos2((viewport.right() - 360.0).max(viewport.left() + 320.0), viewport.top() + 44.0),
                        viewport.max,
                    );
                    self.draw_drawer(ui, drawer_rect, p, now);
                }
            });

        if self.show_help {
            self.draw_help_window(&ctx, p);
        }

        // Demo multi-frame GIF capture or single PNG capture
        if self.demo_mode
            && let Ok(gif_dir) = std::env::var("KADRAN_GIF_DIR")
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
            }
            ctx.request_repaint();
        } else if self.demo_mode
            && !self.screenshot_requested
            && let Ok(raw_path) = std::env::var("KADRAN_SHOT_RAW")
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
            let delay = if self.toast.is_some() { 33 } else { 55 };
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
    let font = FontId::proportional(12.2);
    let col = if active { p.accent_sweep } else { p.text_secondary };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, col);
    let desired = galley.size() + vec2(12.0, 6.0);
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
                pos2(rect.left() + 6.0, rect.bottom() - 1.0),
                pos2(rect.right() - 6.0, rect.bottom() - 1.0),
            ],
            Stroke::new(2.0, p.accent_sweep),
        );
    }
    ui.painter().galley(
        pos2(rect.left() + 6.0, rect.center().y - galley.size().y * 0.5),
        galley,
        col,
    );
    resp
}

fn quiet_action(ui: &mut egui::Ui, label: &str, p: Palette) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .font(FontId::proportional(12.5))
            .color(p.text_primary),
    )
    .fill(p.panel.gamma_multiply(0.72))
    .stroke(Stroke::new(1.0, p.hairline))
    .corner_radius(CornerRadius::same(2))
    .min_size(vec2(0.0, 32.0));
    ui.add(btn)
}

fn subject_chip_button(
    ui: &mut egui::Ui,
    name: &str,
    dot_color: Color32,
    selected: bool,
    p: Palette,
) -> egui::Response {
    let font = FontId::proportional(11.5);
    let col = if selected { p.text_primary } else { p.text_secondary };
    let galley = ui.painter().layout_no_wrap(name.to_string(), font, col);
    let pad_x = 7.0;
    let dot_sz = 6.0;
    let dot_gap = 6.0;
    let desired = vec2(pad_x * 2.0 + dot_sz + dot_gap + galley.size().x, 22.0);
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

pub fn run_gui_with_demo(demo: Option<DemoShot>) -> eframe::Result<()> {
    let initial_size = match demo {
        Some(DemoShot::Zen) => [640.0, 360.0],
        _ => [1280.0, 720.0],
    };
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("KADRAN")
            .with_inner_size(initial_size)
            .with_min_inner_size([640.0, 360.0])
            .with_icon(Arc::new(build_app_icon())),
        ..Default::default()
    };
    eframe::run_native(
        "KADRAN",
        native_options,
        Box::new(move |cc| Ok(Box::new(KadranApp::new(cc, demo)))),
    )
}
