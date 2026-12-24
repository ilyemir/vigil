use crate::engine::format_duration_human;
use crate::theme::Lang;
use chrono::{DateTime, Datelike, Duration as ChronoDuration, Local, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
use std::process::{Command, Stdio};

/// Subject category with accent color hex string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subject {
    pub id: String,
    pub name: String,
    pub color_hex: String,
}

/// Completed study session persisted in `journal.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudySession {
    pub id: String,
    pub subject_id: String,
    pub subject_name: String,
    pub note: String,
    pub mode_label: String,
    pub duration_secs: u64,
    pub distractions: u32,
    pub purity_percent: u8,
    pub entered_deep_flow: bool,
    pub earned_break_secs: u64,
    pub laps_count: usize,
    pub finished_at: DateTime<Local>,
}

/// RPG knight rank progression earned from total cumulative focus time.
#[derive(Debug, Clone, PartialEq)]
pub struct KnightRank {
    pub level: u32,
    pub title_tr: &'static str,
    pub xp_progress: f32,
    pub next_level_hours: u32,
}

/// Aggregated study stats for a single subject.
#[derive(Debug, Clone, PartialEq)]
pub struct SubjectStat {
    pub name: String,
    pub color_hex: String,
    pub total_secs: u64,
    pub sessions: usize,
    pub share: f32,
}

/// Lightweight study checklist item persisted in `journal.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudyTask {
    pub id: String,
    pub title: String,
    pub done: bool,
}

impl KnightRank {
    pub fn title(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => match self.level {
                1 => "Ember Keeper",
                2 => "Night Wanderer",
                3 => "Camp Sentinel",
                4 => "Iron Will",
                5 => "Star Knight",
                _ => "Arcane Sage",
            },
            Lang::Tr => self.title_tr,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JournalData {
    version: u32,
    daily_goal_mins: u32,
    subjects: Vec<Subject>,
    sessions: Vec<StudySession>,
    #[serde(default)]
    tasks: Vec<StudyTask>,
    #[serde(default)]
    lang: Lang,
}

impl Default for JournalData {
    fn default() -> Self {
        Self {
            version: 3,
            daily_goal_mins: 180,
            subjects: default_subjects(),
            sessions: Vec::new(),
            tasks: Vec::new(),
            lang: Lang::En,
        }
    }
}

pub fn default_subjects() -> Vec<Subject> {
    vec![
        Subject {
            id: "math".into(),
            name: "Mathematics".into(),
            color_hex: "#E08A3C".into(),
        },
        Subject {
            id: "algo".into(),
            name: "Algorithms & Rust".into(),
            color_hex: "#8EC07C".into(),
        },
        Subject {
            id: "phys".into(),
            name: "Physics".into(),
            color_hex: "#7DAEA3".into(),
        },
        Subject {
            id: "read".into(),
            name: "Reading & Notes".into(),
            color_hex: "#D3869B".into(),
        },
        Subject {
            id: "sets".into(),
            name: "Problem Sets".into(),
            color_hex: "#E78A4E".into(),
        },
    ]
}

pub const SUBJECT_PALETTE_ROTATION: [&str; 6] = [
    "#E08A3C", "#8EC07C", "#7DAEA3", "#D3869B", "#F2B84B", "#DF5A49",
];

pub fn default_journal_path() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("vigil").join("journal.json")
}

fn legacy_kadran_journal_path() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("kadran").join("journal.json")
}

pub fn live_status_path() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR")
        && !dir.is_empty()
    {
        return PathBuf::from(dir).join("vigil-live.json");
    }
    std::env::temp_dir().join("vigil-live.json")
}

/// Cross-platform atomic file replace (`fs::rename` fails on Windows if `dst` exists).
fn replace_file_atomic(tmp: &Path, dst: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        if dst.exists() {
            let _ = fs::remove_file(dst);
        }
    }
    fs::rename(tmp, dst)
}

/// Persistent study journal backed by atomic JSON writes.
#[derive(Debug, Clone)]
pub struct Journal {
    path: PathBuf,
    data: JournalData,
}

