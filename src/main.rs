mod audio;
mod engine;
mod gui;
mod journal;
mod pixel_scene;
mod theme;
mod tui;

use crate::audio::AudioEngine;
use crate::engine::{ChronometerEngine, format_duration_human};
use crate::journal::{Journal, LiveStatusSnapshot, format_waybar_json, weekday_short};
use crate::theme::Lang;
use chrono::{Datelike, Local};
use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "vigil",
    version,
    about = "Lightweight cross-platform Rust study chronometer with 5 HD pixel-art worlds, Flowmodoro engine, 6-channel procedural DSP sound mixer, and Braille TUI"
)]
struct Cli {
    /// Launch the interactive Braille-dial terminal interface
    #[arg(long)]
    tui: bool,

    /// Override interface language (en or tr)
    #[arg(long, value_enum, global = true)]
    lang: Option<Lang>,

    /// Quick headless check of core subsystems
    #[arg(long, hide = true)]
    smoke_test: bool,

    /// Launch a deterministic demo preset for screenshot/GIF capture
    #[arg(long, value_enum, hide = true)]
    demo_shot: Option<gui::DemoShot>,

    /// Print a headless Braille TUI demo frame as JSON
    #[arg(long, hide = true)]
    demo_tui_json: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch the interactive Braille-dial terminal interface
    Tui,
    /// Print live study status (Waybar/Polybar compatible)
    Status {
        /// Output single-line JSON for Waybar custom modules
        #[arg(long)]
        waybar: bool,
    },
    /// Show study statistics and a daily bar chart in the terminal
    Stats {
        /// Number of recent days to include
        #[arg(long, default_value_t = 7)]
        days: usize,
    },
    /// Export the study journal as Markdown or CSV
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

    let lang_override = cli.lang;

    match cli.command {
        Some(Commands::Tui) => {
            if let Err(e) = tui::run_tui(lang_override) {
                eprintln!("VIGIL TUI error: {e}");
                std::process::exit(1);
            }
        }
        Some(Commands::Status { waybar }) => run_status(waybar, lang_override),
        Some(Commands::Stats { days }) => run_stats(days, lang_override),
        Some(Commands::Export { format, out }) => run_export(format, out, lang_override),
        None if cli.tui => {
            if let Err(e) = tui::run_tui(lang_override) {
                eprintln!("VIGIL TUI error: {e}");
                std::process::exit(1);
            }
        }
        None => {
            if let Err(e) = gui::run_gui_with_demo(cli.demo_shot, lang_override) {
                eprintln!("VIGIL GUI error: {e}");
                std::process::exit(1);
            }
        }
    }
}

fn run_status(waybar: bool, lang_override: Option<Lang>) {
    let journal = Journal::load();
    let lang = lang_override.unwrap_or_else(|| journal.lang());
    let live = LiveStatusSnapshot::read_fresh();
    if waybar {
        println!("{}", format_waybar_json(live.as_ref(), &journal, lang));
        return;
    }
    match live {
        Some(s) => {
            let state = match (lang, s.running) {
                (Lang::En, true) => "RUNNING",
                (Lang::En, false) => "PAUSED",
                (Lang::Tr, true) => "ÇALIŞIYOR",
                (Lang::Tr, false) => "DURAKLATILDI",
            };
            let flow = if s.deep_flow {
                match lang {
                    Lang::En => " · * 1.25x Deep Flow",
                    Lang::Tr => " · * 1.25x Derin Akış",
                }
            } else {
                ""
            };
            let purity_lbl = if lang == Lang::En { "Purity" } else { "Saflık" };
            println!(
                "VIGIL [{state}] {} · {} · {}{flow} · {purity_lbl} {}%",
                s.mode, s.subject, s.display_time, s.purity_percent
            );
        }
        None => {
            let today = Local::now().date_naive();
            match lang {
                Lang::En => println!(
                    "VIGIL [IDLE] Today: {} / {} · Streak: {}d",
                    format_duration_human(journal.today_focus_secs(today), lang),
                    format_duration_human(journal.daily_goal_mins() as u64 * 60, lang),
                    journal.streak_days(today)
                ),
                Lang::Tr => println!(
                    "VIGIL [BEKLEMEDE] Bugün: {} / {} · Seri: {} gün",
                    format_duration_human(journal.today_focus_secs(today), lang),
                    format_duration_human(journal.daily_goal_mins() as u64 * 60, lang),
                    journal.streak_days(today)
                ),
            }
        }
    }
}

