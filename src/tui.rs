use crate::audio::AudioEngine;
use crate::engine::{
    ChronometerEngine, DEEP_FLOW_THRESHOLD_SECS, EngineEvent, StudyMode, format_clock_tenths,
    format_clock_whole, format_duration_human, lap_pace_deltas,
};
use crate::journal::{Journal, LiveStatusSnapshot, StudySession, notify_desktop};
use crate::theme::{Lang, ThemeKind};
use chrono::Local;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::symbols::Marker;
use ratatui::text::{Line, Span};
use ratatui::widgets::canvas::{Canvas, Circle, Line as CanvasLine};
use ratatui::widgets::{Block, Borders, Cell, Gauge, Paragraph, Row, Table};
use std::f64::consts::{FRAC_PI_2, TAU};
use std::io;
use std::panic;
use std::time::{Duration, Instant};

/// Pure view model passed to `render_tui_frame` so frames can be rendered headlessly in tests.
pub struct TuiViewModel {
    pub lang: Lang,
    pub mode_label: String,
    pub phase_label: String,
    pub subject_name: String,
    pub display_clock: String,
    pub dial_angle_secs: f64,
    pub lap_angle_secs: Option<f64>,
    pub running: bool,
    pub deep_flow: bool,
    pub is_break: bool,
    pub earned_break_secs: u64,
    pub purity_percent: u8,
    pub distractions: usize,
    pub today_secs: u64,
    pub goal_secs: u64,
    pub streak_days: u32,
    pub soundscape_label: String,
    pub volume_percent: u8,
    pub laps: Vec<(usize, String, String)>,
    pub message: String,
}

