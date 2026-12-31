use crate::i18n::Lang;
use crate::theme::ThemeId;
use chrono::{Duration, Local, Timelike};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

fn default_target_sessions() -> u32 {
    2
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskItem {
    pub id: u64,
    pub title: String,
    pub done: bool,
    pub focused_minutes: u32,
    #[serde(default)]
    pub color_idx: u8,
    #[serde(default = "default_target_sessions")]
    pub target_sessions: u32,
    #[serde(default)]
    pub completed_sessions: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteItem {
    pub id: u64,
    pub text: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionEntry {
    #[serde(default)]
    pub id: u64,
    pub date: String,
    pub finished_at: String,
    #[serde(default)]
    pub hour: u8,
    pub minutes: u32,
    pub subject: String,
    #[serde(default)]
    pub color_idx: u8,
    #[serde(default)]
    pub task_id: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub lang: Lang,
    pub theme: ThemeId,
    pub focus_min: u32,
    pub short_break_min: u32,
    pub long_break_min: u32,
    pub long_break_interval: u32,
    pub flow_mode: bool,
    pub auto_start: bool,
    pub chime_enabled: bool,
    pub rain_vol: f32,
    pub brown_vol: f32,
    pub room_vol: f32,
    pub sound_muted: bool,
    pub show_panel: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            lang: Lang::Tr,
            theme: ThemeId::Lav,
            focus_min: 25,
            short_break_min: 5,
            long_break_min: 15,
            long_break_interval: 4,
            flow_mode: true,
            auto_start: false,
            chime_enabled: true,
            rain_vol: 0.0,
            brown_vol: 0.0,
            room_vol: 0.0,
            sound_muted: false,
            show_panel: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PersistedState {
    pub settings: AppSettings,
    pub next_id: u64,
    pub tasks: Vec<TaskItem>,
    pub active_task_id: Option<u64>,
    pub notes: Vec<NoteItem>,
    pub sessions: Vec<SessionEntry>,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            settings: AppSettings::default(),
            next_id: 1,
            tasks: Vec::new(),
            active_task_id: None,
            notes: Vec::new(),
            sessions: Vec::new(),
        }
    }
}

pub fn today_key() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn current_clock_hhmm() -> String {
    Local::now().format("%H:%M").to_string()
}

pub fn current_hour() -> u8 {
    Local::now().hour() as u8
}

fn state_path() -> Option<PathBuf> {
    let dirs = ProjectDirs::from("com", "fullfokus", "FullFokus")?;
    Some(dirs.config_dir().join("state_v2.json"))
}

fn legacy_state_path() -> Option<PathBuf> {
    let dirs = ProjectDirs::from("com", "odak", "Odak")?;
    Some(dirs.config_dir().join("state_v2.json"))
}

pub fn load_state() -> PersistedState {
    let primary = state_path();
    let raw = primary
        .as_ref()
        .and_then(|p| fs::read_to_string(p).ok())
        .or_else(|| legacy_state_path().and_then(|p| fs::read_to_string(p).ok()));

    let Some(raw) = raw else {
        return PersistedState::default();
    };

    let mut state: PersistedState = serde_json::from_str(&raw).unwrap_or_default();

    state.settings.focus_min = state.settings.focus_min.clamp(1, 180);
    state.settings.short_break_min = state.settings.short_break_min.clamp(1, 60);
    state.settings.long_break_min = state.settings.long_break_min.clamp(1, 90);
    state.settings.long_break_interval = state.settings.long_break_interval.clamp(2, 10);
    state.settings.rain_vol = state.settings.rain_vol.clamp(0.0, 1.0);
    state.settings.brown_vol = state.settings.brown_vol.clamp(0.0, 1.0);
    state.settings.room_vol = state.settings.room_vol.clamp(0.0, 1.0);

    for task in &mut state.tasks {
        task.target_sessions = task.target_sessions.clamp(1, 20);
        task.color_idx %= 8;
    }

    let cutoff = (Local::now() - Duration::days(400))
        .format("%Y-%m-%d")
        .to_string();
    state.sessions.retain(|s| s.date >= cutoff);

    // Ensure legacy sessions have valid ids/hours/colors
    let mut next = state.next_id.max(1);
    for s in &mut state.sessions {
        if s.id == 0 {
            s.id = next;
            next += 1;
        }
        if s.hour > 23 {
            s.hour = s
                .finished_at
                .split(':')
                .next()
                .and_then(|h| h.parse::<u8>().ok())
                .unwrap_or(12)
                .min(23);
        }
        s.color_idx %= 8;
    }
    state.next_id = next;

    if let Some(id) = state.active_task_id {
        if !state.tasks.iter().any(|t| t.id == id) {
            state.active_task_id = None;
        }
    }

    state
}

pub fn save_state(state: &PersistedState) {
    let Some(path) = state_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = fs::write(path, json);
    }
}