impl Journal {
    pub fn load() -> Self {
        let primary = default_journal_path();
        if primary.exists() {
            return Self::load_from(primary);
        }
        // Seamless auto-migration from legacy `kadran/journal.json` on first launch.
        let legacy = legacy_kadran_journal_path();
        if legacy.exists() {
            let mut migrated = Self::load_from(&legacy);
            migrated.path = primary;
            return migrated;
        }
        Self::load_from(primary)
    }

    pub fn load_from(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let data = fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<JournalData>(&raw).ok())
            .filter(|d| !d.subjects.is_empty())
            .unwrap_or_default();
        Self { path, data }
    }

    /// Builds a rich in-memory demo journal (never written to the user's real data directory).
    pub fn build_demo_journal(today: NaiveDate) -> Self {
        let subjects = default_subjects();
        let mut sessions = Vec::new();
        let notes = [
            "Calculus Set: Test 3",
            "Divide & Conquer / Dynamic Programming",
            "Electromagnetism: Maxwell Summary",
            "Clean Code Ch. 4 Notes",
            "Practice Exam Review",
            "Integral Volume Problems",
            "Rust Ownership & Lifetimes",
            "Optics Refraction Drills",
        ];

        // Deterministic PRNG so screenshots are reproducible.
        let mut seed: u64 = 0x2026_1224_CAFE_BABEu64;
        let mut next_u64 = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };

        for days_ago in (1..=82).rev() {
            let roll = next_u64() % 100;
            // Ensure a realistic active 6-day streak leading into today.
            let blocks = if days_ago <= 5 {
                2 + (next_u64() % 2) as usize
            } else if roll < 28 {
                0
            } else if roll < 62 {
                1
            } else if roll < 88 {
                2
            } else {
                3
            };
            let date = today - ChronoDuration::days(days_ago);
            for b in 0..blocks {
                let s_idx = (next_u64() as usize + b) % subjects.len();
                let subj = &subjects[s_idx];
                let mins = 25 + (next_u64() % 45);
                let secs = mins * 60;
                let dist = (next_u64() % 3) as u32;
                let purity = crate::engine::focus_purity_percent(secs as f64, dist as usize);
                let hour = 9 + ((b * 4 + (next_u64() % 3) as usize) % 12) as u32;
                let finished_at = date
                    .and_hms_opt(hour, 20, 0)
                    .and_then(|ndt| ndt.and_local_timezone(Local).single())
                    .unwrap_or_else(Local::now);
                sessions.push(StudySession {
                    id: format!("demo-{days_ago}-{b}"),
                    subject_id: subj.id.clone(),
                    subject_name: subj.name.clone(),
                    note: notes[(next_u64() as usize) % notes.len()].into(),
                    mode_label: if b % 2 == 0 {
                        "FLOW 5:1".into()
                    } else {
                        "POMO 50/10".into()
                    },
                    duration_secs: secs,
                    distractions: dist,
                    purity_percent: purity,
                    entered_deep_flow: secs >= 2100,
                    earned_break_secs: secs / 5,
                    laps_count: 1 + (next_u64() % 4) as usize,
                    finished_at,
                });
            }
        }

        // Seed today's completed focus blocks (~2h 18m before the active session).
        let today_blocks = [
            (0usize, 3240u64, "Limits & Continuity Review", "FLOW 5:1", 0u32, 100u8, true),
            (1usize, 2640u64, "Graph Algorithms: Dijkstra", "FLOW 5:1", 1u32, 93u8, true),
            (2usize, 2400u64, "Harmonic Motion Set 2", "POMO 50/10", 1u32, 90u8, false),
        ];
        for (i, (s_idx, secs, note, mode, dist, purity, deep)) in today_blocks.into_iter().enumerate() {
            let subj = &subjects[s_idx];
            let finished_at = today
                .and_hms_opt(10 + (i as u32) * 2, 15, 0)
                .and_then(|ndt| ndt.and_local_timezone(Local).single())
                .unwrap_or_else(Local::now);
            sessions.push(StudySession {
                id: format!("demo-today-{i}"),
                subject_id: subj.id.clone(),
                subject_name: subj.name.clone(),
                note: note.into(),
                mode_label: mode.into(),
                duration_secs: secs,
                distractions: dist,
                purity_percent: purity,
                entered_deep_flow: deep,
                earned_break_secs: secs / 5,
                laps_count: 3,
                finished_at,
            });
        }

        let tasks = vec![
            StudyTask {
                id: "demo-task-1".into(),
                title: "Finish Calculus problem set 4".into(),
                done: false,
            },
            StudyTask {
                id: "demo-task-2".into(),
                title: "Summarize Rust lifetimes chapter".into(),
                done: false,
            },
            StudyTask {
                id: "demo-task-3".into(),
                title: "Electromagnetism formula sheet".into(),
                done: true,
            },
            StudyTask {
                id: "demo-task-4".into(),
                title: "Review mock exam mistakes".into(),
                done: true,
            },
        ];

        let tmp_path = std::env::temp_dir().join("vigil-demo-never-written.json");
        Self {
            path: tmp_path,
            data: JournalData {
                version: 3,
                daily_goal_mins: 180,
                subjects,
                sessions,
                tasks,
                lang: Lang::En,
            },
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.data)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        replace_file_atomic(&tmp, &self.path)?;
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn subjects(&self) -> &[Subject] {
        &self.data.subjects
    }

    pub fn sessions(&self) -> &[StudySession] {
        &self.data.sessions
    }

    pub fn tasks(&self) -> &[StudyTask] {
        &self.data.tasks
    }

    pub fn add_task(&mut self, title: &str) -> Option<StudyTask> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return None;
        }
        let task = StudyTask {
            id: format!("task-{}-{}", self.data.tasks.len(), Local::now().timestamp_millis()),
            title: trimmed.to_string(),
            done: false,
        };
        self.data.tasks.insert(0, task.clone());
        let _ = self.save();
        Some(task)
    }

    pub fn toggle_task(&mut self, id: &str) -> Option<bool> {
        let task = self.data.tasks.iter_mut().find(|t| t.id == id)?;
        task.done = !task.done;
        let done = task.done;
        let _ = self.save();
        Some(done)
    }

    pub fn delete_task(&mut self, id: &str) {
        self.data.tasks.retain(|t| t.id != id);
        let _ = self.save();
    }

    pub fn clear_completed_tasks(&mut self) {
        self.data.tasks.retain(|t| !t.done);
        let _ = self.save();
    }

    pub fn daily_goal_mins(&self) -> u32 {
        self.data.daily_goal_mins
    }

    pub fn set_daily_goal_mins(&mut self, mins: u32) {
        self.data.daily_goal_mins = mins.clamp(15, 960);
    }

    pub fn lang(&self) -> Lang {
        self.data.lang
    }

    pub fn set_lang(&mut self, lang: Lang) {
        self.data.lang = lang;
        let _ = self.save();
    }

    pub fn add_subject(&mut self, name: &str) -> Option<Subject> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return None;
        }
        if let Some(existing) = self
            .data
            .subjects
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(trimmed))
        {
            return Some(existing.clone());
        }
        let idx = self.data.subjects.len();
        let id = format!("subj-{idx}-{}", Local::now().timestamp_millis());
        let color_hex = SUBJECT_PALETTE_ROTATION[idx % SUBJECT_PALETTE_ROTATION.len()].to_string();
        let subj = Subject {
            id,
            name: trimmed.to_string(),
            color_hex,
        };
        self.data.subjects.push(subj.clone());
        Some(subj)
    }

    pub fn record_session(&mut self, session: StudySession) {
        self.data.sessions.push(session);
        let _ = self.save();
    }

    pub fn today_focus_secs(&self, today: NaiveDate) -> u64 {
        self.data
            .sessions
            .iter()
            .filter(|s| s.finished_at.date_naive() == today)
            .map(|s| s.duration_secs)
            .sum()
    }

    pub fn total_focus_secs(&self) -> u64 {
        self.data.sessions.iter().map(|s| s.duration_secs).sum()
    }

    /// Computes cozy RPG knight rank and progress bar toward the next level.
    pub fn knight_rank(&self, extra_secs: u64) -> KnightRank {
        let total_hours = (self.total_focus_secs() + extra_secs) as f32 / 3600.0;
        let tiers: [(u32, &'static str, f32, f32); 6] = [
            (1, "Ateş Yakan", 0.0, 2.0),
            (2, "Gece Yolcusu", 2.0, 6.0),
            (3, "Kamp Nöbetçisi", 6.0, 15.0),
            (4, "Demir İrade", 15.0, 30.0),
            (5, "Yıldız Şövalyesi", 30.0, 60.0),
            (6, "Efsanevi Bilge", 60.0, 120.0),
        ];
        for (level, title_tr, start_h, end_h) in tiers {
            if total_hours < end_h || level == 6 {
                let xp_progress = ((total_hours - start_h) / (end_h - start_h)).clamp(0.0, 1.0);
                return KnightRank {
                    level,
                    title_tr,
                    xp_progress,
                    next_level_hours: end_h as u32,
                };
            }
        }
        KnightRank {
            level: 6,
            title_tr: "Efsanevi Bilge",
            xp_progress: 1.0,
            next_level_hours: 120,
        }
    }

    pub fn week_focus_secs(&self, today: NaiveDate) -> u64 {
        let cutoff = today - ChronoDuration::days(6);
        self.data
            .sessions
            .iter()
            .filter(|s| {
                let d = s.finished_at.date_naive();
                d >= cutoff && d <= today
            })
            .map(|s| s.duration_secs)
            .sum()
    }

    pub fn average_purity_percent(&self, days: Option<u32>, today: NaiveDate) -> u8 {
        let cutoff = days.map(|d| today - ChronoDuration::days(d.saturating_sub(1) as i64));
        let filtered: Vec<&StudySession> = self
            .data
            .sessions
            .iter()
            .filter(|s| match cutoff {
                Some(c) => {
                    let d = s.finished_at.date_naive();
                    d >= c && d <= today
                }
                None => true,
            })
            .collect();
        if filtered.is_empty() {
            return 100;
        }
        let sum: u64 = filtered.iter().map(|s| s.purity_percent as u64).sum();
        (sum / filtered.len() as u64).clamp(0, 100) as u8
    }

    /// Consecutive days (ending today or yesterday) with at least 5 minutes studied.
    pub fn streak_days(&self, today: NaiveDate) -> u32 {
        let mut by_day: HashMap<NaiveDate, u64> = HashMap::new();
        for s in &self.data.sessions {
            *by_day.entry(s.finished_at.date_naive()).or_insert(0) += s.duration_secs;
        }
        let qualifies = |d: NaiveDate| by_day.get(&d).copied().unwrap_or(0) >= 300;
        let mut cursor = if qualifies(today) {
            today
        } else if qualifies(today - ChronoDuration::days(1)) {
            today - ChronoDuration::days(1)
        } else {
            return 0;
        };
        let mut streak = 0u32;
        while qualifies(cursor) {
            streak += 1;
            cursor -= ChronoDuration::days(1);
        }
        streak
    }

    /// Exact 12×7 chronological grid aligned to Monday..Sunday rows (84 slots ending on current week's Sunday).
    pub fn last_84_days_heatmap(&self, today: NaiveDate) -> Vec<(NaiveDate, u64)> {
        let mut by_day: HashMap<NaiveDate, u64> = HashMap::new();
        for s in &self.data.sessions {
            *by_day.entry(s.finished_at.date_naive()).or_insert(0) += s.duration_secs;
        }
        let days_from_monday = today.weekday().num_days_from_monday() as i64;
        let this_week_monday = today - ChronoDuration::days(days_from_monday);
        let start = this_week_monday - ChronoDuration::days(11 * 7);
        (0..84)
            .map(|i| {
                let d = start + ChronoDuration::days(i);
                let secs = if d <= today {
                    by_day.get(&d).copied().unwrap_or(0)
                } else {
                    0
                };
                (d, secs)
            })
            .collect()
    }

    pub fn last_n_days_bars(&self, n: usize, today: NaiveDate) -> Vec<(NaiveDate, u64)> {
        let mut by_day: HashMap<NaiveDate, u64> = HashMap::new();
        for s in &self.data.sessions {
            *by_day.entry(s.finished_at.date_naive()).or_insert(0) += s.duration_secs;
        }
        let count = n.max(1) as i64;
        ((1 - count)..=0)
            .map(|offset| {
                let d = today + ChronoDuration::days(offset);
                (d, by_day.get(&d).copied().unwrap_or(0))
            })
            .collect()
    }

    pub fn subject_breakdown(&self, days: Option<u32>, today: NaiveDate) -> Vec<SubjectStat> {
        let cutoff = days.map(|d| today - ChronoDuration::days(d.saturating_sub(1) as i64));
        let mut colors: HashMap<String, String> = HashMap::new();
        for s in &self.data.subjects {
            colors.insert(s.name.clone(), s.color_hex.clone());
        }
        let mut acc: HashMap<String, (u64, usize)> = HashMap::new();
        let mut grand_total = 0u64;
        for s in &self.data.sessions {
            if let Some(c) = cutoff {
                let d = s.finished_at.date_naive();
                if d < c || d > today {
                    continue;
                }
            }
            let entry = acc.entry(s.subject_name.clone()).or_insert((0, 0));
            entry.0 += s.duration_secs;
            entry.1 += 1;
            grand_total += s.duration_secs;
        }
        if grand_total == 0 {
            return Vec::new();
        }
        let mut out: Vec<SubjectStat> = acc
            .into_iter()
            .map(|(name, (total_secs, sessions))| SubjectStat {
                color_hex: colors
                    .get(&name)
                    .cloned()
                    .unwrap_or_else(|| "#E08A3C".into()),
                name,
                total_secs,
                sessions,
                share: total_secs as f32 / grand_total as f32,
            })
            .collect();
        out.sort_by_key(|a| std::cmp::Reverse(a.total_secs));
        out
    }

    pub fn render_markdown_report(&self, today: NaiveDate, lang: Lang) -> String {
        let today_secs = self.today_focus_secs(today);
        let week_secs = self.week_focus_secs(today);
        let streak = self.streak_days(today);
        let avg_purity = self.average_purity_percent(Some(7), today);
        let breakdown = self.subject_breakdown(Some(30), today);
        let en = lang == Lang::En;

        let mut md = String::new();
        if en {
            md.push_str(&format!("# VIGIL Study Report: {today}\n\n"));
            md.push_str(&format!(
                "- **Today:** {} / Goal: {}\n",
                format_duration_human(today_secs, lang),
                format_duration_human(self.daily_goal_mins() as u64 * 60, lang)
            ));
            md.push_str(&format!(
                "- **Last 7 Days:** {}\n",
                format_duration_human(week_secs, lang)
            ));
            md.push_str(&format!("- **Streak:** {streak}d\n"));
            md.push_str(&format!("- **Avg Purity (7d):** {avg_purity}%\n\n"));
            md.push_str("## Subject Breakdown (Last 30 Days)\n\n");
            if breakdown.is_empty() {
                md.push_str("_No study sessions recorded yet._\n\n");
            } else {
                md.push_str("| Subject | Time | Share | Sessions |\n|---|---:|---:|---:|\n");
                for st in &breakdown {
                    md.push_str(&format!(
                        "| {} | {} | {}% | {} |\n",
                        st.name,
                        format_duration_human(st.total_secs, lang),
                        (st.share * 100.0).round() as u32,
                        st.sessions
                    ));
                }
                md.push('\n');
            }
            md.push_str("## Recent Sessions\n\n");
            let recent: Vec<&StudySession> = self.data.sessions.iter().rev().take(20).collect();
            if recent.is_empty() {
                md.push_str("_No records._\n");
            } else {
                md.push_str("| Date | Subject | Mode | Duration | Purity | Note |\n|---|---|---|---:|---:|---|\n");
                for s in recent {
                    let flow = if s.entered_deep_flow { " *" } else { "" };
                    let note = s.note.replace('|', "/");
                    md.push_str(&format!(
                        "| {} | {} | {} | {}{} | {}% | {} |\n",
                        s.finished_at.format("%Y-%m-%d %H:%M"),
                        s.subject_name,
                        s.mode_label,
                        format_duration_human(s.duration_secs, lang),
                        flow,
                        s.purity_percent,
                        note
                    ));
                }
            }
        } else {
            md.push_str(&format!("# VIGIL Çalışma Raporu: {today}\n\n"));
            md.push_str(&format!(
                "- **Bugün:** {} / Hedef: {}\n",
                format_duration_human(today_secs, lang),
                format_duration_human(self.daily_goal_mins() as u64 * 60, lang)
            ));
            md.push_str(&format!(
                "- **Son 7 Gün:** {}\n",
                format_duration_human(week_secs, lang)
            ));
            md.push_str(&format!("- **Seri:** {streak} gün\n"));
            md.push_str(&format!("- **Ort. Odak Saflığı (7g):** %{avg_purity}\n\n"));
            md.push_str("## Ders Dağılımı (Son 30 Gün)\n\n");
            if breakdown.is_empty() {
                md.push_str("_Henüz kayıtlı çalışma oturumu yok._\n\n");
            } else {
                md.push_str("| Ders | Süre | Pay | Oturum |\n|---|---:|---:|---:|\n");
                for st in &breakdown {
                    md.push_str(&format!(
                        "| {} | {} | %{} | {} |\n",
                        st.name,
                        format_duration_human(st.total_secs, lang),
                        (st.share * 100.0).round() as u32,
                        st.sessions
                    ));
                }
                md.push('\n');
            }
            md.push_str("## Son Oturumlar\n\n");
            let recent: Vec<&StudySession> = self.data.sessions.iter().rev().take(20).collect();
            if recent.is_empty() {
                md.push_str("_Kayıt yok._\n");
            } else {
                md.push_str("| Tarih | Ders | Mod | Süre | Saflık | Not |\n|---|---|---|---:|---:|---|\n");
                for s in recent {
                    let flow = if s.entered_deep_flow { " *" } else { "" };
                    let note = s.note.replace('|', "/");
                    md.push_str(&format!(
                        "| {} | {} | {} | {}{} | %{} | {} |\n",
                        s.finished_at.format("%Y-%m-%d %H:%M"),
                        s.subject_name,
                        s.mode_label,
                        format_duration_human(s.duration_secs, lang),
                        flow,
                        s.purity_percent,
                        note
                    ));
                }
            }
        }
        md
    }

    pub fn render_csv(&self) -> String {
        let mut out = String::from(
            "tarih,ders,mod,sure_sn,dikkat_dagilmasi,saflik_yuzde,derin_akis,kazanilan_mola_sn,tur_sayisi,not\n",
        );
        for s in &self.data.sessions {
            let escaped_subj = csv_escape(&s.subject_name);
            let escaped_note = csv_escape(&s.note);
            out.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{}\n",
                s.finished_at.to_rfc3339(),
                escaped_subj,
                csv_escape(&s.mode_label),
                s.duration_secs,
                s.distractions,
                s.purity_percent,
                s.entered_deep_flow,
                s.earned_break_secs,
                s.laps_count,
                escaped_note
            ));
        }
        out
    }
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Runtime IPC status snapshot written to `$XDG_RUNTIME_DIR/vigil-live.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveStatusSnapshot {
    pub active: bool,
    pub running: bool,
    pub phase: String,
    pub mode: String,
    pub subject: String,
    pub note: String,
    pub display_time: String,
    pub elapsed_secs: u64,
    pub earned_break_secs: u64,
    pub purity_percent: u8,
    pub deep_flow: bool,
    pub updated_unix: i64,
}

impl LiveStatusSnapshot {
    pub fn write_atomic(&self) {
        let path = live_status_path();
        let tmp = path.with_extension("json.tmp");
        if let Ok(json) = serde_json::to_string(self)
            && fs::write(&tmp, json).is_ok()
        {
            let _ = replace_file_atomic(&tmp, &path);
        }
    }

    pub fn clear_inactive() {
        let snap = Self {
            active: false,
            running: false,
            phase: "FOCUS".into(),
            mode: "OFF".into(),
            subject: String::new(),
            note: String::new(),
            display_time: "00:00".into(),
            elapsed_secs: 0,
            earned_break_secs: 0,
            purity_percent: 100,
            deep_flow: false,
            updated_unix: Local::now().timestamp(),
        };
        snap.write_atomic();
    }

    pub fn read_fresh() -> Option<Self> {
        let raw = fs::read_to_string(live_status_path()).ok()?;
        let snap: Self = serde_json::from_str(&raw).ok()?;
        if !snap.active {
            return None;
        }
        let now = Local::now().timestamp();
        if snap.running && (now - snap.updated_unix) > 10 {
            return None;
        }
        Some(snap)
    }
}

/// Formats localized weekday short label (`Mon`..`Sun` or `Pzt`..`Paz`).
pub fn weekday_short(wd: Weekday, lang: Lang) -> &'static str {
    match lang {
        Lang::En => match wd {
            Weekday::Mon => "Mon",
            Weekday::Tue => "Tue",
            Weekday::Wed => "Wed",
            Weekday::Thu => "Thu",
            Weekday::Fri => "Fri",
            Weekday::Sat => "Sat",
            Weekday::Sun => "Sun",
        },
        Lang::Tr => match wd {
            Weekday::Mon => "Pzt",
            Weekday::Tue => "Sal",
            Weekday::Wed => "Çar",
            Weekday::Thu => "Per",
            Weekday::Fri => "Cum",
            Weekday::Sat => "Cmt",
            Weekday::Sun => "Paz",
        },
    }
}

/// Produces drop-in Waybar custom-module JSON.
pub fn format_waybar_json(
    snapshot: Option<&LiveStatusSnapshot>,
    journal: &Journal,
    lang: Lang,
) -> String {
    let today = Local::now().date_naive();
    let today_secs = journal.today_focus_secs(today);
    let streak = journal.streak_days(today);
    let en = lang == Lang::En;

    let (text, alt, class, tooltip) = match snapshot {
        Some(s) if s.active => {
            let is_brk = s.phase.contains("BREAK") || s.phase.contains("MOLA");
            let prefix = if is_brk {
                if en { "BREAK" } else { "MOLA" }
            } else if s.deep_flow {
                "*"
            } else if s.running {
                "●"
            } else {
                "‖"
            };
            let class = if is_brk {
                "break"
            } else if s.deep_flow {
                "deep-flow"
            } else if s.running {
                "running"
            } else {
                "paused"
            };
            let text = format!("{prefix} {}", s.display_time);
            let mut tip = if en {
                format!("VIGIL: {} ({})\nSubject: {}", s.mode, s.phase, s.subject)
            } else {
                format!("VIGIL: {} ({})\nDers: {}", s.mode, s.phase, s.subject)
            };
            if !s.note.is_empty() {
                tip.push_str(&format!("\n{}: {}", if en { "Note" } else { "Not" }, s.note));
            }
            if s.earned_break_secs > 0 {
                tip.push_str(&format!(
                    "\n{}: +{}",
                    if en { "Earned Break" } else { "Kazanılan Mola" },
                    format_duration_human(s.earned_break_secs, lang)
                ));
            }
            if en {
                tip.push_str(&format!(
                    "\nPurity: {}%\nToday: {} · Streak: {}d",
                    s.purity_percent,
                    format_duration_human(today_secs, lang),
                    streak
                ));
            } else {
                tip.push_str(&format!(
                    "\nOdak Saflığı: %{}\nBugün: {} · Seri: {}g",
                    s.purity_percent,
                    format_duration_human(today_secs, lang),
                    streak
                ));
            }
            (text, class, class, tip)
        }
        _ => {
            let text = format!("VIGIL {}", format_duration_human(today_secs, lang));
            let tip = if en {
                format!(
                    "VIGIL (Idle)\nToday: {} / {}\nStreak: {}d",
                    format_duration_human(today_secs, lang),
                    format_duration_human(journal.daily_goal_mins() as u64 * 60, lang),
                    streak
                )
            } else {
                format!(
                    "VIGIL (Beklemede)\nBugün: {} / {}\nSeri: {} gün",
                    format_duration_human(today_secs, lang),
                    format_duration_human(journal.daily_goal_mins() as u64 * 60, lang),
                    streak
                )
            };
            (text, "idle", "idle", tip)
        }
    };

    serde_json::json!({
        "text": text,
        "alt": alt,
        "class": class,
        "tooltip": tooltip,
    })
    .to_string()
}

/// Sends a non-blocking cross-platform desktop notification (Linux, macOS, Windows).
pub fn notify_desktop(summary: &str, body: &str) {
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("notify-send")
            .args(["--app-name=Vigil", summary, body])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let script = format!(
            "display notification \"{}\" with title \"VIGIL\" subtitle \"{}\"",
            esc(body),
            esc(summary)
        );
        let _ = Command::new("osascript")
            .args(["-e", &script])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let esc = |s: &str| s.replace('\'', "''");
        let ps = format!(
            "Add-Type -AssemblyName System.Windows.Forms; $n = New-Object System.Windows.Forms.NotifyIcon; $n.Icon = [System.Drawing.SystemIcons]::Information; $n.Visible = $true; $n.ShowBalloonTip(3500, '{}', '{}', 'Info'); Start-Sleep -Seconds 4; $n.Dispose()",
            esc(summary),
            esc(body)
        );
        let _ = Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "vigil_test_{}_{}_{}.json",
            name,
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap_or(0)
        ))
    }

    #[test]
    fn journal_atomic_roundtrip_and_analytics() {
        let path = temp_path("roundtrip");
        let mut j = Journal::load_from(&path);
        assert_eq!(j.subjects().len(), 5);

        let today = Local::now().date_naive();
        let make_session = |days_ago: i64, secs: u64, subj: &str, purity: u8, deep: bool| {
            let dt = Local::now() - ChronoDuration::days(days_ago);
            StudySession {
                id: format!("s-{days_ago}-{secs}"),
                subject_id: "mat".into(),
                subject_name: subj.into(),
                note: "Türev çalışması, fasikül".into(),
                mode_label: "AKIŞ 5:1".into(),
                duration_secs: secs,
                distractions: 1,
                purity_percent: purity,
                entered_deep_flow: deep,
                earned_break_secs: secs / 5,
                laps_count: 2,
                finished_at: dt,
            }
        };

        j.record_session(make_session(0, 2400, "Matematik", 94, true));
        j.record_session(make_session(1, 1800, "Fizik", 88, false));
        j.record_session(make_session(2, 600, "Matematik", 100, false));
        let t1 = j.add_task("Test görevi 1").unwrap();
        let t2 = j.add_task("Test görevi 2").unwrap();
        assert_eq!(j.toggle_task(&t1.id), Some(true));
        j.set_daily_goal_mins(200);
        j.save().unwrap();

        let mut loaded = Journal::load_from(&path);
        assert_eq!(loaded.daily_goal_mins(), 200);
        assert_eq!(loaded.today_focus_secs(today), 2400);
        assert_eq!(loaded.week_focus_secs(today), 4800);
        assert_eq!(loaded.streak_days(today), 3);
        assert_eq!(loaded.tasks().len(), 2);
        loaded.clear_completed_tasks();
        assert_eq!(loaded.tasks().len(), 1);
        assert_eq!(loaded.tasks()[0].id, t2.id);

        let heatmap = loaded.last_84_days_heatmap(today);
        assert_eq!(heatmap.len(), 84);
        assert_eq!(heatmap.iter().map(|(_, s)| *s).sum::<u64>(), 4800);

        let md = loaded.render_markdown_report(today, Lang::En);
        assert!(md.contains("VIGIL Study Report"));
        assert!(md.contains("Matematik"));

        let csv = loaded.render_csv();
        assert!(csv.contains("\"Türev çalışması, fasikül\""));

        let snap = LiveStatusSnapshot {
            active: true,
            running: true,
            phase: "FOCUS".into(),
            mode: "FLOW 5:1".into(),
            subject: "Mathematics".into(),
            note: "Test 4".into(),
            display_time: "42:10".into(),
            elapsed_secs: 2530,
            earned_break_secs: 528,
            purity_percent: 94,
            deep_flow: true,
            updated_unix: Local::now().timestamp(),
        };
        let waybar = format_waybar_json(Some(&snap), &loaded, Lang::En);
        let parsed: serde_json::Value = serde_json::from_str(&waybar).unwrap();
        assert_eq!(parsed["class"], "deep-flow");
        assert!(parsed["text"].as_str().unwrap().contains("42:10"));

        let _ = fs::remove_file(&path);
    }
}