/// Renders one complete interactive Braille chronometer frame.
pub fn render_tui_frame(frame: &mut Frame<'_>, vm: &TuiViewModel) {
    let en = vm.lang == Lang::En;
    let bg_border = Color::Rgb(0x3B, 0x32, 0x54);
    let accent = if vm.is_break {
        Color::Rgb(0xE0, 0x62, 0x5E)
    } else if vm.deep_flow {
        Color::Rgb(0xF7, 0xD0, 0x53)
    } else {
        Color::Rgb(0xF2, 0x8C, 0x38)
    };
    let sage = Color::Rgb(0x7B, 0xD8, 0x8F);
    let text = Color::Rgb(0xF2, 0xE9, 0xD8);
    let muted = Color::Rgb(0xA9, 0x9E, 0xC0);

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(14), Constraint::Length(2)])
        .split(frame.area());

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(46), Constraint::Percentage(54)])
        .split(root[0]);

    let dial_canvas = Canvas::default()
        .block(
            Block::default()
                .title(Span::styled(
                    format!(" VIGIL · {} ", vm.phase_label),
                    Style::default().fg(accent).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(bg_border)),
        )
        .marker(Marker::Braille)
        .x_bounds([-1.18, 1.18])
        .y_bounds([-1.18, 1.18])
        .paint(|ctx| {
            ctx.draw(&Circle {
                x: 0.0,
                y: 0.0,
                radius: 0.98,
                color: Color::Rgb(0x63, 0x5D, 0x53),
            });

            for i in 0..12 {
                let a = FRAC_PI_2 - (i as f64 / 12.0) * TAU;
                let inner = if i % 3 == 0 { 0.78 } else { 0.85 };
                ctx.draw(&CanvasLine {
                    x1: a.cos() * inner,
                    y1: a.sin() * inner,
                    x2: a.cos() * 0.96,
                    y2: a.sin() * 0.96,
                    color: if i % 3 == 0 { text } else { muted },
                });
            }

            if let Some(lap_s) = vm.lap_angle_secs {
                let la = FRAC_PI_2 - ((lap_s % 60.0) / 60.0) * TAU;
                ctx.draw(&CanvasLine {
                    x1: -la.cos() * 0.14,
                    y1: -la.sin() * 0.14,
                    x2: la.cos() * 0.82,
                    y2: la.sin() * 0.82,
                    color: sage,
                });
            }

            let ha = FRAC_PI_2 - ((vm.dial_angle_secs % 60.0) / 60.0) * TAU;
            ctx.draw(&CanvasLine {
                x1: -ha.cos() * 0.20,
                y1: -ha.sin() * 0.20,
                x2: ha.cos() * 0.88,
                y2: ha.sin() * 0.88,
                color: accent,
            });

            ctx.print(-0.08, 0.56, Line::from("00").style(Style::default().fg(muted)));
            ctx.print(0.50, 0.0, Line::from("15").style(Style::default().fg(muted)));
            ctx.print(-0.08, -0.60, Line::from("30").style(Style::default().fg(muted)));
            ctx.print(-0.62, 0.0, Line::from("45").style(Style::default().fg(muted)));
        });
    frame.render_widget(dial_canvas, cols[0]);

    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(5),
        ])
        .split(cols[1]);

    let run_badge = match (en, vm.running) {
        (true, true) => "● RUNNING",
        (true, false) => "‖ PAUSED",
        (false, true) => "● ÇALIŞIYOR",
        (false, false) => "‖ DURAKLATILDI",
    };
    let flow_line = if vm.deep_flow {
        Span::styled(
            if en {
                "  * 1.25x DEEP FLOW"
            } else {
                "  * 1.25x DERİN AKIŞ"
            },
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        )
    } else if vm.earned_break_secs > 0 {
        Span::styled(
            format!(
                "  {}: +{}",
                if en { "Break" } else { "Mola" },
                format_clock_whole(vm.earned_break_secs)
            ),
            Style::default().fg(sage),
        )
    } else {
        Span::raw("")
    };

    let info_lines = vec![
        Line::from(vec![
            Span::styled(if en { "Mode: " } else { "Mod: " }, Style::default().fg(muted)),
            Span::styled(&vm.mode_label, Style::default().fg(text).add_modifier(Modifier::BOLD)),
            Span::raw("   "),
            Span::styled(run_badge, Style::default().fg(if vm.running { accent } else { muted })),
        ]),
        Line::from(vec![
            Span::styled(if en { "Subject: " } else { "Ders: " }, Style::default().fg(muted)),
            Span::styled(&vm.subject_name, Style::default().fg(sage).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                format!("  {}  ", vm.display_clock),
                Style::default().fg(accent).add_modifier(Modifier::BOLD),
            ),
            flow_line,
        ]),
        Line::from(vec![
            Span::styled(if en { "Purity: " } else { "Saflık: " }, Style::default().fg(muted)),
            Span::styled(
                if en {
                    format!("{}%", vm.purity_percent)
                } else {
                    format!("%{}", vm.purity_percent)
                },
                Style::default().fg(text),
            ),
            Span::styled(
                if en {
                    format!("  (Distractions: {})  Streak: {}d", vm.distractions, vm.streak_days)
                } else {
                    format!("  (Dağılma: {})  Seri: {} gün", vm.distractions, vm.streak_days)
                },
                Style::default().fg(muted),
            ),
        ]),
    ];

    let info_widget = Paragraph::new(info_lines).block(
        Block::default()
            .title(if en { " Status " } else { " Durum " })
            .borders(Borders::ALL)
            .border_style(Style::default().fg(bg_border)),
    );
    frame.render_widget(info_widget, right[0]);

    let ratio = (vm.today_secs as f64 / vm.goal_secs.max(1) as f64).clamp(0.0, 1.0);
    let pct = (ratio * 100.0).round() as u32;
    let goal_label = if en {
        format!(
            "Today {} / {} ({pct}%)",
            format_duration_human(vm.today_secs, vm.lang),
            format_duration_human(vm.goal_secs, vm.lang),
        )
    } else {
        format!(
            "Bugün {} / {} (%{pct})",
            format_duration_human(vm.today_secs, vm.lang),
            format_duration_human(vm.goal_secs, vm.lang),
        )
    };
    let gauge = Gauge::default()
        .block(
            Block::default()
                .title(if en { " Daily Goal " } else { " Günlük Hedef " })
                .borders(Borders::ALL)
                .border_style(Style::default().fg(bg_border)),
        )
        .gauge_style(
            Style::default()
                .fg(if ratio >= 1.0 { sage } else { accent })
                .bg(Color::Rgb(0x25, 0x29, 0x2D)),
        )
        .ratio(ratio)
        .label(Span::styled(
            goal_label,
            Style::default()
                .fg(Color::Rgb(0x14, 0x16, 0x17))
                .add_modifier(Modifier::BOLD),
        ));
    frame.render_widget(gauge, right[1]);

    let sound = Paragraph::new(Line::from(vec![
        Span::styled("DSP: ", Style::default().fg(muted)),
        Span::styled(&vm.soundscape_label, Style::default().fg(text)),
        Span::styled(
            if en {
                format!("   Vol: {}%", vm.volume_percent)
            } else {
                format!("   Ses: %{}", vm.volume_percent)
            },
            Style::default().fg(muted),
        ),
    ]))
    .block(
        Block::default()
            .title(if en { " Acoustic Lab " } else { " Akustik Laboratuvar " })
            .borders(Borders::ALL)
            .border_style(Style::default().fg(bg_border)),
    );
    frame.render_widget(sound, right[2]);

    let rows: Vec<Row> = if vm.laps.is_empty() {
        vec![Row::new(vec![
            Cell::from("-"),
            Cell::from(if en { "No laps yet" } else { "Henüz tur yok" }),
            Cell::from(if en { "[l] Split Lap" } else { "[l] Tur Böl" }),
        ])]
    } else {
        vm.laps
            .iter()
            .rev()
            .take(8)
            .map(|(idx, split, delta)| {
                Row::new(vec![
                    Cell::from(format!("{idx:02}")),
                    Cell::from(split.clone()),
                    Cell::from(delta.clone()),
                ])
            })
            .collect()
    };
    let table = Table::new(
        rows,
        [
            Constraint::Length(4),
            Constraint::Length(12),
            Constraint::Min(10),
        ],
    )
    .header(
        Row::new(if en {
            vec!["#", "Split", "Pace"]
        } else {
            vec!["#", "Süre", "Tempo"]
        })
        .style(Style::default().fg(muted).add_modifier(Modifier::BOLD)),
    )
    .block(
        Block::default()
            .title(if en { " Rattrapante Laps " } else { " Rattrapante Turları " })
            .borders(Borders::ALL)
            .border_style(Style::default().fg(bg_border)),
    );
    frame.render_widget(table, right[3]);

    let help = if vm.message.is_empty() {
        if en {
            "[Space] Run/Pause [l] Lap [b] Break [d] Dist [s] Save [m] Mode [Tab] Subj [a] Sound [q] Quit"
        } else {
            "[Space] Başlat/Dur  [l] Tur  [b] Mola  [d] Dağıldı  [s] Kaydet  [m] Mod  [Tab] Ders  [a] Ses  [q] Çık"
        }
    } else {
        &vm.message
    };
    let footer = Paragraph::new(Line::from(Span::styled(
        help,
        Style::default().fg(if vm.message.is_empty() { muted } else { sage }),
    )));
    frame.render_widget(footer, root[1]);
}