fn run_stats(days: usize, lang_override: Option<Lang>) {
    let journal = Journal::load();
    let lang = lang_override.unwrap_or_else(|| journal.lang());
    let today = Local::now().date_naive();
    let today_secs = journal.today_focus_secs(today);
    let goal_secs = journal.daily_goal_mins() as u64 * 60;
    let streak = journal.streak_days(today);
    let avg_purity = journal.average_purity_percent(Some(days as u32), today);
    let pct = ((today_secs as f64 / goal_secs.max(1) as f64) * 100.0).round() as u32;

    if lang == Lang::Tr {
        println!("\x1b[1;33mVIGIL: Çalışma İstatistikleri\x1b[0m");
        println!(
            "Bugün : {} / {} (%{pct})   Seri: {streak} gün   Ort. Saflık: %{avg_purity}",
            format_duration_human(today_secs, lang),
            format_duration_human(goal_secs, lang)
        );
    } else {
        println!("\x1b[1;33mVIGIL: Study Statistics\x1b[0m");
        println!(
            "Today : {} / {} ({pct}%)   Streak: {streak}d   Avg Purity: {avg_purity}%",
            format_duration_human(today_secs, lang),
            format_duration_human(goal_secs, lang)
        );
    }
    println!();

    let bars = journal.last_n_days_bars(days.clamp(1, 30), today);
    let max_secs = bars.iter().map(|(_, s)| *s).max().unwrap_or(0).max(1800);
    if lang == Lang::Tr {
        println!("\x1b[1mSon {} Gün:\x1b[0m", bars.len());
    } else {
        println!("\x1b[1mLast {} Days:\x1b[0m", bars.len());
    }
    for (date, secs) in bars {
        let filled = ((secs as f64 / max_secs as f64) * 28.0).round() as usize;
        let bar = "█".repeat(filled);
        let empty = "░".repeat(28usize.saturating_sub(filled));
        println!(
            "  {} {}  \x1b[33m{bar}\x1b[90m{empty}\x1b[0m  {}",
            weekday_short(date.weekday(), lang),
            date.format("%d.%m"),
            format_duration_human(secs, lang)
        );
    }

    let breakdown = journal.subject_breakdown(Some(days as u32), today);
    if !breakdown.is_empty() {
        println!(
            "\n\x1b[1m{}\x1b[0m",
            if lang == Lang::Tr { "Ders Dağılımı:" } else { "Subject Breakdown:" }
        );
        for st in breakdown {
            if lang == Lang::Tr {
                println!(
                    "  • {:<20} {} (%{}, {} oturum)",
                    st.name,
                    format_duration_human(st.total_secs, lang),
                    (st.share * 100.0).round() as u32,
                    st.sessions
                );
            } else {
                println!(
                    "  • {:<20} {} ({}%, {} sessions)",
                    st.name,
                    format_duration_human(st.total_secs, lang),
                    (st.share * 100.0).round() as u32,
                    st.sessions
                );
            }
        }
    }
}

fn run_export(format: ExportFormat, out: Option<PathBuf>, lang_override: Option<Lang>) {
    let journal = Journal::load();
    let lang = lang_override.unwrap_or_else(|| journal.lang());
    let today = Local::now().date_naive();
    let content = match format {
        ExportFormat::Md => journal.render_markdown_report(today, lang),
        ExportFormat::Csv => journal.render_csv(),
    };
    match out {
        Some(path) => match std::fs::write(&path, content) {
            Ok(()) => println!("Report written: {}", path.display()),
            Err(e) => {
                eprintln!("Failed to write file ({}): {e}", path.display());
                std::process::exit(1);
            }
        },
        None => print!("{content}"),
    }
}
