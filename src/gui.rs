use crate::audio::{AudioEngine, Soundscape};
use crate::engine::{
    ChronometerEngine, DEEP_FLOW_THRESHOLD_SECS, EngineEvent, LapRecord, Phase, StudyMode,
    flow_multiplier, format_clock_tenths, format_clock_whole, format_duration_human_tr,
    lap_pace_deltas,
};
use crate::journal::{
    Journal, LiveStatusSnapshot, StudySession, notify_desktop, weekday_short_tr,
};
use crate::pixel_scene::{SCENE_H, SCENE_W, SceneState, render_scene};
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

const GIF_FRAME_COUNT: usize = 18;

/// Deterministic screenshot / GIF presets enabled via `--demo-shot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum DemoShot {
    GeceKampi,
    BuyuluOrman,
    ZenKamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RightTab {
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
    zen_mode: bool,
    always_on_top: bool,
    show_help: bool,
    right_tab: RightTab,
    toast: Option<Toast>,
    last_live_push: Instant,
    started_at: Instant,
    distraction_gust_at: Option<Instant>,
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
            zen_mode,
            right_tab,
            demo_mode,
            demo_is_break,
        ) = match demo {
            None => (
                ThemeKind::default(),
                ChronometerEngine::default(),
                AudioEngine::new(),
                Journal::load(),
                0,
                String::new(),
                false,
                RightTab::Laps,
                false,
                false,
            ),
            Some(DemoShot::GeceKampi) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 5.0 });
                let laps = vec![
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
                ];
                eng.seed_demo_state(2322.6, laps, vec![914.2]);
                let aud = AudioEngine::new_silent();
                aud.set_mode(Soundscape::Campfire);
                aud.set_volume(0.55);
                aud.seed_demo_waveform();
                (
                    ThemeKind::GeceKampi,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    0,
                    "Türev Fasikülü — Test 4".into(),
                    false,
                    RightTab::Laps,
                    true,
                    false,
                )
            }
            Some(DemoShot::BuyuluOrman) => {
                let mut eng = ChronometerEngine::new(StudyMode::Chronometer);
                let laps = vec![
                    LapRecord {
                        index: 1,
                        split_secs: 540.0,
                        cumulative_secs: 540.0,
                        label: "Tur 01".into(),
                    },
                    LapRecord {
                        index: 2,
                        split_secs: 625.3,
                        cumulative_secs: 1165.3,
                        label: "Tur 02".into(),
                    },
                    LapRecord {
                        index: 3,
                        split_secs: 456.7,
                        cumulative_secs: 1622.0,
                        label: "Tur 03".into(),
                    },
                ];
                eng.seed_demo_state(1645.3, laps, vec![]);
                let aud = AudioEngine::new_silent();
                aud.set_mode(Soundscape::GammaBinaural);
                aud.set_volume(0.45);
                aud.seed_demo_waveform();
                (
                    ThemeKind::BuyuluOrman,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    1,
                    "Rust Async & Lifetimes".into(),
                    false,
                    RightTab::Analytics,
                    true,
                    false,
                )
            }
            Some(DemoShot::ZenKamp) => {
                let mut eng = ChronometerEngine::new(StudyMode::Flowmodoro { ratio: 5.0 });
                eng.seed_demo_state(2485.4, vec![], vec![]);
                let aud = AudioEngine::new_silent();
                aud.set_mode(Soundscape::Campfire);
                aud.set_volume(0.50);
                aud.seed_demo_waveform();
                (
                    ThemeKind::GeceKampi,
                    eng,
                    aud,
                    Journal::build_demo_journal(today),
                    0,
                    "Lineer Cebir — Özdeğerler".into(),
                    true,
                    RightTab::Laps,
                    true,
                    false,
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
            zen_mode,
            always_on_top: false,
            show_help: false,
            right_tab,
            toast: None,
            last_live_push: Instant::now() - Duration::from_secs(10),
            started_at: Instant::now(),
            distraction_gust_at: None,
            scene_tex: None,
            demo_mode,
            demo_time_secs: 2.35,
            demo_is_break,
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
        let msg = format!(
            "Kaydedildi: {} ({}, %{})",
            subject_name,
            format_duration_human_tr(summary.duration_secs),
            summary.purity_percent
        );
        self.show_toast(msg, self.theme.palette().rattrapante, now);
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
            self.right_tab = RightTab::Laps;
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
                "Kamp Molası Başladı",
                &format!("Kazanılan mola: {}", format_duration_human_tr(earned)),
            );
            self.push_live_status(now);
            self.last_live_push = now;
        } else {
            self.show_toast(
                "Mola kazanmak için en az 1 dk odaklanın.",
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
                "Dikkat dağılması #{count} (Saflık: %{})",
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
        let size = if self.zen_mode {
            vec2(580.0, 670.0)
        } else {
            vec2(1140.0, 760.0)
        };
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
    }

    fn toggle_always_on_top(&mut self, ctx: &egui::Context) {
        self.always_on_top = !self.always_on_top;
        let level = if self.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        };
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
    }

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.theme = self.theme.toggle();
        self.theme.palette().apply(ctx);
    }

    fn handle_engine_events(&mut self, events: Vec<EngineEvent>, now: Instant) {
        for ev in events {
            match ev {
                EngineEvent::SecondTick => {
                    self.audio.trigger_tick();
                }
                EngineEvent::EnteredDeepFlow => {
                    self.audio.play_deep_flow_chord();
                    self.show_toast(
                        "KUTSANMIŞ ATEŞ! 1.25× mola çarpanı aktif.",
                        self.theme.palette().deep_flow,
                        now,
                    );
                    notify_desktop(
                        "Derin Akış Başladı",
                        "35 dakikayı aştınız — artık 1.25× mola kazanıyorsunuz.",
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
                                "Uzun Kamp Molası"
                            } else {
                                "Kamp Molası Hazır"
                            };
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
                                "Mola bitti — ateşe dönüldü.",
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
        let mut theme = false;
        let mut help = false;
        let mut close_help = false;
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
                theme = true;
            }
            if i.key_pressed(Key::M) {
                cycle_sound = true;
            }
            if i.key_pressed(Key::Questionmark) || i.key_pressed(Key::F1) {
                help = true;
            }
            if i.key_pressed(Key::Escape) {
                close_help = true;
            }
            let num_keys = [
                Key::Num1,
                Key::Num2,
                Key::Num3,
                Key::Num4,
                Key::Num5,
                Key::Num6,
                Key::Num7,
                Key::Num8,
                Key::Num9,
            ];
            for (idx, k) in num_keys.iter().enumerate() {
                if i.key_pressed(*k) {
                    subject_key = Some(idx);
                }
            }
        });

        if close_help && self.show_help {
            self.show_help = false;
            return;
        }
        if help {
            self.show_help = !self.show_help;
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
        if theme {
            self.toggle_theme(ctx);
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

    fn draw_header(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette, now: Instant) {
        let deep = self.engine.deep_flow_active(now);
        let dot_color = if !self.engine.is_running() {
            p.text_muted
        } else if self.engine.phase().is_break() {
            p.break_accent
        } else if deep {
            p.deep_flow
        } else {
            p.accent_sweep
        };

        ui.horizontal(|ui| {
            // Crisp square pixel status beacon
            let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 18.0), Sense::hover());
            let pulse = if self.engine.is_running() {
                0.72 + 0.28 * ((now.elapsed().as_secs_f32() * 4.0).sin())
            } else {
                1.0
            };
            ui.painter().rect_filled(
                Rect::from_center_size(dot_rect.center(), vec2(8.0, 8.0)),
                CornerRadius::ZERO,
                dot_color.gamma_multiply(pulse),
            );
            ui.label(
                RichText::new("KADRAN")
                    .font(FontId::monospace(15.0))
                    .color(p.text_primary),
            );

            ui.add_space(10.0);

            if !self.zen_mode {
                let modes: [(StudyMode, &str); 3] = [
                    (
                        StudyMode::Flowmodoro {
                            ratio: match self.engine.mode() {
                                StudyMode::Flowmodoro { ratio } => ratio,
                                _ => 5.0,
                            },
                        },
                        "AKIŞ",
                    ),
                    (StudyMode::Chronometer, "KRONO"),
                    (
                        StudyMode::Pomodoro {
                            work_mins: match self.engine.mode() {
                                StudyMode::Pomodoro { work_mins, .. } => work_mins,
                                _ => 25,
                            },
                            short_break_mins: match self.engine.mode() {
                                StudyMode::Pomodoro {
                                    short_break_mins, ..
                                } => short_break_mins,
                                _ => 5,
                            },
                            long_break_mins: match self.engine.mode() {
                                StudyMode::Pomodoro {
                                    long_break_mins, ..
                                } => long_break_mins,
                                _ => 15,
                            },
                        },
                        "POMODORO",
                    ),
                ];

                for (target, label) in modes {
                    let selected = self.engine.mode().kind_id() == target.kind_id();
                    if rpg_tab_button(ui, label, selected, p).clicked() {
                        self.engine.set_mode(target, now);
                        self.audio.play_pusher_click();
                        self.push_live_status(now);
                    }
                }

                match self.engine.mode() {
                    StudyMode::Flowmodoro { ratio } => {
                        let r_u32 = ratio.round() as u32;
                        if ui
                            .small_button(
                                RichText::new(format!("{r_u32}:1"))
                                    .font(FontId::monospace(10.5))
                                    .color(p.deep_flow),
                            )
                            .on_hover_text("Mola kazanım oranını değiştir (5:1 / 4:1 / 3:1)")
                            .clicked()
                        {
                            let next_r = match r_u32 {
                                5 => 4.0,
                                4 => 3.0,
                                _ => 5.0,
                            };
                            self.engine
                                .set_mode(StudyMode::Flowmodoro { ratio: next_r }, now);
                        }
                    }
                    StudyMode::Pomodoro { work_mins, .. } => {
                        if ui
                            .small_button(
                                RichText::new(match work_mins {
                                    25 => "25/5",
                                    50 => "50/10",
                                    _ => "90/20",
                                })
                                .font(FontId::monospace(10.5))
                                .color(p.accent_sweep),
                            )
                            .on_hover_text("Pomodoro preset değiştir (25/5 · 50/10 · 90/20)")
                            .clicked()
                        {
                            let next = match work_mins {
                                25 => StudyMode::Pomodoro {
                                    work_mins: 50,
                                    short_break_mins: 10,
                                    long_break_mins: 25,
                                },
                                50 => StudyMode::Pomodoro {
                                    work_mins: 90,
                                    short_break_mins: 20,
                                    long_break_mins: 30,
                                },
                                _ => StudyMode::Pomodoro {
                                    work_mins: 25,
                                    short_break_mins: 5,
                                    long_break_mins: 15,
                                },
                            };
                            self.engine.set_mode(next, now);
                        }
                    }
                    StudyMode::Chronometer => {}
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .small_button(RichText::new("?").font(FontId::monospace(11.0)))
                    .on_hover_text("Klavye kısayolları (F1)")
                    .clicked()
                {
                    self.show_help = !self.show_help;
                }
                if ui
                    .small_button(
                        RichText::new(self.theme.label_tr())
                            .font(FontId::proportional(11.5))
                            .color(p.text_secondary),
                    )
                    .on_hover_text("Temayı değiştir (G)")
                    .clicked()
                {
                    self.toggle_theme(ctx);
                }
                let pin_color = if self.always_on_top {
                    p.accent_sweep
                } else {
                    p.text_secondary
                };
                if ui
                    .small_button(
                        RichText::new(if self.always_on_top { "Sabit" } else { "Sabitle" })
                            .font(FontId::proportional(11.5))
                            .color(pin_color),
                    )
                    .on_hover_text("Her zaman üstte tut (P)")
                    .clicked()
                {
                    self.toggle_always_on_top(ctx);
                }
                let zen_color = if self.zen_mode {
                    p.deep_flow
                } else {
                    p.text_secondary
                };
                if ui
                    .small_button(
                        RichText::new(if self.zen_mode { "Genişlet" } else { "Zen" })
                            .font(FontId::proportional(11.5))
                            .color(zen_color),
                    )
                    .on_hover_text("Kompakt kamp modu (Z)")
                    .clicked()
                {
                    self.toggle_zen(ctx);
                }
            });
        });

        ui.add_space(5.0);
        let (line_rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), 2.0), Sense::hover());
        ui.painter().line_segment(
            [line_rect.left_center(), line_rect.right_center()],
            Stroke::new(2.0, p.hairline),
        );
    }

    fn draw_chronometer_column(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: Palette,
        now: Instant,
    ) {
        let elapsed = self.engine.elapsed_secs(now);
        let display_secs = self.engine.display_secs(now);
        let deep = self.engine.deep_flow_active(now);
        let is_break = self.demo_is_break || self.engine.phase().is_break();
        let (_, subject_name, subject_color) = self.active_subject_info();

        // Update live pixel-art campfire & knight texture with NEAREST scaling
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
        let frame_img = render_scene(SceneState {
            time_secs: anim_time,
            running: self.engine.is_running(),
            deep_flow: deep,
            is_break,
            distraction_gust: gust,
            theme: self.theme,
        });
        match &mut self.scene_tex {
            Some(tex) => tex.set(frame_img, TextureOptions::NEAREST),
            None => {
                self.scene_tex = Some(ctx.load_texture(
                    "campfire_scene",
                    frame_img,
                    TextureOptions::NEAREST,
                ));
            }
        }

        let max_scene_w = ui.available_width();
        let aspect = SCENE_W as f32 / SCENE_H as f32;
        let max_scene_h = (ui.available_height() - 295.0).max(180.0);
        let mut scene_w = max_scene_w.min(max_scene_h * aspect).clamp(280.0, 560.0);
        let mut scene_h = scene_w / aspect;
        if scene_h > max_scene_h {
            scene_h = max_scene_h;
            scene_w = scene_h * aspect;
        }

        ui.vertical_centered(|ui| {
            // Live Pixel-Art Campfire Knight Viewport inside beveled RPG frame
            let (outer, _) =
                ui.allocate_exact_size(vec2(scene_w + 8.0, scene_h + 8.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(outer, CornerRadius::same(2), p.bevel_lo);
            painter.rect_stroke(
                outer,
                CornerRadius::same(2),
                Stroke::new(2.0, p.hairline),
                StrokeKind::Inside,
            );
            // Tiny RPG corner studs
            for corner in [
                outer.left_top() + vec2(3.0, 3.0),
                outer.right_top() + vec2(-3.0, 3.0),
                outer.left_bottom() + vec2(3.0, -3.0),
                outer.right_bottom() + vec2(-3.0, -3.0),
            ] {
                painter.rect_filled(
                    Rect::from_center_size(corner, vec2(4.0, 4.0)),
                    CornerRadius::ZERO,
                    if deep { p.deep_flow } else { p.bevel_hi },
                );
            }

            let inner = outer.shrink(4.0);
            if let Some(tex) = &self.scene_tex {
                painter.image(
                    tex.id(),
                    inner,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }

            // Crisp top-left scene state badge
            let badge_text = if is_break {
                "MOLA KAMPI"
            } else if deep {
                "KUTSANMIŞ ATEŞ 1.25×"
            } else if self.engine.is_running() {
                "KAMP ATEŞİ"
            } else {
                "DİNLENİYOR"
            };
            let badge_col = if is_break {
                p.break_accent
            } else if deep {
                p.deep_flow
            } else if self.engine.is_running() {
                p.accent_sweep
            } else {
                p.text_secondary
            };
            let badge_galley =
                painter.layout_no_wrap(badge_text.into(), FontId::proportional(11.0), badge_col);
            let b_rect = Rect::from_min_size(
                inner.left_top() + vec2(8.0, 8.0),
                badge_galley.size() + vec2(14.0, 6.0),
            );
            painter.rect_filled(b_rect, CornerRadius::same(1), p.chassis.gamma_multiply(0.84));
            painter.rect_stroke(
                b_rect,
                CornerRadius::same(1),
                Stroke::new(1.5, badge_col.gamma_multiply(0.8)),
                StrokeKind::Inside,
            );
            painter.galley(b_rect.left_top() + vec2(7.0, 3.0), badge_galley, badge_col);

            // Thin pixel progress strip under the diorama
            ui.add_space(4.0);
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
            let (pbar, _) =
                ui.allocate_exact_size(vec2(scene_w + 8.0, 6.0), Sense::hover());
            ui.painter()
                .rect_filled(pbar, CornerRadius::ZERO, p.elevated);
            if prog_frac > 0.0 {
                let fill_rect =
                    Rect::from_min_size(pbar.min, vec2(pbar.width() * prog_frac, pbar.height()));
                ui.painter()
                    .rect_filled(fill_rect, CornerRadius::ZERO, badge_col);
            }

            ui.add_space(6.0);

            // Crisp Silkscreen-Bold pixel digital clock
            let clock_color = if is_break {
                p.break_accent
            } else if deep {
                p.deep_flow
            } else {
                p.text_primary
            };
            ui.label(
                RichText::new(format_clock_tenths(display_secs))
                    .font(FontId::monospace(if self.zen_mode { 34.0 } else { 38.0 }))
                    .color(clock_color),
            );

            let purity = self.engine.current_purity_percent(now);
            let status_line = match (self.engine.phase(), self.engine.mode()) {
                (Phase::Break { is_long: true, .. }, _) => {
                    "Uzun mola geri sayımı · Nefes alın".to_string()
                }
                (Phase::Break { is_long: false, .. }, _) => {
                    "Kazanılan mola geri sayımı".to_string()
                }
                (Phase::Focus, StudyMode::Flowmodoro { .. }) => {
                    let earned = self.engine.current_earned_break_secs(now).round() as u64;
                    let mult = flow_multiplier(elapsed);
                    if deep {
                        format!(
                            "DERİN AKIŞ {:.2}× · Mola +{} · Saflık %{}",
                            mult,
                            format_clock_whole(earned),
                            purity
                        )
                    } else {
                        let rem = (DEEP_FLOW_THRESHOLD_SECS - elapsed).max(0.0).ceil() as u64;
                        format!(
                            "Mola +{} · Saflık %{} · Kutsanmış ateşe {}",
                            format_clock_whole(earned),
                            purity,
                            format_clock_whole(rem)
                        )
                    }
                }
                (Phase::Focus, StudyMode::Chronometer) => {
                    format!(
                        "{} tur · Saflık %{} · {subject_name}",
                        self.engine.laps().len(),
                        purity
                    )
                }
                (Phase::Focus, StudyMode::Pomodoro { .. }) => {
                    format!(
                        "Döngü {}/4 · Saflık %{} · {subject_name}",
                        (self.engine.completed_cycles_in_set() % 4) + 1,
                        purity
                    )
                }
            };
            ui.label(
                RichText::new(status_line)
                    .font(FontId::proportional(13.0))
                    .color(if deep { p.deep_flow } else { p.text_secondary }),
            );

            ui.add_space(6.0);

            // Inline focus note
            let note_w = (scene_w - 8.0).clamp(240.0, 420.0);
            ui.horizontal(|ui| {
                let pad = ((ui.available_width() - note_w) * 0.5).max(0.0);
                ui.add_space(pad);
                let (dot, _) = ui.allocate_exact_size(vec2(10.0, 22.0), Sense::hover());
                ui.painter().rect_filled(
                    Rect::from_center_size(dot.center(), vec2(7.0, 7.0)),
                    CornerRadius::ZERO,
                    subject_color,
                );
                ui.add_sized(
                    [note_w - 16.0, 25.0],
                    TextEdit::singleline(&mut self.note_input)
                        .hint_text("Görev notu: örn. Türev Fasikülü Test 4")
                        .font(FontId::proportional(12.5)),
                );
            });

            ui.add_space(8.0);

            // Tactile RPG pixel button bar
            ui.horizontal(|ui| {
                let buttons_est = if self.engine.phase().is_break() {
                    365.0
                } else if self.engine.mode().is_flowmodoro() {
                    524.0
                } else {
                    440.0
                };
                let lead = ((ui.available_width() - buttons_est) * 0.5).max(0.0);
                ui.add_space(lead);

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
                let start_btn = egui::Button::new(
                    RichText::new(primary_label)
                        .font(FontId::proportional(13.5))
                        .color(p.chassis),
                )
                .fill(primary_fill)
                .stroke(Stroke::new(2.0, blend(primary_fill, Color32::WHITE, 0.25)))
                .corner_radius(CornerRadius::same(2))
                .min_size(vec2(96.0, 32.0));
                if ui
                    .add(start_btn)
                    .on_hover_text("Başlat / Duraklat (Boşluk)")
                    .clicked()
                {
                    self.toggle_start_pause(now);
                }

                if self.engine.phase().is_break() {
                    if rpg_pusher(ui, "Odağa Dön", p)
                        .on_hover_text("Molayı bitir (B)")
                        .clicked()
                    {
                        self.trigger_break(now);
                    }
                } else if self.engine.mode().is_flowmodoro() {
                    let earned = self.engine.current_earned_break_secs(now).round() as u64;
                    let b_label = if earned >= 12 {
                        format!("Mola +{}", format_clock_whole(earned))
                    } else {
                        "Mola".into()
                    };
                    if rpg_pusher(ui, &b_label, p)
                        .on_hover_text("Kazanılan molaya geç (B)")
                        .clicked()
                    {
                        self.trigger_break(now);
                    }
                }

                if !self.engine.phase().is_break() {
                    if rpg_pusher(ui, "Tur Böl", p)
                        .on_hover_text("Rattrapante tur böl (L)")
                        .clicked()
                    {
                        self.trigger_lap(now);
                    }
                    let d_count = self.engine.distraction_count();
                    let d_label = if d_count > 0 {
                        format!("Dağıldı ({d_count})")
                    } else {
                        "Dağıldı".into()
                    };
                    if rpg_pusher(ui, &d_label, p)
                        .on_hover_text("Dikkat dağılması (D)")
                        .clicked()
                    {
                        self.trigger_distraction(now);
                    }
                }

                if rpg_pusher(ui, "Kaydet", p)
                    .on_hover_text("Oturumu bitir ve kaydet (S)")
                    .clicked()
                {
                    self.trigger_finish_save(now);
                }

                if rpg_pusher(ui, "Sıfırla", p)
                    .on_hover_text("Kronometreyi sıfırla (R)")
                    .clicked()
                {
                    self.trigger_reset(now);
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

        let spacer = (ui.available_height() - 122.0).max(6.0);
        ui.add_space(spacer);
        self.draw_audio_strip(ui, p);
    }

    fn draw_audio_strip(&mut self, ui: &mut egui::Ui, p: Palette) {
        Frame::new()
            .fill(p.panel)
            .stroke(Stroke::new(2.0, p.hairline))
            .corner_radius(CornerRadius::same(2))
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                let current_mode = self.audio.mode();
                let mut vol = self.audio.volume();
                let muted = self.audio.is_muted();

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Akustik DSP")
                            .font(FontId::proportional(12.0))
                            .color(p.text_secondary),
                    );
                    if !self.demo_mode && !self.audio.has_device() {
                        ui.label(
                            RichText::new("(ses cihazı yok)")
                                .font(FontId::proportional(10.5))
                                .color(p.text_muted),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let vol_resp = ui.add_sized(
                            [86.0, 16.0],
                            egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false),
                        );
                        if vol_resp.changed() {
                            self.audio.set_volume(vol);
                        }
                        if ui
                            .small_button(
                                RichText::new(if muted { "Sessiz" } else { "Ses" })
                                    .font(FontId::proportional(11.0))
                                    .color(if muted {
                                        p.break_accent
                                    } else {
                                        p.text_secondary
                                    }),
                            )
                            .clicked()
                        {
                            self.audio.toggle_mute();
                        }
                    });
                });

                ui.add_space(5.0);

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 4.0);
                    for mode in Soundscape::ALL {
                        let sel = current_mode == mode;
                        let fill = if sel {
                            blend(p.elevated, p.accent_sweep, 0.25)
                        } else {
                            p.elevated
                        };
                        let stroke_c = if sel { p.accent_sweep } else { p.hairline };
                        let btn = egui::Button::new(
                            RichText::new(mode.label_tr())
                                .font(FontId::proportional(11.2))
                                .color(if sel { p.text_primary } else { p.text_secondary }),
                        )
                        .fill(fill)
                        .stroke(Stroke::new(1.5, stroke_c))
                        .corner_radius(CornerRadius::same(2))
                        .min_size(vec2(0.0, 22.0));
                        if ui.add(btn).clicked() {
                            self.audio.set_mode(mode);
                            self.audio.play_pusher_click();
                        }
                    }
                });

                ui.add_space(6.0);

                // Pixel-stepped live 128-point DSP oscilloscope window
                let scope_w = ui.available_width();
                let (rect, _) = ui.allocate_exact_size(vec2(scope_w, 30.0), Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(rect, CornerRadius::ZERO, p.scope_bg);
                painter.rect_stroke(
                    rect,
                    CornerRadius::ZERO,
                    Stroke::new(1.5, p.hairline),
                    StrokeKind::Inside,
                );
                let mid_y = rect.center().y;
                painter.line_segment(
                    [pos2(rect.left() + 6.0, mid_y), pos2(rect.right() - 6.0, mid_y)],
                    Stroke::new(1.0, p.hairline.gamma_multiply(0.45)),
                );

                let samples = self.audio.snapshot_scope();
                let active_color = if current_mode == Soundscape::Off || muted {
                    p.text_muted.gamma_multiply(0.45)
                } else if current_mode == Soundscape::GammaBinaural {
                    p.deep_flow
                } else {
                    p.accent_sweep
                };

                let count = samples.len();
                let usable_w = (rect.width() - 12.0).max(1.0);
                let amp = (rect.height() * 0.40).max(2.0);
                let pts: Vec<Pos2> = samples
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let x = rect.left() + 6.0 + (i as f32 / (count - 1) as f32) * usable_w;
                        let y = mid_y - (s.clamp(-0.9, 0.9) * amp * 2.2).clamp(-amp, amp);
                        pos2(x, y)
                    })
                    .collect();
                painter.add(Shape::line(pts, Stroke::new(1.8, active_color)));
            });
    }

    fn draw_telemetry_column(&mut self, ui: &mut egui::Ui, p: Palette, now: Instant) {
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

        // Knight Rank + Subject Selector + Daily Goal RPG Panel
        Frame::new()
            .fill(p.panel)
            .stroke(Stroke::new(2.0, p.hairline))
            .corner_radius(CornerRadius::same(2))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                // RPG Knight Rank header
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("Sv.{} · {}", rank.level, rank.title_tr))
                            .font(FontId::proportional(13.0))
                            .color(p.deep_flow),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let total_h = (self.journal.total_focus_secs() + live_focus) / 3600;
                        ui.label(
                            RichText::new(format!("{total_h}s / {}s XP", rank.next_level_hours))
                                .font(FontId::monospace(9.5))
                                .color(p.text_muted),
                        );
                    });
                });
                ui.add_space(4.0);
                let (xp_rect, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 5.0), Sense::hover());
                ui.painter()
                    .rect_filled(xp_rect, CornerRadius::ZERO, p.elevated);
                if rank.xp_progress > 0.0 {
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            xp_rect.min,
                            vec2(xp_rect.width() * rank.xp_progress, xp_rect.height()),
                        ),
                        CornerRadius::ZERO,
                        p.deep_flow,
                    );
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Dersler")
                            .font(FontId::proportional(12.5))
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button(RichText::new(if self.adding_subject {
                                "Vazgeç"
                            } else {
                                "+ Ders"
                            }))
                            .clicked()
                        {
                            self.adding_subject = !self.adding_subject;
                        }
                    });
                });

                ui.add_space(6.0);
                let subjects = self.journal.subjects().to_vec();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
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
                            [ui.available_width() - 62.0, 24.0],
                            TextEdit::singleline(&mut self.new_subject_input)
                                .hint_text("Yeni ders adı..."),
                        );
                        let submitted =
                            resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                        if (ui.small_button("Ekle").clicked() || submitted)
                            && let Some(created) =
                                self.journal.add_subject(&self.new_subject_input)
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

                ui.add_space(10.0);
                let (sep, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 1.5), Sense::hover());
                ui.painter().line_segment(
                    [sep.left_center(), sep.right_center()],
                    Stroke::new(1.5, p.hairline.gamma_multiply(0.8)),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "Bugün: {} / {}",
                            format_duration_human_tr(today_total),
                            format_duration_human_tr(goal_secs)
                        ))
                        .font(FontId::proportional(12.2))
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
                let pct = (today_total as f32 / goal_secs.max(1) as f32).clamp(0.0, 1.0);
                let (bar_rect, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
                ui.painter()
                    .rect_filled(bar_rect, CornerRadius::ZERO, p.elevated);
                if pct > 0.0 {
                    let bar_color = if pct >= 1.0 {
                        p.rattrapante
                    } else {
                        p.accent_sweep
                    };
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            bar_rect.min,
                            vec2(bar_rect.width() * pct, bar_rect.height()),
                        ),
                        CornerRadius::ZERO,
                        bar_color,
                    );
                }

                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("Seri: {streak} gün"))
                            .font(FontId::proportional(12.0))
                            .color(if streak > 0 {
                                p.deep_flow
                            } else {
                                p.text_secondary
                            }),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("Ort. Saflık: %{avg_purity}"))
                                .font(FontId::proportional(12.0))
                                .color(p.text_secondary),
                        );
                    });
                });
            });

        ui.add_space(8.0);

        ui.horizontal(|ui| {
            for (tab, label) in [
                (RightTab::Laps, "Turlar"),
                (RightTab::Analytics, "12 Hafta"),
                (RightTab::History, "Oturumlar"),
            ] {
                let sel = self.right_tab == tab;
                if rpg_tab_button(ui, label, sel, p).clicked() {
                    self.right_tab = tab;
                }
            }
        });

        ui.add_space(6.0);

        let avail_h = ui.available_height().max(120.0);
        Frame::new()
            .fill(p.panel)
            .stroke(Stroke::new(2.0, p.hairline))
            .corner_radius(CornerRadius::same(2))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_min_height((avail_h - 24.0).max(100.0));
                match self.right_tab {
                    RightTab::Laps => self.draw_laps_tab(ui, p),
                    RightTab::Analytics => self.draw_analytics_tab(ui, p, now),
                    RightTab::History => self.draw_history_tab(ui, p),
                }
            });
    }

    fn draw_laps_tab(&self, ui: &mut egui::Ui, p: Palette) {
        let laps = self.engine.laps();
        if laps.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(36.0);
                ui.label(
                    RichText::new("Henüz tur bölünmedi")
                        .font(FontId::proportional(13.5))
                        .color(p.text_secondary),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Çalışırken L tuşuna veya Tur Böl düğmesine basın.")
                        .font(FontId::proportional(11.5))
                        .color(p.text_muted),
                );
            });
            return;
        }

        let deltas = lap_pace_deltas(laps);
        ui.horizontal(|ui| {
            ui.label(RichText::new("#").font(FontId::monospace(10.0)).color(p.text_muted));
            ui.add_space(16.0);
            ui.label(RichText::new("Tur Süresi").font(FontId::proportional(11.5)).color(p.text_muted));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new("Toplam").font(FontId::proportional(11.5)).color(p.text_muted));
                ui.add_space(28.0);
                ui.label(RichText::new("Tempo").font(FontId::proportional(11.5)).color(p.text_muted));
            });
        });
        ui.add_space(4.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
            for (idx, lap) in laps.iter().enumerate().rev() {
                let delta = deltas[idx];
                let delta_str = if laps.len() == 1 {
                    "—".into()
                } else if delta < -0.05 {
                    format!("−{}", format_clock_tenths(delta.abs()))
                } else if delta > 0.05 {
                    format!("+{}", format_clock_tenths(delta))
                } else {
                    "±0.0".into()
                };
                let delta_color = if laps.len() == 1 {
                    p.text_muted
                } else if delta < -0.05 {
                    p.rattrapante
                } else if delta > 0.05 {
                    p.accent_sweep
                } else {
                    p.text_secondary
                };

                Frame::new()
                    .fill(if idx % 2 == 0 {
                        p.elevated.gamma_multiply(0.65)
                    } else {
                        Color32::TRANSPARENT
                    })
                    .corner_radius(CornerRadius::ZERO)
                    .inner_margin(Margin::symmetric(6, 5))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{:02}", lap.index))
                                    .font(FontId::monospace(10.5))
                                    .color(p.text_secondary),
                            );
                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(format_clock_tenths(lap.split_secs))
                                    .font(FontId::monospace(11.0))
                                    .color(p.text_primary),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format_clock_tenths(lap.cumulative_secs))
                                        .font(FontId::monospace(10.0))
                                        .color(p.text_secondary),
                                );
                                ui.add_space(14.0);
                                ui.label(
                                    RichText::new(delta_str)
                                        .font(FontId::monospace(9.8))
                                        .color(delta_color),
                                );
                            });
                        });
                    });
            }
        });
    }

    fn draw_analytics_tab(&mut self, ui: &mut egui::Ui, p: Palette, now: Instant) {
        let today = Local::now().date_naive();
        let heatmap = self.journal.last_84_days_heatmap(today);

        ui.label(
            RichText::new("Son 12 Hafta Yoğunluk Haritası")
                .font(FontId::proportional(12.0))
                .color(p.text_secondary),
        );
        ui.add_space(5.0);

        let cols = 12usize;
        let rows = 7usize;
        let gap = 3.0_f32;
        let cell = ((ui.available_width() - 32.0 - gap * (cols - 1) as f32) / cols as f32)
            .clamp(10.0, 15.0);
        let grid_h = rows as f32 * cell + (rows - 1) as f32 * gap;
        let (grid_rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), grid_h), Sense::hover());
        let pointer = ui.ctx().pointer_hover_pos();
        let mut hovered_info: Option<String> = None;

        for (i, (date, secs)) in heatmap.iter().enumerate() {
            let col = i / 7;
            let row = i % 7;
            if col == 0 && (row == 0 || row == 2 || row == 4 || row == 6) {
                let lbl_pos = pos2(
                    grid_rect.left(),
                    grid_rect.top() + row as f32 * (cell + gap) + cell * 0.5,
                );
                ui.painter().text(
                    lbl_pos,
                    Align2::LEFT_CENTER,
                    weekday_short_tr(date.weekday()),
                    FontId::proportional(9.5),
                    p.text_muted,
                );
            }
            let x = grid_rect.left() + 26.0 + col as f32 * (cell + gap);
            let y = grid_rect.top() + row as f32 * (cell + gap);
            let r = Rect::from_min_size(pos2(x, y), vec2(cell, cell));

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

        ui.add_space(3.0);
        ui.label(
            RichText::new(hovered_info.unwrap_or_else(|| "Kutu üzerine gelip süreyi görün".into()))
                .font(FontId::proportional(11.0))
                .color(p.text_muted),
        );

        ui.add_space(7.0);
        ui.label(
            RichText::new("Ders Dağılımı (30 Gün)")
                .font(FontId::proportional(12.0))
                .color(p.text_secondary),
        );
        ui.add_space(4.0);

        let breakdown = self.journal.subject_breakdown(Some(30), today);
        if breakdown.is_empty() {
            ui.label(
                RichText::new("Henüz veri yok.")
                    .font(FontId::proportional(11.5))
                    .color(p.text_muted),
            );
        } else {
            let (sbar, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
            let mut cursor_x = sbar.left();
            for st in &breakdown {
                let w = (sbar.width() * st.share).max(3.0);
                ui.painter().rect_filled(
                    Rect::from_min_size(pos2(cursor_x, sbar.top()), vec2(w, sbar.height())),
                    CornerRadius::ZERO,
                    hex(&st.color_hex),
                );
                cursor_x += w;
            }
            ui.add_space(4.0);
            for st in breakdown.iter().take(5) {
                ui.horizontal(|ui| {
                    let (d, _) = ui.allocate_exact_size(vec2(9.0, 14.0), Sense::hover());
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
                            .font(FontId::proportional(11.2))
                            .color(p.text_secondary),
                        );
                    });
                });
            }
        }

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.small_button("MD Rapor Kopyala").clicked() {
                let md = self.journal.render_markdown_report(today);
                ui.ctx().copy_text(md);
                self.show_toast("Markdown raporu panoya kopyalandı.", p.rattrapante, now);
            }
            if ui.small_button("CSV Kaydet").clicked() {
                let csv = self.journal.render_csv();
                let out_path = self
                    .journal
                    .path()
                    .with_file_name(format!("kadran-rapor-{today}.csv"));
                match std::fs::write(&out_path, csv) {
                    Ok(()) => {
                        self.show_toast(
                            format!("Kaydedildi: {}", out_path.display()),
                            p.rattrapante,
                            now,
                        );
                    }
                    Err(e) => {
                        self.show_toast(format!("Hata: {e}"), p.break_accent, now);
                    }
                }
            }
        });
    }

    fn draw_history_tab(&self, ui: &mut egui::Ui, p: Palette) {
        let sessions = self.journal.sessions();
        if sessions.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(36.0);
                ui.label(
                    RichText::new("Henüz oturum kaydedilmedi")
                        .font(FontId::proportional(13.5))
                        .color(p.text_secondary),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Bitirdiğiniz her çalışma bloğu burada listelenir.")
                        .font(FontId::proportional(11.5))
                        .color(p.text_muted),
                );
            });
            return;
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            for s in sessions.iter().rev().take(60) {
                let subj_color = self
                    .journal
                    .subjects()
                    .iter()
                    .find(|sub| sub.id == s.subject_id || sub.name == s.subject_name)
                    .map(|sub| hex(&sub.color_hex))
                    .unwrap_or(p.accent_sweep);

                Frame::new()
                    .fill(p.elevated.gamma_multiply(0.6))
                    .corner_radius(CornerRadius::ZERO)
                    .inner_margin(Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (dot, _) =
                                ui.allocate_exact_size(vec2(8.0, 14.0), Sense::hover());
                            ui.painter().rect_filled(
                                Rect::from_center_size(dot.center(), vec2(6.0, 6.0)),
                                CornerRadius::ZERO,
                                subj_color,
                            );
                            ui.label(
                                RichText::new(&s.subject_name)
                                    .font(FontId::proportional(12.2))
                                    .color(p.text_primary),
                            );
                            if s.entered_deep_flow {
                                ui.label(
                                    RichText::new("[★]")
                                        .font(FontId::proportional(11.0))
                                        .color(p.deep_flow),
                                );
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format_duration_human_tr(s.duration_secs))
                                        .font(FontId::proportional(12.0))
                                        .color(p.text_primary),
                                );
                            });
                        });
                        ui.label(
                            RichText::new(format!(
                                "{} · {} · Saflık %{}",
                                s.finished_at.format("%d.%m %H:%M"),
                                s.mode_label,
                                s.purity_percent
                            ))
                            .font(FontId::proportional(11.0))
                            .color(p.text_muted),
                        );
                        if !s.note.is_empty() {
                            ui.label(
                                RichText::new(&s.note)
                                    .font(FontId::proportional(11.5))
                                    .color(p.text_secondary),
                            );
                        }
                    });
                ui.add_space(4.0);
            }
        });
    }

    fn draw_help_window(&mut self, ctx: &egui::Context, p: Palette) {
        let mut open = self.show_help;
        egui::Window::new("KADRAN Kısayollar")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                let rows = [
                    ("Boşluk", "Başlat / Duraklat"),
                    ("L", "Rattrapante tur böl"),
                    ("B", "Kazanılan molaya geç / odağa dön"),
                    ("D", "Dikkat dağılması (ateşe rüzgar vurur!)"),
                    ("S / Enter", "Oturumu bitir ve kaydet"),
                    ("R", "Kronometreyi sıfırla"),
                    ("1 – 9", "Hızlı ders seçimi"),
                    ("M", "Akustik DSP ses ortamını değiştir"),
                    ("Z", "Zen (kompakt kamp) mod"),
                    ("P", "Her zaman üstte tut"),
                    ("G", "Tema değiştir (Gece Kampı / Büyülü Orman)"),
                    ("F1 / ?", "Bu pencereyi aç/kapat"),
                ];
                for (k, desc) in rows {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{k:<10}"))
                                .font(FontId::proportional(12.2))
                                .color(p.accent_sweep),
                        );
                        ui.label(
                            RichText::new(desc)
                                .font(FontId::proportional(12.2))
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

        let p = self.theme.palette();

        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(p.chassis)
                    .inner_margin(Margin::symmetric(16, 12)),
            )
            .show(ui, |ui| {
                self.draw_header(ui, &ctx, p, now);
                ui.add_space(10.0);

                if self.zen_mode {
                    self.draw_chronometer_column(ui, &ctx, p, now);
                } else {
                    let total_w = ui.available_width();
                    let right_w = (total_w * 0.39).clamp(320.0, 420.0);
                    let left_w = (total_w - right_w - 18.0).max(360.0);
                    let body_h = ui.available_height();

                    ui.horizontal_top(|ui| {
                        ui.allocate_ui_with_layout(
                            vec2(left_w, body_h),
                            Layout::top_down(Align::LEFT),
                            |ui| {
                                self.draw_chronometer_column(ui, &ctx, p, now);
                            },
                        );
                        ui.add_space(18.0);
                        ui.allocate_ui_with_layout(
                            vec2(right_w, body_h),
                            Layout::top_down(Align::LEFT),
                            |ui| {
                                self.draw_telemetry_column(ui, p, now);
                            },
                        );
                    });
                }
            });

        if self.show_help {
            self.draw_help_window(&ctx, p);
        }

        // Demo multi-frame GIF capture or single PNG screenshot capture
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
                self.demo_time_secs += 0.16;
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
            // Gentle 20 FPS for the living campfire knight scene (~1% CPU), faster while toast active.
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

fn rpg_tab_button(ui: &mut egui::Ui, label: &str, selected: bool, p: Palette) -> egui::Response {
    let fill = if selected {
        blend(p.elevated, p.accent_sweep, 0.24)
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if selected {
        Stroke::new(2.0, p.accent_sweep)
    } else {
        Stroke::new(1.5, p.hairline.gamma_multiply(0.8))
    };
    let btn = egui::Button::new(
        RichText::new(label)
            .font(FontId::proportional(12.2))
            .color(if selected {
                p.text_primary
            } else {
                p.text_secondary
            }),
    )
    .fill(fill)
    .stroke(stroke)
    .corner_radius(CornerRadius::same(2))
    .min_size(vec2(0.0, 24.0));
    ui.add(btn)
}

fn rpg_pusher(ui: &mut egui::Ui, label: &str, p: Palette) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .font(FontId::proportional(12.2))
            .color(p.text_primary),
    )
    .fill(p.elevated)
    .stroke(Stroke::new(2.0, p.hairline))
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
    let font = FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(
        name.to_string(),
        font,
        if selected {
            p.text_primary
        } else {
            p.text_secondary
        },
    );
    let pad_x = 8.0;
    let dot_sz = 6.0;
    let dot_gap = 6.0;
    let desired = vec2(pad_x * 2.0 + dot_sz + dot_gap + galley.size().x, 24.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let fill = if selected {
        blend(p.elevated, dot_color, 0.24)
    } else if resp.hovered() {
        blend(p.elevated, dot_color, 0.14)
    } else {
        p.elevated
    };
    let stroke_c = if selected || resp.hovered() {
        dot_color
    } else {
        p.hairline
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(2), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.5, stroke_c),
        StrokeKind::Inside,
    );
    let dot_center = pos2(rect.left() + pad_x + dot_sz * 0.5, rect.center().y);
    painter.rect_filled(
        Rect::from_center_size(dot_center, vec2(dot_sz, dot_sz)),
        CornerRadius::ZERO,
        dot_color,
    );
    let text_pos = pos2(
        dot_center.x + dot_sz * 0.5 + dot_gap,
        rect.center().y - galley.size().y * 0.5,
    );
    painter.galley(text_pos, galley, p.text_primary);
    resp
}