pub fn run_tui(lang_override: Option<Lang>) -> io::Result<()> {
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        ratatui::restore();
        original_hook(info);
    }));

    let mut terminal = ratatui::init();
    let result = run_tui_loop(&mut terminal, lang_override);
    ratatui::restore();
    LiveStatusSnapshot::clear_inactive();
    result
}

fn run_tui_loop(
    terminal: &mut ratatui::DefaultTerminal,
    lang_override: Option<Lang>,
) -> io::Result<()> {
    let mut engine = ChronometerEngine::default();
    let mut audio = AudioEngine::new();
    let mut journal = Journal::load();
    let lang = lang_override.unwrap_or_else(|| journal.lang());
    let en = lang == Lang::En;
    let mut subj_idx = 0usize;
    let mut message = String::new();
    let mut msg_until = Instant::now();
    let mut last_live = Instant::now() - Duration::from_secs(10);

    let set_msg = |msg: &mut String, until: &mut Instant, text: String, now: Instant| {
        *msg = text;
        *until = now + Duration::from_secs(3);
    };

    loop {
        let now = Instant::now();
        let events = engine.tick(now);
        for ev in events {
            match ev {
                EngineEvent::SecondTick => audio.trigger_tick(),
                EngineEvent::EnteredDeepFlow => {
                    audio.play_deep_flow_chord();
                    set_msg(
                        &mut message,
                        &mut msg_until,
                        if en {
                            "* DEEP FLOW! 1.25x break multiplier active.".into()
                        } else {
                            "* DERİN AKIŞ! 1.25x mola çarpanı aktif.".into()
                        },
                        now,
                    );
                }
                EngineEvent::PhaseCompleted {
                    completed_focus,
                    next_phase,
                } => {
                    if let Some(summary) = completed_focus {
                        persist_summary(&mut journal, subj_idx, summary);
                    }
                    audio.play_singing_bowl_chime();
                    let label = next_phase.label(lang);
                    notify_desktop(
                        "VIGIL",
                        &if en {
                            format!("Next phase: {label}")
                        } else {
                            format!("Yeni aşama: {label}")
                        },
                    );
                    set_msg(
                        &mut message,
                        &mut msg_until,
                        if en {
                            format!("Phase completed -> {label}")
                        } else {
                            format!("Aşama tamamlandı -> {label}")
                        },
                        now,
                    );
                }
            }
        }

        if now >= msg_until {
            message.clear();
        }

        let subj = journal
            .subjects()
            .get(subj_idx)
            .or_else(|| journal.subjects().first())
            .cloned();
        let subj_name = subj.map_or_else(|| if en { "General".into() } else { "Genel".into() }, |s| s.name);

        if now.duration_since(last_live) >= Duration::from_secs(1) {
            let snap = LiveStatusSnapshot {
                active: true,
                running: engine.is_running(),
                phase: engine.phase().label(lang).into(),
                mode: engine.mode().short_label_lang(lang),
                subject: subj_name.clone(),
                note: String::new(),
                display_time: format_clock_whole(engine.display_secs(now).ceil() as u64),
                elapsed_secs: engine.elapsed_secs(now).floor() as u64,
                earned_break_secs: engine.current_earned_break_secs(now).floor() as u64,
                purity_percent: engine.current_purity_percent(now),
                deep_flow: engine.deep_flow_active(now),
                updated_unix: Local::now().timestamp(),
            };
            snap.write_atomic();
            last_live = now;
        }

        let today = Local::now().date_naive();
        let live_focus = if engine.phase().is_focus() {
            engine.elapsed_secs(now).floor() as u64
        } else {
            0
        };
        let deltas = lap_pace_deltas(engine.laps());
        let laps_vm: Vec<(usize, String, String)> = engine
            .laps()
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let d = deltas[i];
                let d_str = if engine.laps().len() == 1 {
                    "-".into()
                } else if d < -0.05 {
                    format!("-{}", format_clock_tenths(d.abs()))
                } else if d > 0.05 {
                    format!("+{}", format_clock_tenths(d))
                } else {
                    "±0.0".into()
                };
                (l.index, format_clock_tenths(l.split_secs), d_str)
            })
            .collect();

        let vm = TuiViewModel {
            lang,
            mode_label: engine.mode().short_label_lang(lang),
            phase_label: engine.phase().label(lang).into(),
            subject_name: subj_name,
            display_clock: format_clock_tenths(engine.display_secs(now)),
            dial_angle_secs: engine.display_secs(now),
            lap_angle_secs: if !engine.laps().is_empty() && engine.phase().is_focus() {
                Some(engine.current_lap_elapsed_secs(now))
            } else {
                None
            },
            running: engine.is_running(),
            deep_flow: engine.deep_flow_active(now),
            is_break: engine.phase().is_break(),
            earned_break_secs: engine.current_earned_break_secs(now).round() as u64,
            purity_percent: engine.current_purity_percent(now),
            distractions: engine.distraction_count(),
            today_secs: journal.today_focus_secs(today) + live_focus,
            goal_secs: journal.daily_goal_mins() as u64 * 60,
            streak_days: journal.streak_days(today),
            soundscape_label: audio.active_summary(lang),
            volume_percent: (audio.volume() * 100.0).round() as u8,
            laps: laps_vm,
            message: message.clone(),
        };

        terminal.draw(|f| render_tui_frame(f, &vm))?;

        let poll_timeout = if engine.is_running() {
            Duration::from_millis(80)
        } else {
            Duration::from_millis(250)
        };
        if event::poll(poll_timeout)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Char(' ') => {
                    engine.toggle(now);
                    audio.play_pusher_click();
                }
                KeyCode::Char('l') => {
                    if let Some(lap) = engine.record_lap(now, None) {
                        audio.play_lap_split();
                        set_msg(
                            &mut message,
                            &mut msg_until,
                            if en {
                                format!("Lap {:02}: {}", lap.index, format_clock_tenths(lap.split_secs))
                            } else {
                                format!("Tur {:02}: {}", lap.index, format_clock_tenths(lap.split_secs))
                            },
                            now,
                        );
                    }
                }
                KeyCode::Char('b') => {
                    if engine.phase().is_break() {
                        engine.skip_break(now);
                        audio.play_pusher_click();
                    } else if let Some(summary) = engine.start_earned_break(now) {
                        let earned = summary.earned_break_secs;
                        persist_summary(&mut journal, subj_idx, summary);
                        audio.play_singing_bowl_chime();
                        set_msg(
                            &mut message,
                            &mut msg_until,
                            if en {
                                format!("Break started: {}", format_duration_human(earned, lang))
                            } else {
                                format!("Mola başladı: {}", format_duration_human(earned, lang))
                            },
                            now,
                        );
                    } else {
                        set_msg(
                            &mut message,
                            &mut msg_until,
                            if en {
                                "Focus at least 1m to earn a break.".into()
                            } else {
                                "Mola için en az 1 dk çalışın.".into()
                            },
                            now,
                        );
                    }
                }
                KeyCode::Char('d') => {
                    let c = engine.mark_distraction(now);
                    audio.play_pusher_click();
                    set_msg(
                        &mut message,
                        &mut msg_until,
                        if en {
                            format!("Distraction #{c}")
                        } else {
                            format!("Dikkat dağılması #{c}")
                        },
                        now,
                    );
                }
                KeyCode::Char('s') => {
                    if let Some(summary) = engine.finish_and_save(now) {
                        let secs = summary.duration_secs;
                        persist_summary(&mut journal, subj_idx, summary);
                        audio.play_singing_bowl_chime();
                        set_msg(
                            &mut message,
                            &mut msg_until,
                            if en {
                                format!("Session saved: {}", format_duration_human(secs, lang))
                            } else {
                                format!("Oturum kaydedildi: {}", format_duration_human(secs, lang))
                            },
                            now,
                        );
                    }
                }
                KeyCode::Char('r') => {
                    engine.reset(now);
                    audio.play_pusher_click();
                }
                KeyCode::Char('m') => {
                    let next = match engine.mode() {
                        StudyMode::Flowmodoro { .. } => StudyMode::Chronometer,
                        StudyMode::Chronometer => StudyMode::Pomodoro {
                            work_mins: 25,
                            short_break_mins: 5,
                            long_break_mins: 15,
                        },
                        StudyMode::Pomodoro { .. } => StudyMode::Flowmodoro { ratio: 5.0 },
                    };
                    engine.set_mode(next, now);
                }
                KeyCode::Tab => {
                    if !journal.subjects().is_empty() {
                        subj_idx = (subj_idx + 1) % journal.subjects().len();
                    }
                }
                KeyCode::Char('a') => {
                    let next = audio.cycle_quick_mix(ThemeKind::Knight, lang);
                    set_msg(
                        &mut message,
                        &mut msg_until,
                        if en {
                            format!("Sound mix: {next}")
                        } else {
                            format!("Ses ortamı: {next}")
                        },
                        now,
                    );
                }
                KeyCode::Char('+') | KeyCode::Char('=') => {
                    audio.set_volume(audio.volume() + 0.1);
                }
                KeyCode::Char('-') => {
                    audio.set_volume(audio.volume() - 0.1);
                }
                _ => {}
            }
        }
    }

    let _ = journal.save();
    Ok(())
}

