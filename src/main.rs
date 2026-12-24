mod audio;
mod engine;
mod gui;
mod journal;
mod pixel_scene;
mod theme;
mod tui;

use crate::audio::AudioEngine;
use crate::engine::{ChronometerEngine, format_duration_human_tr};
use crate::journal::{Journal, LiveStatusSnapshot, format_waybar_json, weekday_short_tr};
use chrono::{Datelike, Local};
use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "vigil",
    version,
    about = "VIGIL: Lightweight Rust study chronometer with 5 HD pixel-art worlds, Flowmodoro engine, and procedural DSP sound mixer"
)]
struct Cli {
    /// Terminal (Braille kadran) arayüzünü başlatır
    #[arg(long)]
    tui: bool,

    /// Otomatik doğrulama için çekirdek alt sistemleri hızlıca test edip çıkar
    #[arg(long, hide = true)]
    smoke_test: bool,

    /// Ekran görüntüsü almak için deterministik demo görünümüyle başlatır
    #[arg(long, value_enum, hide = true)]
    demo_shot: Option<gui::DemoShot>,

    /// Başsız Braille TUI demo karesini JSON olarak stdout'a yazar
    #[arg(long, hide = true)]
    demo_tui_json: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Etkileşimli Braille-kadran terminal kokpitini başlatır
    Tui,
    /// Canlı çalışma durumunu yazdırır (Waybar/Polybar uyumlu)
    Status {
        /// Waybar custom modülü için tek satır JSON çıktısı üretir
        #[arg(long)]
        waybar: bool,
    },
    /// Terminalde çalışma istatistiklerini ve 7 günlük grafiği gösterir
    Stats {
        /// İncelenecek gün sayısı
        #[arg(long, default_value_t = 7)]
        days: usize,
    },
    /// Çalışma günlüğünü Markdown veya CSV olarak dışa aktarır
    Export {
        #[arg(long, value_enum, default_value_t = ExportFormat::Md)]
        format: ExportFormat,
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum ExportFormat {
    Md,
    Csv,
}

fn main() {
    let cli = Cli::parse();

    if cli.smoke_test {
        let _engine = ChronometerEngine::default();
        let _audio = AudioEngine::new_silent();
        let _journal = Journal::load();
        let _p_dark = theme::ThemeKind::Knight.palette();
        let _p_orbit = theme::ThemeKind::Orbit.palette();
        println!("vigil smoke-test: ok");
        return;
    }

    if cli.demo_tui_json {
        println!("{}", tui::demo_tui_cells_json());
        return;
    }

    match cli.command {
        Some(Commands::Tui) => {
            if let Err(e) = tui::run_tui() {
                eprintln!("VIGIL TUI hatası: {e}");
                std::process::exit(1);
            }
        }
        Some(Commands::Status { waybar }) => run_status(waybar),
        Some(Commands::Stats { days }) => run_stats(days),
        Some(Commands::Export { format, out }) => run_export(format, out),
        None if cli.tui => {
            if let Err(e) = tui::run_tui() {
                eprintln!("VIGIL TUI hatası: {e}");
                std::process::exit(1);
            }
        }
        None => {
            if let Err(e) = gui::run_gui_with_demo(cli.demo_shot) {
                eprintln!("VIGIL GUI hatası: {e}");
                std::process::exit(1);
            }
        }
    }
}

fn run_status(waybar: bool) {
    let journal = Journal::load();
    let live = LiveStatusSnapshot::read_fresh();
    if waybar {
        println!("{}", format_waybar_json(live.as_ref(), &journal));
        return;
    }
    match live {
        Some(s) => {
            let state = if s.running { "ÇALIŞIYOR" } else { "DURAKLATILDI" };
            let flow = if s.deep_flow { " · ★ 1.25× Derin Akış" } else { "" };
            println!(
                "VIGIL [{state}] {} · {} · {}{flow} · Saflık %{}",
                s.mode, s.subject, s.display_time, s.purity_percent
            );
        }
        None => {
            let today = Local::now().date_naive();
            println!(
                "VIGIL [BEKLEMEDE] Bugün: {} / {} · Seri: {} gün",
                format_duration_human_tr(journal.today_focus_secs(today)),
                format_duration_human_tr(journal.daily_goal_mins() as u64 * 60),
                journal.streak_days(today)
            );
        }
    }
}

fn run_stats(days: usize) {
    let journal = Journal::load();
    let today = Local::now().date_naive();
    let today_secs = journal.today_focus_secs(today);
    let goal_secs = journal.daily_goal_mins() as u64 * 60;
    let streak = journal.streak_days(today);
    let avg_purity = journal.average_purity_percent(Some(days as u32), today);
    let pct = ((today_secs as f64 / goal_secs.max(1) as f64) * 100.0).round() as u32;

    println!("\x1b[1;33mVIGIL: Çalışma İstatistikleri\x1b[0m");
    println!(
        "Bugün : {} / {} (%{pct})   Seri: {streak} gün   Ort. Saflık: %{avg_purity}",
        format_duration_human_tr(today_secs),
        format_duration_human_tr(goal_secs)
    );
    println!();

    let bars = journal.last_n_days_bars(days.clamp(1, 30), today);
    let max_secs = bars.iter().map(|(_, s)| *s).max().unwrap_or(0).max(1800);
    println!("\x1b[1mSon {} Gün:\x1b[0m", bars.len());
    for (date, secs) in bars {
        let filled = ((secs as f64 / max_secs as f64) * 28.0).round() as usize;
        let bar = "█".repeat(filled);
        let empty = "░".repeat(28usize.saturating_sub(filled));
        println!(
            "  {} {}  \x1b[33m{bar}\x1b[90m{empty}\x1b[0m  {}",
            weekday_short_tr(date.weekday()),
            date.format("%d.%m"),
            format_duration_human_tr(secs)
        );
    }

    let breakdown = journal.subject_breakdown(Some(days as u32), today);
    if !breakdown.is_empty() {
        println!("\n\x1b[1mDers Dağılımı:\x1b[0m");
        for st in breakdown {
            println!(
                "  • {:<18} {} (%{}, {} oturum)",
                st.name,
                format_duration_human_tr(st.total_secs),
                (st.share * 100.0).round() as u32,
                st.sessions
            );
        }
    }
}

fn run_export(format: ExportFormat, out: Option<PathBuf>) {
    let journal = Journal::load();
    let today = Local::now().date_naive();
    let content = match format {
        ExportFormat::Md => journal.render_markdown_report(today),
        ExportFormat::Csv => journal.render_csv(),
    };
    match out {
        Some(path) => match std::fs::write(&path, content) {
            Ok(()) => println!("Rapor yazıldı: {}", path.display()),
            Err(e) => {
                eprintln!("Dosya yazılamadı ({}): {e}", path.display());
                std::process::exit(1);
            }
        },
        None => print!("{content}"),
    }
}