/// Generates a crisp 64×64 pixel-art campfire flame window icon.
fn build_app_icon() -> egui::IconData {
    // 16×16 pixel-art campfire scaled 4× with nearest neighbor to 64×64.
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
                b'Y' => [0xF7, 0xD0, 0x53, 0xFF],
                b'O' => [0xF2, 0x8C, 0x38, 0xFF],
                b'R' => [0xB5, 0x3B, 0x1B, 0xFF],
                b'S' => [0xFF, 0xE6, 0x80, 0xFF],
                b'B' => [0x5A, 0x33, 0x20, 0xFF],
                b'b' => [0x36, 0x1E, 0x13, 0xFF],
                b'G' => [0x4E, 0x48, 0x57, 0xFF],
                b'g' => [0x2D, 0x2A, 0x36, 0xFF],
                _ => [0x10, 0x0D, 0x18, 0xFF],
            };
            for dy in 0..scale {
                for dx in 0..scale {
                    let x = px * scale + dx;
                    let y = py * scale + dy;
                    let idx = (y * size as usize + x) * 4;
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
        Some(DemoShot::ZenKamp) => [580.0, 670.0],
        _ => [1140.0, 760.0],
    };
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("KADRAN — Gece Kampı Odak Kronometresi")
            .with_inner_size(initial_size)
            .with_min_inner_size([440.0, 520.0])
            .with_icon(Arc::new(build_app_icon())),
        ..Default::default()
    };
    eframe::run_native(
        "KADRAN",
        native_options,
        Box::new(move |cc| Ok(Box::new(KadranApp::new(cc, demo)))),
    )
}