fn persist_summary(
    journal: &mut Journal,
    subj_idx: usize,
    summary: crate::engine::CompletedFocusSummary,
) {
    let subj = journal
        .subjects()
        .get(subj_idx)
        .or_else(|| journal.subjects().first())
        .cloned();
    let (id, name) = match subj {
        Some(s) => (s.id, s.name),
        None => ("general".into(), "General".into()),
    };
    journal.record_session(StudySession {
        id: format!("ses-{}", Local::now().timestamp_millis()),
        subject_id: id,
        subject_name: name,
        note: String::new(),
        mode_label: summary.mode_label,
        duration_secs: summary.duration_secs,
        distractions: summary.distractions,
        purity_percent: summary.purity_percent,
        entered_deep_flow: summary.entered_deep_flow,
        earned_break_secs: summary.earned_break_secs,
        laps_count: summary.laps_count,
        finished_at: Local::now(),
    });
}

/// Serializes a headless `104x30` demo Braille TUI frame as JSON cells for asset rendering.
pub fn demo_tui_cells_json() -> String {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::style::Color;

    let width = 104u16;
    let height = 30u16;
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("test backend");
    let vm = TuiViewModel {
        lang: Lang::En,
        mode_label: "FLOW 5:1".into(),
        phase_label: "FOCUS".into(),
        subject_name: "Algorithms & Rust".into(),
        display_clock: "38:42.6".into(),
        dial_angle_secs: 42.6,
        lap_angle_secs: Some(9.0),
        running: true,
        deep_flow: true,
        is_break: false,
        earned_break_secs: 477,
        purity_percent: 96,
        distractions: 1,
        today_secs: 8280,
        goal_secs: 10800,
        streak_days: 6,
        soundscape_label: "Campfire".into(),
        volume_percent: 52,
        laps: vec![
            (1, "08:32.4".into(), "-01:08.1".into()),
            (2, "10:48.1".into(), "+01:07.6".into()),
            (3, "09:49.2".into(), "+00:08.7".into()),
            (4, "09:32.9".into(), "-00:07.6".into()),
        ],
        message: String::new(),
    };
    terminal.draw(|f| render_tui_frame(f, &vm)).expect("draw");
    let buf = terminal.backend().buffer();

    let color_to_hex = |c: Color| -> Option<String> {
        match c {
            Color::Rgb(r, g, b) => Some(format!("#{r:02X}{g:02X}{b:02X}")),
            _ => None,
        }
    };

    let mut rows = Vec::with_capacity(height as usize);
    for y in 0..height {
        let mut row = Vec::with_capacity(width as usize);
        for x in 0..width {
            let cell = &buf[(x, y)];
            let fg = color_to_hex(cell.fg).unwrap_or_else(|| "#ECE5D5".into());
            let bg = color_to_hex(cell.bg);
            row.push(serde_json::json!({
                "s": cell.symbol(),
                "f": fg,
                "b": bg,
                "bold": cell.modifier.contains(Modifier::BOLD),
            }));
        }
        rows.push(row);
    }
    serde_json::json!({
        "width": width,
        "height": height,
        "rows": rows,
    })
    .to_string()
}

#[allow(dead_code)]
fn _deep_flow_ref() -> f64 {
    DEEP_FLOW_THRESHOLD_SECS
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    #[test]
    fn headless_braille_tui_renders_cleanly() {
        let backend = TestBackend::new(100, 32);
        let mut terminal = Terminal::new(backend).unwrap();
        let vm = TuiViewModel {
            lang: Lang::En,
            mode_label: "FLOW 5:1".into(),
            phase_label: "FOCUS".into(),
            subject_name: "Algorithms & Rust".into(),
            display_clock: "37:14.2".into(),
            dial_angle_secs: 14.2,
            lap_angle_secs: Some(6.0),
            running: true,
            deep_flow: true,
            is_break: false,
            earned_break_secs: 452,
            purity_percent: 96,
            distractions: 1,
            today_secs: 5400,
            goal_secs: 10800,
            streak_days: 5,
            soundscape_label: "Campfire".into(),
            volume_percent: 45,
            laps: vec![(1, "12:04.1".into(), "-00:45.0".into())],
            message: String::new(),
        };

        terminal.draw(|f| render_tui_frame(f, &vm)).unwrap();
        let buf = terminal.backend().buffer();
        let mut text = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                text.push_str(buf[(x, y)].symbol());
            }
            text.push('\n');
        }
        assert!(text.contains("VIGIL"));
        assert!(text.contains("Algorithms & Rust"));
        assert!(text.contains("37:14.2"));
        assert!(text.contains("DEEP FLOW"));
    }
}
