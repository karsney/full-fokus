#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod i18n;
mod icon;
mod notify;
mod storage;
mod theme;
mod widgets;

use audio::{AudioEngine, MixerLevels};
use chrono::{Datelike, Duration as ChronoDuration, Local, NaiveDate};
use i18n::{Lang, Strings};
use iced::alignment::{Horizontal, Vertical};
use iced::font::{Font, Weight};
use iced::keyboard::{self, key::Named, Key};
use iced::widget::{
    button, canvas, column, container, mouse_area, row, scrollable, slider, stack, text,
    text_input, toggler, Space,
};
use iced::{window, Color, Element, Length, Size, Subscription, Task, Theme};
use icon::{BrandMark, Glyph, GlyphIcon};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use storage::{
    current_clock_hhmm, current_hour, load_state, save_state, today_key, AppSettings, NoteItem,
    PersistedState, SessionEntry, TaskItem,
};
use theme::{subject_color, ThemeId, SUBJECT_COUNT};
use widgets::analytics_chart::{AnalyticsChart, ChartBucket, ChartSegment};
use widgets::dial::FocusDial;

const MAIN_SIZE: Size = Size::new(1120.0, 740.0);
const MINI_SIZE: Size = Size::new(368.0, 86.0);
const PANEL_WIDTH: f32 = 352.0;
const PANEL_GAP: f32 = 22.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Focus,
    ShortBreak,
    LongBreak,
}

impl Mode {
    const ALL: [Mode; 3] = [Mode::Focus, Mode::ShortBreak, Mode::LongBreak];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    Focus,
    Stats,
    Sound,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PanelTab {
    Tasks,
    Notes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TaskFilter {
    All,
    Active,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatsPeriod {
    Day,
    Week,
    Month,
    Year,
}

impl StatsPeriod {
    const ALL: [StatsPeriod; 4] = [
        StatsPeriod::Day,
        StatsPeriod::Week,
        StatsPeriod::Month,
        StatsPeriod::Year,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConfirmAction {
    ResetTimer,
    ClearPeriodSessions,
    ClearDoneTasks,
}

struct Toast {
    message: String,
    dot_color: Option<Color>,
    created_at: Instant,
}

#[derive(Debug, Clone)]
enum Message {
    WindowId(Option<window::Id>),
    DragWindow,
    MinimizeWindow,
    ToggleMaximizeWindow,
    CloseWindow,
    ToggleMini,

    Tick,
    ToastTick,
    DismissToast,
    EscapePressed,

    SetMode(Mode),
    ToggleView(View),
    CloseOverlay,
    TogglePanel,
    SetPanelTab(PanelTab),

    ToggleRun,
    RequestReset,
    Skip,
    FinishFlowAndBreak,

    ConfirmDialog,
    CancelDialog,

    SetStatsPeriod(StatsPeriod),
    ShiftStatsAnchor(i32),
    RequestClearPeriod,

    TaskInputChanged(String),
    SetDraftColor(u8),
    AdjustDraftTarget(i32),
    SetTaskFilter(TaskFilter),
    AddTask,
    SelectTask(u64),
    ToggleTaskDone(u64),
    RemoveTask(u64),
    RequestClearDoneTasks,

    NoteInputChanged(String),
    AddNote,
    TogglePinNote(u64),
    PromoteNoteToTask(u64),
    RemoveNote(u64),

    SetRain(f32),
    SetBrown(f32),
    SetRoom(f32),
    ToggleMute,
    SoundPreset(f32, f32, f32),
    ToggleDnd(bool),

    SetLang(Lang),
    SetTheme(ThemeId),
    ApplyPreset(u32, u32, u32),
    AdjustFocus(i32),
    AdjustShortBreak(i32),
    AdjustLongBreak(i32),
    AdjustInterval(i32),
    ToggleFlowMode(bool),
    ToggleAutoStart(bool),
    ToggleChime(bool),
}

struct FullFokusApp {
    window_id: Option<window::Id>,
    mini_mode: bool,
    settings: AppSettings,
    next_id: u64,
    tasks: Vec<TaskItem>,
    active_task_id: Option<u64>,
    task_draft: String,
    draft_color_idx: u8,
    draft_target: u32,
    task_filter: TaskFilter,
    notes: Vec<NoteItem>,
    note_draft: String,
    sessions: Vec<SessionEntry>,

    mode: Mode,
    view: View,
    panel_tab: PanelTab,
    stats_period: StatsPeriod,
    stats_anchor: NaiveDate,

    is_running: bool,
    in_overrun: bool,
    remaining_secs: f64,
    overrun_secs: f64,
    last_tick: Option<Instant>,

    // Live session tracking so pausing / early exit saves elapsed minutes cleanly
    active_session_id: Option<u64>,
    session_elapsed_secs: f64,
    session_logged_minutes: u32,
    session_counted: bool,

    confirm: Option<ConfirmAction>,
    toast: Option<Toast>,
    dnd_active: bool,
    dnd_guard: notify::WindowsNotificationGuard,
    audio: AudioEngine,
}

impl FullFokusApp {
    fn new() -> Self {
        notify::WindowsNotificationGuard::recover_if_needed();
        let state = load_state();
        let initial_secs = state.settings.focus_min as f64 * 60.0;
        let next_color = (state.tasks.len() % SUBJECT_COUNT) as u8;
        let audio = AudioEngine::new(MixerLevels {
            rain: state.settings.rain_vol,
            brown: state.settings.brown_vol,
            room: state.settings.room_vol,
            muted: state.settings.sound_muted,
        });

        Self {
            window_id: None,
            mini_mode: false,
            settings: state.settings,
            next_id: state.next_id.max(1),
            tasks: state.tasks,
            active_task_id: state.active_task_id,
            task_draft: String::new(),
            draft_color_idx: next_color,
            draft_target: 2,
            task_filter: TaskFilter::All,
            notes: state.notes,
            note_draft: String::new(),
            sessions: state.sessions,
            mode: Mode::Focus,
            view: View::Focus,
            panel_tab: PanelTab::Tasks,
            stats_period: StatsPeriod::Week,
            stats_anchor: Local::now().date_naive(),
            is_running: false,
            in_overrun: false,
            remaining_secs: initial_secs,
            overrun_secs: 0.0,
            last_tick: None,
            active_session_id: None,
            session_elapsed_secs: 0.0,
            session_logged_minutes: 0,
            session_counted: false,
            confirm: None,
            toast: None,
            dnd_active: false,
            dnd_guard: notify::WindowsNotificationGuard::new(),
            audio,
        }
    }

    fn title(&self) -> String {
        if self.is_running {
            format!("{} Full Föküs", self.formatted_time())
        } else {
            "Full Föküs".to_string()
        }
    }

    fn theme(&self) -> Theme {
        self.settings.theme.to_iced_theme()
    }

    fn formatted_time(&self) -> String {
        if self.in_overrun {
            format!("+{}", format_mmss(self.overrun_secs))
        } else {
            format_mmss(self.remaining_secs)
        }
    }

    fn mode_duration_secs(&self, mode: Mode) -> f64 {
        let mins = match mode {
            Mode::Focus => self.settings.focus_min,
            Mode::ShortBreak => self.settings.short_break_min,
            Mode::LongBreak => self.settings.long_break_min,
        };
        mins as f64 * 60.0
    }

    fn active_task(&self) -> Option<&TaskItem> {
        let id = self.active_task_id?;
        self.tasks.iter().find(|t| t.id == id)
    }

    fn today_sessions(&self) -> Vec<&SessionEntry> {
        let today = today_key();
        self.sessions.iter().filter(|s| s.date == today).collect()
    }

    fn persist(&self) {
        save_state(&PersistedState {
            settings: self.settings.clone(),
            next_id: self.next_id,
            tasks: self.tasks.clone(),
            active_task_id: self.active_task_id,
            notes: self.notes.clone(),
            sessions: self.sessions.clone(),
        });
    }

    fn sync_audio(&self) {
        self.audio.update_levels(
            self.settings.rain_vol,
            self.settings.brown_vol,
            self.settings.room_vol,
            self.settings.sound_muted,
        );
    }

    fn show_toast(&mut self, msg: impl Into<String>, color: Option<Color>) {
        self.toast = Some(Toast {
            message: msg.into(),
            dot_color: color,
            created_at: Instant::now(),
        });
    }

    fn clear_live_session_tracker(&mut self) {
        self.active_session_id = None;
        self.session_elapsed_secs = 0.0;
        self.session_logged_minutes = 0;
        self.session_counted = false;
    }

    /// Commits elapsed focus minutes into a single upserted SessionEntry so
    /// pausing and resuming never creates duplicate rows or loses real study time.
    /// Returns the newly added delta minutes (0 if nothing new was saved).
    fn commit_live_session(&mut self, mark_session_complete: bool) -> u32 {
        let s = self.settings.lang.strings();
        let total_min = if mark_session_complete && self.session_elapsed_secs >= 30.0 {
            ((self.session_elapsed_secs / 60.0).round() as u32).max(1)
        } else {
            (self.session_elapsed_secs / 60.0).floor() as u32
        };

        if total_min == 0 {
            return 0;
        }

        let delta = total_min.saturating_sub(self.session_logged_minutes);
        let should_count = mark_session_complete && !self.session_counted;
        if delta == 0 && !should_count {
            return 0;
        }

        let (subject, color_idx, task_id) = match self.active_task() {
            Some(t) => (t.title.clone(), t.color_idx, Some(t.id)),
            None => (s.unnamed.to_string(), 7u8, None),
        };

        if let Some(sid) = self.active_session_id {
            if let Some(entry) = self.sessions.iter_mut().find(|e| e.id == sid) {
                entry.minutes = total_min;
                entry.finished_at = current_clock_hhmm();
                entry.hour = current_hour();
            } else {
                self.sessions.push(SessionEntry {
                    id: sid,
                    date: today_key(),
                    finished_at: current_clock_hhmm(),
                    hour: current_hour(),
                    minutes: total_min,
                    subject,
                    color_idx,
                    task_id,
                });
            }
        } else {
            let sid = self.next_id;
            self.next_id += 1;
            self.active_session_id = Some(sid);
            self.sessions.push(SessionEntry {
                id: sid,
                date: today_key(),
                finished_at: current_clock_hhmm(),
                hour: current_hour(),
                minutes: total_min,
                subject,
                color_idx,
                task_id,
            });
        }

        if let Some(tid) = task_id {
            if let Some(task) = self.tasks.iter_mut().find(|t| t.id == tid) {
                if delta > 0 {
                    task.focused_minutes = task.focused_minutes.saturating_add(delta);
                }
                if should_count {
                    task.completed_sessions = task.completed_sessions.saturating_add(1);
                }
            }
        }

        self.session_logged_minutes = total_min;
        if should_count {
            self.session_counted = true;
        }
        self.persist();
        delta
    }

    fn next_mode_after_focus(&self) -> Mode {
        let today_count = self.today_sessions().len() as u32;
        if today_count > 0 && today_count % self.settings.long_break_interval == 0 {
            Mode::LongBreak
        } else {
            Mode::ShortBreak
        }
    }

    fn finish_normal_phase(&mut self, natural: bool) {
        let s = self.settings.lang.strings();
        let is_dark = self.settings.theme.palette().is_dark;
        let saved_color = self
            .active_task()
            .map(|t| subject_color(t.color_idx, is_dark));
        let saved_name = self
            .active_task()
            .map(|t| t.title.clone())
            .unwrap_or_else(|| s.unnamed.to_string());

        if self.mode == Mode::Focus {
            if natural {
                self.session_elapsed_secs = self.session_elapsed_secs.max(self.mode_duration_secs(Mode::Focus));
                self.commit_live_session(true);
                let mins = self.session_logged_minutes;
                self.show_toast(format!("{saved_name}  {mins} {} {}", s.min_unit, s.toast_saved), saved_color);
            } else {
                let delta = self.commit_live_session(false);
                if delta > 0 {
                    let mins = self.session_logged_minutes;
                    self.show_toast(format!("{saved_name}  {mins} {} {}", s.min_unit, s.toast_saved), saved_color);
                }
            }
            self.clear_live_session_tracker();
        }

        self.is_running = false;
        self.in_overrun = false;
        self.overrun_secs = 0.0;
        self.last_tick = None;

        if natural && self.settings.chime_enabled {
            self.audio.play_chime();
        }

        let next = if self.mode == Mode::Focus {
            self.next_mode_after_focus()
        } else {
            Mode::Focus
        };
        self.mode = next;
        self.remaining_secs = self.mode_duration_secs(next);

        if natural && self.settings.auto_start {
            self.is_running = true;
            self.last_tick = Some(Instant::now());
        }
    }

    fn period_date_range(&self) -> (NaiveDate, NaiveDate) {
        let a = self.stats_anchor;
        match self.stats_period {
            StatsPeriod::Day => (a, a),
            StatsPeriod::Week => {
                let offset = a.weekday().num_days_from_monday() as i64;
                let start = a - ChronoDuration::days(offset);
                let end = start + ChronoDuration::days(6);
                (start, end)
            }
            StatsPeriod::Month => {
                let start = NaiveDate::from_ymd_opt(a.year(), a.month(), 1).unwrap_or(a);
                let next_month = if a.month() == 12 {
                    NaiveDate::from_ymd_opt(a.year() + 1, 1, 1)
                } else {
                    NaiveDate::from_ymd_opt(a.year(), a.month() + 1, 1)
                }
                .unwrap_or(a);
                let end = next_month - ChronoDuration::days(1);
                (start, end)
            }
            StatsPeriod::Year => {
                let start = NaiveDate::from_ymd_opt(a.year(), 1, 1).unwrap_or(a);
                let end = NaiveDate::from_ymd_opt(a.year(), 12, 31).unwrap_or(a);
                (start, end)
            }
        }
    }

    fn period_sessions(&self) -> Vec<&SessionEntry> {
        let (start, end) = self.period_date_range();
        let sk = start.format("%Y-%m-%d").to_string();
        let ek = end.format("%Y-%m-%d").to_string();
        self.sessions
            .iter()
            .filter(|e| e.date >= sk && e.date <= ek)
            .collect()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let s = self.settings.lang.strings();
        let is_dark = self.settings.theme.palette().is_dark;

        match message {
            Message::WindowId(id) => {
                self.window_id = id;
                if let (Some(wid), Some(ic)) = (id, icon::window_icon_for(self.settings.theme)) {
                    return window::change_icon(wid, ic);
                }
            }
            Message::DragWindow => {
                if let Some(id) = self.window_id {
                    return window::drag(id);
                }
            }
            Message::MinimizeWindow => {
                if let Some(id) = self.window_id {
                    return window::minimize(id, true);
                }
            }
            Message::ToggleMaximizeWindow => {
                if let Some(id) = self.window_id {
                    return window::toggle_maximize(id);
                }
            }
            Message::CloseWindow => {
                if self.mode == Mode::Focus {
                    self.commit_live_session(false);
                }
                let _ = self.dnd_guard.set_muted(false);
                self.dnd_active = false;
                if let Some(id) = self.window_id {
                    return window::close(id);
                }
            }
            Message::ToggleMini => {
                self.mini_mode = !self.mini_mode;
                if let Some(id) = self.window_id {
                    let (target_size, level) = if self.mini_mode {
                        (MINI_SIZE, window::Level::AlwaysOnTop)
                    } else {
                        (MAIN_SIZE, window::Level::Normal)
                    };
                    return Task::batch([
                        window::change_level(id, level),
                        window::resize(id, target_size),
                    ]);
                }
            }
            Message::Tick => {
                if !self.is_running {
                    return Task::none();
                }
                let now = Instant::now();
                let elapsed = self
                    .last_tick
                    .map(|p| now.duration_since(p).as_secs_f64())
                    .unwrap_or(0.0);
                self.last_tick = Some(now);

                if self.mode == Mode::Focus {
                    self.session_elapsed_secs += elapsed;
                }

                if self.in_overrun {
                    self.overrun_secs += elapsed;
                } else {
                    self.remaining_secs -= elapsed;
                    if self.remaining_secs <= 0.0 {
                        if self.mode == Mode::Focus && self.settings.flow_mode {
                            self.in_overrun = true;
                            self.overrun_secs = (-self.remaining_secs).max(0.0);
                            self.remaining_secs = 0.0;
                            if self.settings.chime_enabled {
                                self.audio.play_chime();
                            }
                            self.show_toast(s.toast_flow_started, Some(self.settings.theme.palette().accent));
                        } else {
                            self.finish_normal_phase(true);
                        }
                    }
                }
            }
            Message::ToastTick => {
                if let Some(ref toast) = self.toast {
                    if toast.created_at.elapsed() >= Duration::from_millis(3200) {
                        self.toast = None;
                    }
                }
            }
            Message::DismissToast => {
                self.toast = None;
            }
            Message::EscapePressed => {
                if self.confirm.is_some() {
                    self.confirm = None;
                } else if self.view != View::Focus {
                    self.view = View::Focus;
                }
            }
            Message::SetMode(mode) => {
                if self.mode == Mode::Focus && mode != Mode::Focus {
                    let delta = self.commit_live_session(false);
                    if delta > 0 {
                        let color = self.active_task().map(|t| subject_color(t.color_idx, is_dark));
                        let name = self
                            .active_task()
                            .map(|t| t.title.clone())
                            .unwrap_or_else(|| s.unnamed.to_string());
                        self.show_toast(
                            format!("{name}  {} {} {}", self.session_logged_minutes, s.min_unit, s.toast_saved),
                            color,
                        );
                    }
                    self.clear_live_session_tracker();
                }
                self.is_running = false;
                self.in_overrun = false;
                self.overrun_secs = 0.0;
                self.last_tick = None;
                self.mode = mode;
                self.remaining_secs = self.mode_duration_secs(mode);
                self.view = View::Focus;
            }
            Message::ToggleView(v) => {
                self.view = if self.view == v { View::Focus } else { v };
                if self.view == View::Stats {
                    self.stats_anchor = Local::now().date_naive();
                }
            }
            Message::CloseOverlay => {
                self.view = View::Focus;
            }
            Message::TogglePanel => {
                self.settings.show_panel = !self.settings.show_panel;
                self.persist();
            }
            Message::SetPanelTab(tab) => {
                self.panel_tab = tab;
            }
            Message::ToggleRun => {
                if self.is_running {
                    self.is_running = false;
                    self.last_tick = None;
                    if self.mode == Mode::Focus {
                        let delta = self.commit_live_session(false);
                        if delta > 0 {
                            let color = self
                                .active_task()
                                .map(|t| subject_color(t.color_idx, is_dark));
                            let name = self
                                .active_task()
                                .map(|t| t.title.clone())
                                .unwrap_or_else(|| s.unnamed.to_string());
                            self.show_toast(
                                format!(
                                    "{name}  {} {} {}",
                                    self.session_logged_minutes, s.min_unit, s.toast_saved
                                ),
                                color,
                            );
                        }
                    }
                } else {
                    if !self.in_overrun && self.remaining_secs <= 0.0 {
                        self.remaining_secs = self.mode_duration_secs(self.mode);
                    }
                    self.is_running = true;
                    self.last_tick = Some(Instant::now());
                }
            }
            Message::RequestReset => {
                if self.session_elapsed_secs > 5.0 || self.is_running || self.in_overrun {
                    self.confirm = Some(ConfirmAction::ResetTimer);
                } else {
                    self.remaining_secs = self.mode_duration_secs(self.mode);
                }
            }
            Message::Skip => {
                self.finish_normal_phase(false);
            }
            Message::FinishFlowAndBreak => {
                let total_focused = self.session_elapsed_secs.max(self.mode_duration_secs(Mode::Focus) + self.overrun_secs);
                self.session_elapsed_secs = total_focused;
                let logged_min = ((total_focused / 60.0).round() as u32).max(1);
                let fair_break_min = ((logged_min as f32 / 5.0).round() as u32).clamp(5, 30);

                let color = self.active_task().map(|t| subject_color(t.color_idx, is_dark));
                let name = self
                    .active_task()
                    .map(|t| t.title.clone())
                    .unwrap_or_else(|| s.unnamed.to_string());

                self.is_running = false;
                self.in_overrun = false;
                self.overrun_secs = 0.0;
                self.last_tick = None;
                self.commit_live_session(true);
                self.clear_live_session_tracker();

                self.show_toast(format!("{name}  {logged_min} {} {}", s.min_unit, s.toast_saved), color);

                let next = self.next_mode_after_focus();
                self.mode = next;
                self.remaining_secs = if next == Mode::ShortBreak {
                    fair_break_min as f64 * 60.0
                } else {
                    self.mode_duration_secs(next)
                };

                if self.settings.auto_start {
                    self.is_running = true;
                    self.last_tick = Some(Instant::now());
                }
            }
            Message::ConfirmDialog => {
                let action = self.confirm.take();
                match action {
                    Some(ConfirmAction::ResetTimer) => {
                        if self.mode == Mode::Focus {
                            let delta = self.commit_live_session(false);
                            if delta > 0 {
                                let name = self
                                    .active_task()
                                    .map(|t| t.title.clone())
                                    .unwrap_or_else(|| s.unnamed.to_string());
                                let color = self
                                    .active_task()
                                    .map(|t| subject_color(t.color_idx, is_dark));
                                self.show_toast(
                                    format!(
                                        "{name}  {} {} {}",
                                        self.session_logged_minutes, s.min_unit, s.toast_saved
                                    ),
                                    color,
                                );
                            } else {
                                self.show_toast(s.toast_reset, None);
                            }
                            self.clear_live_session_tracker();
                        } else {
                            self.show_toast(s.toast_reset, None);
                        }
                        self.is_running = false;
                        self.in_overrun = false;
                        self.overrun_secs = 0.0;
                        self.last_tick = None;
                        self.remaining_secs = self.mode_duration_secs(self.mode);
                    }
                    Some(ConfirmAction::ClearPeriodSessions) => {
                        let (start, end) = self.period_date_range();
                        let sk = start.format("%Y-%m-%d").to_string();
                        let ek = end.format("%Y-%m-%d").to_string();
                        self.sessions.retain(|e| e.date < sk || e.date > ek);
                        self.persist();
                        self.show_toast(s.toast_cleared, None);
                    }
                    Some(ConfirmAction::ClearDoneTasks) => {
                        self.tasks.retain(|t| !t.done);
                        if let Some(active_id) = self.active_task_id {
                            if !self.tasks.iter().any(|t| t.id == active_id) {
                                self.active_task_id = None;
                            }
                        }
                        self.persist();
                        self.show_toast(s.toast_cleared, None);
                    }
                    None => {}
                }
            }
            Message::CancelDialog => {
                self.confirm = None;
            }
            Message::SetStatsPeriod(p) => {
                self.stats_period = p;
            }
            Message::ShiftStatsAnchor(dir) => {
                let a = self.stats_anchor;
                self.stats_anchor = match self.stats_period {
                    StatsPeriod::Day => a + ChronoDuration::days(dir as i64),
                    StatsPeriod::Week => a + ChronoDuration::days(dir as i64 * 7),
                    StatsPeriod::Month => {
                        let total_m = a.year() * 12 + (a.month() as i32 - 1) + dir;
                        let ny = total_m.div_euclid(12);
                        let nm = (total_m.rem_euclid(12) + 1) as u32;
                        NaiveDate::from_ymd_opt(ny, nm, 1).unwrap_or(a)
                    }
                    StatsPeriod::Year => {
                        NaiveDate::from_ymd_opt(a.year() + dir, a.month(), 1).unwrap_or(a)
                    }
                };
            }
            Message::RequestClearPeriod => {
                if !self.period_sessions().is_empty() {
                    self.confirm = Some(ConfirmAction::ClearPeriodSessions);
                }
            }
            Message::TaskInputChanged(val) => {
                if val.chars().count() <= 80 {
                    self.task_draft = val;
                }
            }
            Message::SetDraftColor(idx) => {
                self.draft_color_idx = idx % SUBJECT_COUNT as u8;
            }
            Message::AdjustDraftTarget(delta) => {
                self.draft_target = (self.draft_target as i32 + delta).clamp(1, 12) as u32;
            }
            Message::SetTaskFilter(f) => {
                self.task_filter = f;
            }
            Message::AddTask => {
                let title = self.task_draft.trim().to_string();
                if title.is_empty() {
                    return Task::none();
                }
                let id = self.next_id;
                self.next_id += 1;
                let color_idx = self.draft_color_idx;
                self.tasks.push(TaskItem {
                    id,
                    title,
                    done: false,
                    focused_minutes: 0,
                    color_idx,
                    target_sessions: self.draft_target,
                    completed_sessions: 0,
                });
                if self.active_task_id.is_none() {
                    self.active_task_id = Some(id);
                }
                self.draft_color_idx = (color_idx + 1) % SUBJECT_COUNT as u8;
                self.task_draft.clear();
                self.persist();
                self.show_toast(s.toast_task_added, Some(subject_color(color_idx, is_dark)));
            }
            Message::SelectTask(id) => {
                self.active_task_id = if self.active_task_id == Some(id) {
                    None
                } else {
                    Some(id)
                };
                self.persist();
            }
            Message::ToggleTaskDone(id) => {
                if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
                    task.done = !task.done;
                }
                self.persist();
            }
            Message::RemoveTask(id) => {
                self.tasks.retain(|t| t.id != id);
                if self.active_task_id == Some(id) {
                    self.active_task_id = None;
                }
                self.persist();
            }
            Message::RequestClearDoneTasks => {
                if self.tasks.iter().any(|t| t.done) {
                    self.confirm = Some(ConfirmAction::ClearDoneTasks);
                }
            }
            Message::NoteInputChanged(val) => {
                if val.chars().count() <= 140 {
                    self.note_draft = val;
                }
            }
            Message::AddNote => {
                let text = self.note_draft.trim().to_string();
                if text.is_empty() {
                    return Task::none();
                }
                let id = self.next_id;
                self.next_id += 1;
                self.notes.insert(
                    0,
                    NoteItem {
                        id,
                        text,
                        pinned: false,
                        created_at: current_clock_hhmm(),
                    },
                );
                self.note_draft.clear();
                self.persist();
            }
            Message::TogglePinNote(id) => {
                if let Some(note) = self.notes.iter_mut().find(|n| n.id == id) {
                    note.pinned = !note.pinned;
                }
                self.persist();
            }
            Message::PromoteNoteToTask(id) => {
                if let Some(pos) = self.notes.iter().position(|n| n.id == id) {
                    let note = self.notes.remove(pos);
                    let tid = self.next_id;
                    self.next_id += 1;
                    let color_idx = self.draft_color_idx;
                    self.tasks.push(TaskItem {
                        id: tid,
                        title: note.text,
                        done: false,
                        focused_minutes: 0,
                        color_idx,
                        target_sessions: 2,
                        completed_sessions: 0,
                    });
                    if self.active_task_id.is_none() {
                        self.active_task_id = Some(tid);
                    }
                    self.draft_color_idx = (color_idx + 1) % SUBJECT_COUNT as u8;
                    self.panel_tab = PanelTab::Tasks;
                    self.persist();
                    self.show_toast(
                        s.toast_note_promoted,
                        Some(subject_color(color_idx, is_dark)),
                    );
                }
            }
            Message::RemoveNote(id) => {
                self.notes.retain(|n| n.id != id);
                self.persist();
            }
            Message::SetRain(v) => {
                self.settings.rain_vol = v.clamp(0.0, 1.0);
                if v > 0.01 {
                    self.settings.sound_muted = false;
                }
                self.sync_audio();
                self.persist();
            }
            Message::SetBrown(v) => {
                self.settings.brown_vol = v.clamp(0.0, 1.0);
                if v > 0.01 {
                    self.settings.sound_muted = false;
                }
                self.sync_audio();
                self.persist();
            }
            Message::SetRoom(v) => {
                self.settings.room_vol = v.clamp(0.0, 1.0);
                if v > 0.01 {
                    self.settings.sound_muted = false;
                }
                self.sync_audio();
                self.persist();
            }
            Message::ToggleMute => {
                self.settings.sound_muted = !self.settings.sound_muted;
                self.sync_audio();
                self.persist();
            }
            Message::SoundPreset(rain, brown, room) => {
                self.settings.rain_vol = rain;
                self.settings.brown_vol = brown;
                self.settings.room_vol = room;
                self.settings.sound_muted = false;
                self.sync_audio();
                self.persist();
            }
            Message::ToggleDnd(enable) => {
                if self.dnd_guard.set_muted(enable) {
                    self.dnd_active = enable;
                    let accent = self.settings.theme.palette().accent;
                    if enable {
                        self.show_toast(s.toast_dnd_on, Some(accent));
                    } else {
                        self.show_toast(s.toast_dnd_off, None);
                    }
                }
            }
            Message::SetLang(lang) => {
                self.settings.lang = lang;
                self.persist();
            }
            Message::SetTheme(theme_id) => {
                self.settings.theme = theme_id;
                self.persist();
                if let (Some(wid), Some(ic)) = (self.window_id, icon::window_icon_for(theme_id)) {
                    return window::change_icon(wid, ic);
                }
            }
            Message::ApplyPreset(f, sb, lb) => {
                self.settings.focus_min = f;
                self.settings.short_break_min = sb;
                self.settings.long_break_min = lb;
                if !self.is_running && !self.in_overrun && self.session_elapsed_secs < 1.0 {
                    self.remaining_secs = self.mode_duration_secs(self.mode);
                }
                self.persist();
            }
            Message::AdjustFocus(d) => {
                self.settings.focus_min =
                    (self.settings.focus_min as i32 + d).clamp(1, 180) as u32;
                if !self.is_running
                    && !self.in_overrun
                    && self.mode == Mode::Focus
                    && self.session_elapsed_secs < 1.0
                {
                    self.remaining_secs = self.mode_duration_secs(Mode::Focus);
                }
                self.persist();
            }
            Message::AdjustShortBreak(d) => {
                self.settings.short_break_min =
                    (self.settings.short_break_min as i32 + d).clamp(1, 60) as u32;
                if !self.is_running && !self.in_overrun && self.mode == Mode::ShortBreak {
                    self.remaining_secs = self.mode_duration_secs(Mode::ShortBreak);
                }
                self.persist();
            }
            Message::AdjustLongBreak(d) => {
                self.settings.long_break_min =
                    (self.settings.long_break_min as i32 + d).clamp(1, 90) as u32;
                if !self.is_running && !self.in_overrun && self.mode == Mode::LongBreak {
                    self.remaining_secs = self.mode_duration_secs(Mode::LongBreak);
                }
                self.persist();
            }
            Message::AdjustInterval(d) => {
                self.settings.long_break_interval =
                    (self.settings.long_break_interval as i32 + d).clamp(2, 10) as u32;
                self.persist();
            }
            Message::ToggleFlowMode(v) => {
                self.settings.flow_mode = v;
                self.persist();
            }
            Message::ToggleAutoStart(v) => {
                self.settings.auto_start = v;
                self.persist();
            }
            Message::ToggleChime(v) => {
                self.settings.chime_enabled = v;
                self.persist();
            }
        }

        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![keyboard::on_key_press(|key, _modifiers| match key {
            Key::Named(Named::Escape) => Some(Message::EscapePressed),
            _ => None,
        })];

        if self.is_running {
            subs.push(iced::time::every(Duration::from_millis(200)).map(|_| Message::Tick));
        }
        if self.toast.is_some() {
            subs.push(iced::time::every(Duration::from_millis(400)).map(|_| Message::ToastTick));
        }

        Subscription::batch(subs)
    }

    fn view(&self) -> Element<'_, Message> {
        let p = self.settings.theme.palette();
        let s = self.settings.lang.strings();

        if self.mini_mode {
            return self.view_mini(p, s);
        }

        let titlebar = self.view_titlebar(p, s);
        let body = match self.view {
            View::Focus => self.view_workspace(p, s),
            View::Stats => self.view_stats(p, s),
            View::Sound => self.view_sound(p, s),
            View::Settings => self.view_settings(p, s),
        };

        let base = container(
            column![titlebar, body]
                .width(Length::Fill)
                .height(Length::Fill)
                .padding([14, 22]),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| theme::page_container(p));

        let mut layers: Vec<Element<'_, Message>> = vec![base.into()];

        if let Some(action) = self.confirm {
            layers.push(self.view_confirm_modal(action, p, s));
        }

        if let Some(ref toast) = self.toast {
            let mut inner = row![].spacing(8).align_y(Vertical::Center);
            if let Some(dot_c) = toast.dot_color {
                inner = inner.push(small_dot(dot_c, 8.0));
            }
            inner = inner.push(text(&toast.message).size(13).color(p.ink_text));

            let card = mouse_area(
                container(inner)
                    .padding([10, 18])
                    .style(move |_| theme::toast_card(p)),
            )
            .on_press(Message::DismissToast);

            let panel_visible = self.view == View::Focus && self.settings.show_panel;
            let toast_content: Element<'_, Message> = if panel_visible {
                row![
                    container(card)
                        .width(Length::Fill)
                        .align_x(Horizontal::Center),
                    Space::with_width(PANEL_WIDTH + PANEL_GAP),
                ]
                .width(Length::Fill)
                .into()
            } else {
                container(card)
                    .width(Length::Fill)
                    .align_x(Horizontal::Center)
                    .into()
            };

            let toast_layer = container(toast_content)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Bottom)
                .padding([24, 22]);
            layers.push(toast_layer.into());
        }

        stack(layers).width(Length::Fill).height(Length::Fill).into()
    }

    fn view_confirm_modal(
        &self,
        action: ConfirmAction,
        p: theme::Palette,
        s: Strings,
    ) -> Element<'_, Message> {
        let (title, body, confirm_label, is_danger) = match action {
            ConfirmAction::ResetTimer => (
                s.confirm_reset_title,
                s.confirm_reset_body,
                s.reset,
                false,
            ),
            ConfirmAction::ClearPeriodSessions => (
                s.confirm_clear_stats_title,
                s.confirm_clear_stats_body,
                s.clear,
                true,
            ),
            ConfirmAction::ClearDoneTasks => (
                s.confirm_clear_done_title,
                s.confirm_clear_done_body,
                s.clear,
                true,
            ),
        };

        let confirm_btn = button(
            text(confirm_label)
                .size(13)
                .font(Font {
                    weight: Weight::Semibold,
                    ..Font::DEFAULT
                }),
        )
        .padding([10, 18])
        .style(move |t, st| {
            if is_danger {
                theme::danger_solid_button(p)(t, st)
            } else {
                theme::primary_button(p)(t, st)
            }
        })
        .on_press(Message::ConfirmDialog);

        let modal = container(
            column![
                text(title)
                    .size(17)
                    .font(Font {
                        weight: Weight::Semibold,
                        ..Font::DEFAULT
                    })
                    .color(p.text),
                text(body).size(13).color(p.muted),
                Space::with_height(10),
                row![
                    Space::with_width(Length::Fill),
                    button(text(s.cancel).size(13))
                        .padding([10, 16])
                        .style(theme::secondary_button(p))
                        .on_press(Message::CancelDialog),
                    confirm_btn,
                ]
                .spacing(8),
            ]
            .spacing(10)
            .width(Length::Fixed(360.0)),
        )
        .padding(24)
        .style(move |_| theme::surface_card(p));

        container(modal)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(|_| theme::modal_backdrop())
            .into()
    }

    fn view_mini(&self, p: theme::Palette, s: Strings) -> Element<'_, Message> {
        let mark = canvas(BrandMark {
            accent: p.accent,
            glyph: p.surface,
        })
        .width(24)
        .height(24);

        let subject = self
            .active_task()
            .map(|t| t.title.as_str())
            .unwrap_or(match self.mode {
                Mode::Focus => s.mode_focus,
                Mode::ShortBreak => s.mode_short,
                Mode::LongBreak => s.mode_long,
            });

        let drag_zone = mouse_area(
            row![
                mark,
                column![
                    text(self.formatted_time())
                        .size(22)
                        .font(Font {
                            weight: Weight::Semibold,
                            ..Font::DEFAULT
                        })
                        .color(if self.in_overrun { p.accent } else { p.text }),
                    text(subject).size(12).color(p.muted),
                ]
                .spacing(1),
                Space::with_width(Length::Fill),
            ]
            .spacing(12)
            .align_y(Vertical::Center),
        )
        .on_press(Message::DragWindow);

        let is_overrun = self.in_overrun;
        let play_btn = button(
            canvas(GlyphIcon {
                glyph: if self.is_running {
                    Glyph::Pause
                } else {
                    Glyph::Play
                },
                color: if is_overrun {
                    Color::WHITE
                } else {
                    p.ink_text
                },
            })
            .width(14)
            .height(14),
        )
        .width(36)
        .height(36)
        .style(move |t, st| {
            if is_overrun {
                theme::accent_button(p)(t, st)
            } else {
                theme::primary_button(p)(t, st)
            }
        })
        .on_press(if is_overrun {
            Message::FinishFlowAndBreak
        } else {
            Message::ToggleRun
        });

        let expand_btn = button(
            canvas(GlyphIcon {
                glyph: Glyph::Expand,
                color: p.muted,
            })
            .width(15)
            .height(15),
        )
        .width(34)
        .height(34)
        .style(theme::window_ctrl_button(p))
        .on_press(Message::ToggleMini);

        container(
            row![drag_zone, play_btn, expand_btn]
                .spacing(8)
                .align_y(Vertical::Center)
                .padding([0, 16]),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_y(Length::Fill)
        .style(move |_| theme::page_container(p))
        .into()
    }

    fn view_titlebar(&self, p: theme::Palette, s: Strings) -> Element<'_, Message> {
        let mark = canvas(BrandMark {
            accent: p.accent,
            glyph: p.surface,
        })
        .width(22)
        .height(22);

        let drag_brand = mouse_area(
            row![
                mark,
                text("Full Föküs")
                    .size(16)
                    .font(Font {
                        weight: Weight::Semibold,
                        ..Font::DEFAULT
                    })
                    .color(p.text),
                Space::with_width(Length::Fill),
            ]
            .spacing(9)
            .align_y(Vertical::Center)
            .padding([4, 2]),
        )
        .on_press(Message::DragWindow);

        let modes = Mode::ALL.iter().fold(row![].spacing(3), |r, &m| {
            let active = self.mode == m && self.view == View::Focus;
            let label = match m {
                Mode::Focus => s.mode_focus,
                Mode::ShortBreak => s.mode_short,
                Mode::LongBreak => s.mode_long,
            };
            r.push(
                button(
                    text(label).size(13).font(if active {
                        Font {
                            weight: Weight::Semibold,
                            ..Font::DEFAULT
                        }
                    } else {
                        Font::DEFAULT
                    }),
                )
                .padding([7, 14])
                .style(theme::segment_button(p, active))
                .on_press(Message::SetMode(m)),
            )
        });

        let mode_bar = container(modes)
            .padding(3)
            .style(move |_| theme::segmented_bar(p));

        let nav_and_win = row![
            button(text(s.nav_stats).size(13))
                .padding([6, 10])
                .style(theme::nav_button(p, self.view == View::Stats))
                .on_press(Message::ToggleView(View::Stats)),
            button(text(s.nav_sound).size(13))
                .padding([6, 10])
                .style(theme::nav_button(p, self.view == View::Sound))
                .on_press(Message::ToggleView(View::Sound)),
            button(text(s.nav_settings).size(13))
                .padding([6, 10])
                .style(theme::nav_button(p, self.view == View::Settings))
                .on_press(Message::ToggleView(View::Settings)),
            Space::with_width(6),
            glyph_ctrl_btn(
                Glyph::Panel,
                p,
                self.settings.show_panel && self.view == View::Focus,
                Message::TogglePanel
            ),
            glyph_ctrl_btn(Glyph::Mini, p, false, Message::ToggleMini),
            glyph_ctrl_btn(Glyph::Minimize, p, false, Message::MinimizeWindow),
            glyph_ctrl_btn(Glyph::Maximize, p, false, Message::ToggleMaximizeWindow),
            button(
                canvas(GlyphIcon {
                    glyph: Glyph::Close,
                    color: p.muted,
                })
                .width(14)
                .height(14),
            )
            .width(30)
            .height(30)
            .style(theme::window_close_button(p))
            .on_press(Message::CloseWindow),
        ]
        .spacing(3)
        .align_y(Vertical::Center);

        let right_drag = mouse_area(container(Space::new(Length::Fill, 30)))
            .on_press(Message::DragWindow);

        let panel_visible = self.view == View::Focus && self.settings.show_panel;
        if panel_visible {
            let left_stage_header = row![
                container(drag_brand)
                    .width(Length::FillPortion(1))
                    .align_x(Horizontal::Left),
                mode_bar,
                container(right_drag).width(Length::FillPortion(1)),
            ]
            .width(Length::Fill)
            .align_y(Vertical::Center);

            row![
                left_stage_header,
                Space::with_width(PANEL_GAP),
                container(nav_and_win)
                    .width(Length::Fixed(PANEL_WIDTH))
                    .align_x(Horizontal::Right),
            ]
            .width(Length::Fill)
            .align_y(Vertical::Center)
            .into()
        } else {
            row![
                container(drag_brand)
                    .width(Length::FillPortion(1))
                    .align_x(Horizontal::Left),
                mode_bar,
                container(
                    row![right_drag, nav_and_win]
                        .width(Length::Fill)
                        .align_y(Vertical::Center),
                )
                .width(Length::FillPortion(1))
                .align_x(Horizontal::Right),
            ]
            .width(Length::Fill)
            .align_y(Vertical::Center)
            .into()
        }
    }

    fn view_workspace(&self, p: theme::Palette, s: Strings) -> Element<'_, Message> {
        let stage = self.view_stage(p, s);

        if self.settings.show_panel {
            let panel = self.view_side_panel(p, s);
            row![stage, Space::with_width(PANEL_GAP), panel]
                .width(Length::Fill)
                .height(Length::Fill)
                .padding([16, 0])
                .into()
        } else {
            container(stage)
                .width(Length::Fill)
                .height(Length::Fill)
                .padding([16, 0])
                .into()
        }
    }

    fn view_stage(&self, p: theme::Palette, s: Strings) -> Element<'_, Message> {
        let active = self.active_task();
        let active_accent = active
            .map(|t| subject_color(t.color_idx, p.is_dark))
            .unwrap_or(p.accent);

        let subject_badge = match active {
            Some(t) => container(
                row![
                    small_dot(active_accent, 8.0),
                    text(&t.title)
                        .size(13)
                        .font(Font {
                            weight: Weight::Semibold,
                            ..Font::DEFAULT
                        })
                        .color(p.text),
                ]
                .spacing(8)
                .align_y(Vertical::Center),
            )
            .padding([7, 14])
            .style(move |_| theme::pill_badge(p, false)),
            None => container(text(s.no_subject).size(13).color(p.muted))
                .padding([7, 14])
                .style(move |_| theme::pill_badge(p, false)),
        };

        let mut badge_row = row![subject_badge].spacing(8).align_y(Vertical::Center);
        if self.in_overrun {
            badge_row = badge_row.push(
                container(
                    text(s.flow_badge)
                        .size(12)
                        .font(Font {
                            weight: Weight::Semibold,
                            ..Font::DEFAULT
                        })
                        .color(p.accent),
                )
                .padding([7, 12])
                .style(move |_| theme::pill_badge(p, true)),
            );
        }

        let total = self.mode_duration_secs(self.mode);
        let progress = if total > 0.0 {
            (1.0 - self.remaining_secs / total) as f32
        } else {
            0.0
        };

        let dial_canvas = canvas(FocusDial {
            progress,
            overrun: self.in_overrun,
            running: self.is_running,
            track_color: p.soft,
            tick_color: p.muted,
            accent_color: active_accent,
            surface_color: p.surface,
        })
        .width(284)
        .height(284);

        let today_count = self.today_sessions().len();
        let cycle_pos = (today_count as u32 % self.settings.long_break_interval) + 1;
        let sub_label = match self.mode {
            Mode::Focus => format!("{} / {}", cycle_pos, self.settings.long_break_interval),
            Mode::ShortBreak => s.mode_short.to_string(),
            Mode::LongBreak => s.mode_long.to_string(),
        };

        let dial_text = container(
            column![
                text(self.formatted_time())
                    .size(58)
                    .font(Font {
                        weight: Weight::Light,
                        ..Font::DEFAULT
                    })
                    .color(if self.in_overrun {
                        active_accent
                    } else {
                        p.text
                    }),
                text(sub_label).size(13).color(p.muted),
            ]
            .spacing(4)
            .align_x(Horizontal::Center),
        )
        .width(284)
        .height(284)
        .center_x(284)
        .center_y(284);

        let dial_stack = stack![dial_canvas, dial_text];

        let primary_btn = if self.in_overrun {
            button(
                text(s.take_break)
                    .size(15)
                    .font(Font {
                        weight: Weight::Semibold,
                        ..Font::DEFAULT
                    })
                    .align_x(Horizontal::Center)
                    .width(Length::Fixed(128.0)),
            )
            .padding([12, 22])
            .style(theme::accent_button(p))
            .on_press(Message::FinishFlowAndBreak)
        } else {
            let lbl = if self.is_running { s.pause } else { s.start };
            button(
                text(lbl)
                    .size(15)
                    .font(Font {
                        weight: Weight::Semibold,
                        ..Font::DEFAULT
                    })
                    .align_x(Horizontal::Center)
                    .width(Length::Fixed(116.0)),
            )
            .padding([12, 22])
            .style(theme::primary_button(p))
            .on_press(Message::ToggleRun)
        };

        let controls = row![
            primary_btn,
            button(text(s.reset).size(14))
                .padding([12, 18])
                .style(theme::secondary_button(p))
                .on_press(Message::RequestReset),
            button(text(s.skip).size(14))
                .padding([12, 18])
                .style(theme::secondary_button(p))
                .on_press(Message::Skip),
        ]
        .spacing(10)
        .align_y(Vertical::Center);

        let center_stack = column![
            badge_row,
            Space::with_height(24),
            dial_stack,
            Space::with_height(28),
            controls,
        ]
        .align_x(Horizontal::Center);

        let any_sound = self.settings.rain_vol > 0.01
            || self.settings.brown_vol > 0.01
            || self.settings.room_vol > 0.01;
        let sound_active = any_sound && !self.settings.sound_muted;
        let sound_pill = button(
            row![
                canvas(GlyphIcon {
                    glyph: if sound_active {
                        Glyph::SoundOn
                    } else {
                        Glyph::SoundOff
                    },
                    color: if sound_active { p.accent } else { p.muted },
                })
                .width(15)
                .height(15),
                text(if self.settings.sound_muted {
                    s.sound_muted
                } else {
                    s.nav_sound
                })
                .size(13),
            ]
            .spacing(7)
            .align_y(Vertical::Center),
        )
        .padding([7, 12])
        .style(theme::ghost_button(p))
        .on_press(Message::ToggleView(View::Sound));

        let dnd_toggle = row![
            toggler(self.dnd_active)
                .on_toggle(Message::ToggleDnd)
                .size(19.0)
                .style(theme::modern_toggler(p)),
            text(s.mute_notifications)
                .size(13)
                .color(if self.dnd_active { p.text } else { p.muted }),
        ]
        .spacing(8)
        .align_y(Vertical::Center);

        let today_mins: u32 = self.today_sessions().iter().map(|e| e.minutes).sum();
        let summary = text(format!(
            "{}: {} {}, {}",
            s.today_label,
            today_count,
            s.sessions_unit,
            format_hm(today_mins, s)
        ))
        .size(13)
        .color(p.muted);

        let bottom = row![
            sound_pill,
            Space::with_width(14),
            dnd_toggle,
            Space::with_width(Length::Fill),
            summary,
        ]
        .width(Length::Fill)
        .align_y(Vertical::Center);

        column![
            container(center_stack)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
            bottom,
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    fn view_side_panel(&self, p: theme::Palette, s: Strings) -> Element<'_, Message> {
        let notes_tab_label = if self.notes.is_empty() {
            s.tab_notes.to_string()
        } else {
            format!("{} ({})", s.tab_notes, self.notes.len())
        };

        let tabs = container(
            row![
                button(
                    text(s.tab_tasks)
                        .size(13)
                        .font(if self.panel_tab == PanelTab::Tasks {
                            Font {
                                weight: Weight::Semibold,
                                ..Font::DEFAULT
                            }
                        } else {
                            Font::DEFAULT
                        })
                        .align_x(Horizontal::Center)
                        .width(Length::Fill),
                )
                .padding([7, 10])
                .width(Length::FillPortion(1))
                .style(theme::segment_button(p, self.panel_tab == PanelTab::Tasks))
                .on_press(Message::SetPanelTab(PanelTab::Tasks)),
                button(
                    text(notes_tab_label)
                        .size(13)
                        .font(if self.panel_tab == PanelTab::Notes {
                            Font {
                                weight: Weight::Semibold,
                                ..Font::DEFAULT
                            }
                        } else {
                            Font::DEFAULT
                        })
                        .align_x(Horizontal::Center)
                        .width(Length::Fill),
                )
                .padding([7, 10])
                .width(Length::FillPortion(1))
                .style(theme::segment_button(p, self.panel_tab == PanelTab::Notes))
                .on_press(Message::SetPanelTab(PanelTab::Notes)),
            ]
            .spacing(3),
        )
        .padding(3)
        .width(Length::Fill)
        .style(move |_| theme::segmented_bar(p));

        let content: Element<'_, Message> = match self.panel_tab {
            PanelTab::Tasks => self.view_tasks_tab(p, s),
            PanelTab::Notes => self.view_notes_tab(p, s),
        };

        container(column![tabs, Space::with_height(14), content].height(Length::Fill))
            .width(Length::Fixed(PANEL_WIDTH))
            .height(Length::Fill)
            .padding(16)
            .style(move |_| theme::side_panel(p))
            .into()
    }

    fn view_tasks_tab(&self, p: theme::Palette, s: Strings) -> Element<'_, Message> {
        let input_row = row![
            text_input(s.task_placeholder, &self.task_draft)
                .on_input(Message::TaskInputChanged)
                .on_submit(Message::AddTask)
                .padding([9, 12])
                .size(13)
                .style(theme::clean_input(p)),
            button(text(s.add).size(13))
                .padding([9, 14])
                .style(theme::secondary_button(p))
                .on_press(Message::AddTask),
        ]
        .spacing(6)
        .align_y(Vertical::Center);

        let dots = (0..SUBJECT_COUNT as u8).fold(row![].spacing(6), |r, idx| {
            let c = subject_color(idx, p.is_dark);
            let active = self.draft_color_idx == idx;
            r.push(
                button(Space::new(0, 0))
                    .width(18)
                    .height(18)
                    .padding(0)
                    .style(theme::subject_dot_button(p, c, active))
                    .on_press(Message::SetDraftColor(idx)),
            )
        });

        let target_ctrl = row![
            text(s.target_label).size(11).color(p.muted),
            button(
                text("-")
                    .size(12)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
            )
            .width(22)
            .height(22)
            .padding(0)
            .style(theme::stepper_button(p))
            .on_press(Message::AdjustDraftTarget(-1)),
            text(format!("{}", self.draft_target))
                .size(12)
                .color(p.text),
            button(
                text("+")
                    .size(12)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
            )
            .width(22)
            .height(22)
            .padding(0)
            .style(theme::stepper_button(p))
            .on_press(Message::AdjustDraftTarget(1)),
        ]
        .spacing(5)
        .align_y(Vertical::Center);

        let composer_meta = row![
            text(s.color_label).size(11).color(p.muted),
            dots,
            Space::with_width(Length::Fill),
            target_ctrl,
        ]
        .spacing(8)
        .align_y(Vertical::Center);

        let done_count = self.tasks.iter().filter(|t| t.done).count();
        let total_count = self.tasks.len();

        let filter_pills = row![
            filter_btn(s.filter_all, TaskFilter::All, self.task_filter, p),
            filter_btn(s.filter_active, TaskFilter::Active, self.task_filter, p),
            filter_btn(s.filter_done, TaskFilter::Done, self.task_filter, p),
        ]
        .spacing(4);

        let mut status_row = row![
            filter_pills,
            Space::with_width(Length::Fill),
            text(format!("{done_count}/{total_count}"))
                .size(11)
                .color(p.muted),
        ]
        .align_y(Vertical::Center);

        if done_count > 0 {
            status_row = status_row.push(Space::with_width(6)).push(
                button(text(s.clear_done).size(11))
                    .padding([3, 7])
                    .style(theme::danger_button(p))
                    .on_press(Message::RequestClearDoneTasks),
            );
        }

        let visible_tasks: Vec<&TaskItem> = self
            .tasks
            .iter()
            .filter(|t| match self.task_filter {
                TaskFilter::All => true,
                TaskFilter::Active => !t.done,
                TaskFilter::Done => t.done,
            })
            .collect();

        let list: Element<'_, Message> = if visible_tasks.is_empty() {
            container(text(s.empty_tasks).size(13).color(p.muted))
                .padding([28, 0])
                .center_x(Length::Fill)
                .into()
        } else {
            let items = visible_tasks.into_iter().fold(column![].spacing(8), |col, task| {
                let is_active = self.active_task_id == Some(task.id);
                let c = subject_color(task.color_idx, p.is_dark);

                let check_glyph: Element<'_, Message> = if task.done {
                    canvas(GlyphIcon {
                        glyph: Glyph::Check,
                        color: Color::WHITE,
                    })
                    .width(12)
                    .height(12)
                    .into()
                } else {
                    Space::new(12, 12).into()
                };

                let check_btn = button(check_glyph)
                    .width(22)
                    .height(22)
                    .padding(0)
                    .style(theme::task_check_button(p, c, task.done))
                    .on_press(Message::ToggleTaskDone(task.id));

                let meta_text = if task.focused_minutes > 0 {
                    format!(
                        "{}/{}  {}",
                        task.completed_sessions,
                        task.target_sessions,
                        format_hm(task.focused_minutes, s)
                    )
                } else {
                    format!("{}/{}", task.completed_sessions, task.target_sessions)
                };

                let pct = if task.target_sessions > 0 {
                    (task.completed_sessions as f32 / task.target_sessions as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let bar_w = 56.0;
                let fill_w = (bar_w * pct).round();

                let progress_bar = container(
                    container(Space::new(fill_w, 4.0))
                        .style(move |_| theme::progress_fill_style(c)),
                )
                .width(Length::Fixed(bar_w))
                .height(Length::Fixed(4.0))
                .style(move |_| theme::progress_track_style(p));

                let title_btn = button(
                    column![
                        row![
                            small_dot(c, 7.0),
                            text(&task.title)
                                .size(13)
                                .font(if is_active {
                                    Font {
                                        weight: Weight::Semibold,
                                        ..Font::DEFAULT
                                    }
                                } else {
                                    Font::DEFAULT
                                })
                                .color(if task.done { p.muted } else { p.text })
                                .width(Length::Fill),
                        ]
                        .spacing(7)
                        .align_y(Vertical::Center),
                        row![
                            text(meta_text).size(11).color(p.muted),
                            Space::with_width(Length::Fill),
                            progress_bar,
                        ]
                        .spacing(6)
                        .align_y(Vertical::Center),
                    ]
                    .spacing(6)
                    .width(Length::Fill),
                )
                .width(Length::Fill)
                .padding([2, 4])
                .style(theme::task_select_button(p))
                .on_press(Message::SelectTask(task.id));

                let rm_btn = button(
                    canvas(GlyphIcon {
                        glyph: Glyph::Close,
                        color: p.muted,
                    })
                    .width(10)
                    .height(10),
                )
                .width(24)
                .height(24)
                .padding(0)
                .style(theme::ghost_button(p))
                .on_press(Message::RemoveTask(task.id));

                let row_card = container(
                    row![check_btn, title_btn, rm_btn]
                        .spacing(8)
                        .align_y(Vertical::Center),
                )
                .padding([10, 10])
                .width(Length::Fill)
                .style(move |_| {
                    if is_active {
                        theme::tinted_row_card(p, c)
                    } else {
                        theme::row_card(p)
                    }
                });

                col.push(row_card)
            });

            scrollable(items)
                .height(Length::Fill)
                .style(theme::clean_scrollable(p))
                .into()
        };

        column![
            input_row,
            Space::with_height(10),
            composer_meta,
            Space::with_height(12),
            status_row,
            Space::with_height(10),
            list,
        ]
        .height(Length::Fill)
        .into()
    }

    fn view_notes_tab(&self, p: theme::Palette, s: Strings) -> Element<'_, Message> {
        let input_row = row![
            text_input(s.note_placeholder, &self.note_draft)
                .on_input(Message::NoteInputChanged)
                .on_submit(Message::AddNote)
                .padding([9, 12])
                .size(13)
                .style(theme::clean_input(p)),
            button(text(s.add).size(13))
                .padding([9, 14])
                .style(theme::secondary_button(p))
                .on_press(Message::AddNote),
        ]
        .spacing(6)
        .align_y(Vertical::Center);

        let list: Element<'_, Message> = if self.notes.is_empty() {
            container(text(s.empty_notes).size(13).color(p.muted))
                .padding([28, 0])
                .center_x(Length::Fill)
                .into()
        } else {
            let mut sorted: Vec<&NoteItem> = self.notes.iter().collect();
            sorted.sort_by_key(|n| !n.pinned);

            let items = sorted.into_iter().fold(column![].spacing(8), |col, note| {
                let pin_btn = button(
                    canvas(GlyphIcon {
                        glyph: Glyph::Pin,
                        color: if note.pinned { p.accent } else { p.muted },
                    })
                    .width(12)
                    .height(12),
                )
                .width(26)
                .height(26)
                .padding(0)
                .style(theme::ghost_button(p))
                .on_press(Message::TogglePinNote(note.id));

                let promote_btn = button(
                    canvas(GlyphIcon {
                        glyph: Glyph::Promote,
                        color: p.muted,
                    })
                    .width(12)
                    .height(12),
                )
                .width(26)
                .height(26)
                .padding(0)
                .style(theme::ghost_button(p))
                .on_press(Message::PromoteNoteToTask(note.id));

                let rm_btn = button(
                    canvas(GlyphIcon {
                        glyph: Glyph::Trash,
                        color: p.muted,
                    })
                    .width(12)
                    .height(12),
                )
                .width(26)
                .height(26)
                .padding(0)
                .style(theme::ghost_button(p))
                .on_press(Message::RemoveNote(note.id));

                let is_pinned = note.pinned;
                let card = container(
                    column![
                        text(&note.text).size(13).color(p.text),
                        row![
                            text(&note.created_at).size(11).color(p.muted),
                            Space::with_width(Length::Fill),
                            pin_btn,
                            promote_btn,
                            rm_btn,
                        ]
                        .spacing(2)
                        .align_y(Vertical::Center),
                    ]
                    .spacing(6),
                )
                .padding([10, 12])
                .width(Length::Fill)
                .style(move |_| {
                    if is_pinned {
                        theme::active_row_card(p)
                    } else {
                        theme::row_card(p)
                    }
                });

                col.push(card)
            });

            scrollable(items)
                .height(Length::Fill)
                .style(theme::clean_scrollable(p))
                .into()
        };

        column![input_row, Space::with_height(12), list]
            .height(Length::Fill)
            .into()
    }

    fn build_chart_buckets(&self, p: theme::Palette, s: Strings) -> Vec<ChartBucket> {
        let today = Local::now().date_naive();
        let (start, end) = self.period_date_range();

        let agg_segments = |entries: Vec<&SessionEntry>| -> Vec<ChartSegment> {
            let mut map: BTreeMap<String, (u32, u8)> = BTreeMap::new();
            for e in entries {
                let entry = map.entry(e.subject.clone()).or_insert((0, e.color_idx));
                entry.0 += e.minutes;
            }
            let mut list: Vec<ChartSegment> = map
                .into_iter()
                .map(|(subject, (minutes, cidx))| ChartSegment {
                    subject,
                    minutes,
                    color: subject_color(cidx, p.is_dark),
                })
                .collect();
            list.sort_by(|a, b| b.minutes.cmp(&a.minutes));
            list
        };

        match self.stats_period {
            StatsPeriod::Day => {
                let key = start.format("%Y-%m-%d").to_string();
                let cur_h = current_hour();
                let is_today = start == today;
                (0..12)
                    .map(|bi| {
                        let h0 = (bi * 2) as u8;
                        let h1 = h0 + 1;
                        let entries: Vec<&SessionEntry> = self
                            .sessions
                            .iter()
                            .filter(|e| e.date == key && (e.hour == h0 || e.hour == h1))
                            .collect();
                        ChartBucket {
                            label: format!("{h0:02}"),
                            tooltip_title: format!("{h0:02}:00 - {:02}:00", h0 + 2),
                            segments: agg_segments(entries),
                            is_current: is_today && (cur_h == h0 || cur_h == h1),
                        }
                    })
                    .collect()
            }
            StatsPeriod::Week => (0..7)
                .map(|i| {
                    let d = start + ChronoDuration::days(i);
                    let key = d.format("%Y-%m-%d").to_string();
                    let wd = d.weekday().num_days_from_monday() as usize;
                    let entries: Vec<&SessionEntry> =
                        self.sessions.iter().filter(|e| e.date == key).collect();
                    let m_idx = (d.month() - 1) as usize;
                    ChartBucket {
                        label: s.weekdays[wd].to_string(),
                        tooltip_title: format!("{} {} {}", s.weekdays[wd], d.day(), s.months_short[m_idx]),
                        segments: agg_segments(entries),
                        is_current: d == today,
                    }
                })
                .collect(),
            StatsPeriod::Month => {
                let mut out = Vec::new();
                let mut d = start;
                let m_idx = (start.month() - 1) as usize;
                while d <= end {
                    let key = d.format("%Y-%m-%d").to_string();
                    let entries: Vec<&SessionEntry> =
                        self.sessions.iter().filter(|e| e.date == key).collect();
                    let day_num = d.day();
                    let lbl = if day_num == 1 || day_num % 5 == 0 || d == end {
                        format!("{day_num}")
                    } else {
                        String::new()
                    };
                    out.push(ChartBucket {
                        label: lbl,
                        tooltip_title: format!("{day_num} {}", s.months_full[m_idx]),
                        segments: agg_segments(entries),
                        is_current: d == today,
                    });
                    d += ChronoDuration::days(1);
                }
                out
            }
            StatsPeriod::Year => {
                let year = start.year();
                (1..=12u32)
                    .map(|m| {
                        let prefix = format!("{year:04}-{m:02}-");
                        let entries: Vec<&SessionEntry> = self
                            .sessions
                            .iter()
                            .filter(|e| e.date.starts_with(&prefix))
                            .collect();
                        let mi = (m - 1) as usize;
                        ChartBucket {
                            label: s.months_short[mi].to_string(),
                            tooltip_title: format!("{} {year}", s.months_full[mi]),
                            segments: agg_segments(entries),
                            is_current: year == today.year() && m == today.month(),
                        }
                    })
                    .collect()
            }
        }
    }

    fn period_label(&self, s: Strings) -> String {
        let (start, end) = self.period_date_range();
        match self.stats_period {
            StatsPeriod::Day => {
                let mi = (start.month() - 1) as usize;
                format!("{} {} {}", start.day(), s.months_short[mi], start.year())
            }
            StatsPeriod::Week => {
                let m1 = (start.month() - 1) as usize;
                let m2 = (end.month() - 1) as usize;
                if m1 == m2 {
                    format!("{} - {} {}", start.day(), end.day(), s.months_short[m1])
                } else {
                    format!(
                        "{} {} - {} {}",
                        start.day(),
                        s.months_short[m1],
                        end.day(),
                        s.months_short[m2]
                    )
                }
            }
            StatsPeriod::Month => {
                let mi = (start.month() - 1) as usize;
                format!("{} {}", s.months_full[mi], start.year())
            }
            StatsPeriod::Year => format!("{}", start.year()),
        }
    }

    fn view_stats(&self, p: theme::Palette, s: Strings) -> Element<'_, Message> {
        let period_tabs = container(
            StatsPeriod::ALL.iter().fold(row![].spacing(3), |r, &sp| {
                let active = self.stats_period == sp;
                let lbl = match sp {
                    StatsPeriod::Day => s.period_day,
                    StatsPeriod::Week => s.period_week,
                    StatsPeriod::Month => s.period_month,
                    StatsPeriod::Year => s.period_year,
                };
                r.push(
                    button(
                        text(lbl).size(13).font(if active {
                            Font {
                                weight: Weight::Semibold,
                                ..Font::DEFAULT
                            }
                        } else {
                            Font::DEFAULT
                        }),
                    )
                    .padding([6, 14])
                    .style(theme::segment_button(p, active))
                    .on_press(Message::SetStatsPeriod(sp)),
                )
            }),
        )
        .padding(3)
        .style(move |_| theme::segmented_bar(p));

        let date_nav = row![
            button(
                text("<")
                    .size(13)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
            )
            .width(28)
            .height(28)
            .padding(0)
            .style(theme::stepper_button(p))
            .on_press(Message::ShiftStatsAnchor(-1)),
            container(text(self.period_label(s)).size(13).color(p.text))
                .width(Length::Fixed(148.0))
                .center_x(Length::Fixed(148.0)),
            button(
                text(">")
                    .size(13)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
            )
            .width(28)
            .height(28)
            .padding(0)
            .style(theme::stepper_button(p))
            .on_press(Message::ShiftStatsAnchor(1)),
        ]
        .spacing(6)
        .align_y(Vertical::Center);

        let header = row![
            text(s.stats_title)
                .size(20)
                .font(Font {
                    weight: Weight::Semibold,
                    ..Font::DEFAULT
                })
                .color(p.text),
            Space::with_width(18),
            period_tabs,
            Space::with_width(Length::Fill),
            date_nav,
            Space::with_width(12),
            button(text(s.close).size(13))
                .padding([7, 14])
                .style(theme::ghost_button(p))
                .on_press(Message::CloseOverlay),
        ]
        .align_y(Vertical::Center);

        let entries = self.period_sessions();
        let total_mins: u32 = entries.iter().map(|e| e.minutes).sum();
        let session_count = entries.len();

        let mut active_days = std::collections::BTreeSet::new();
        let mut by_subj: BTreeMap<&str, (u32, u8)> = BTreeMap::new();
        for e in &entries {
            active_days.insert(e.date.as_str());
            let row_entry = by_subj.entry(e.subject.as_str()).or_insert((0, e.color_idx));
            row_entry.0 += e.minutes;
        }
        let avg_mins = if active_days.is_empty() {
            0
        } else {
            total_mins / active_days.len() as u32
        };

        let mut subj_sorted: Vec<(&str, u32, u8)> = by_subj
            .into_iter()
            .map(|(n, (m, c))| (n, m, c))
            .collect();
        subj_sorted.sort_by(|a, b| b.1.cmp(&a.1));

        let top_kpi: Element<'_, Message> = match subj_sorted.first() {
            Some(&(name, mins, cidx)) => {
                let c = subject_color(cidx, p.is_dark);
                column![
                    row![
                        small_dot(c, 8.0),
                        text(name)
                            .size(14)
                            .font(Font {
                                weight: Weight::Semibold,
                                ..Font::DEFAULT
                            })
                            .color(p.text),
                    ]
                    .spacing(6)
                    .align_y(Vertical::Center),
                    text(format_hm(mins, s)).size(11).color(p.muted),
                ]
                .spacing(2)
                .into()
            }
            None => text("-").size(20).color(p.muted).into(),
        };

        let kpis = row![
            kpi_box(p, s.kpi_total, text(format_hm(total_mins, s)).size(20).font(Font { weight: Weight::Semibold, ..Font::DEFAULT }).color(p.text).into()),
            kpi_box(p, s.kpi_sessions, text(format!("{session_count}")).size(20).font(Font { weight: Weight::Semibold, ..Font::DEFAULT }).color(p.text).into()),
            kpi_box(p, s.kpi_average, text(format_hm(avg_mins, s)).size(20).font(Font { weight: Weight::Semibold, ..Font::DEFAULT }).color(p.text).into()),
            kpi_box(p, s.kpi_top, top_kpi),
        ]
        .spacing(12);

        let buckets = self.build_chart_buckets(p, s);
        let chart = canvas(AnalyticsChart {
            buckets,
            track_color: p.bg,
            hover_band_color: Color { a: 0.06, ..p.text },
            grid_color: Color { a: 0.12, ..p.muted },
            label_color: p.muted,
            value_color: p.text,
            tooltip_bg: if p.is_dark { p.soft } else { p.surface },
            tooltip_shadow: p.shadow,
            hour_unit: s.hour_unit,
            min_unit: s.min_unit,
        })
        .width(Length::Fill)
        .height(210);

        let left_breakdown: Element<'_, Message> = if subj_sorted.is_empty() {
            container(text(s.empty_sessions).size(13).color(p.muted))
                .padding([24, 0])
                .center_x(Length::Fill)
                .into()
        } else {
            let rows = subj_sorted
                .iter()
                .fold(column![].spacing(10), |col, &(name, mins, cidx)| {
                    let c = subject_color(cidx, p.is_dark);
                    let pct = if total_mins > 0 {
                        (mins as f32 / total_mins as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let pct_int = (pct * 100.0).round() as u32;
                    let bar_w = 240.0;
                    let fill_w = (bar_w * pct).round().max(4.0);

                    col.push(
                        column![
                            row![
                                small_dot(c, 8.0),
                                text(name).size(13).color(p.text).width(Length::Fill),
                                text(format!("{pct_int}%")).size(12).color(p.muted),
                                Space::with_width(8),
                                text(format_hm(mins, s))
                                    .size(12)
                                    .font(Font {
                                        weight: Weight::Semibold,
                                        ..Font::DEFAULT
                                    })
                                    .color(p.text),
                            ]
                            .spacing(7)
                            .align_y(Vertical::Center),
                            container(
                                container(Space::new(fill_w, 6.0))
                                    .style(move |_| theme::progress_fill_style(c)),
                            )
                            .width(Length::Fixed(bar_w))
                            .height(Length::Fixed(6.0))
                            .style(move |_| theme::progress_track_style(p)),
                        ]
                        .spacing(5),
                    )
                });
            scrollable(rows)
                .height(Length::Fixed(180.0))
                .style(theme::clean_scrollable(p))
                .into()
        };

        let right_records: Element<'_, Message> = if entries.is_empty() {
            container(text(s.empty_sessions).size(13).color(p.muted))
                .padding([24, 0])
                .center_x(Length::Fill)
                .into()
        } else {
            let list = entries
                .iter()
                .rev()
                .take(80)
                .fold(column![].spacing(6), |col, e| {
                    let c = subject_color(e.color_idx, p.is_dark);
                    let time_tag = if self.stats_period == StatsPeriod::Day {
                        e.finished_at.clone()
                    } else {
                        let short_d = e.date.get(5..10).unwrap_or(&e.date);
                        format!("{short_d} {}", e.finished_at)
                    };
                    col.push(
                        container(
                            row![
                                small_dot(c, 7.0),
                                text(time_tag).size(11).color(p.muted),
                                text(&e.subject).size(12).color(p.text).width(Length::Fill),
                                text(format_hm(e.minutes, s)).size(12).color(p.muted),
                            ]
                            .spacing(8)
                            .align_y(Vertical::Center),
                        )
                        .padding([8, 12])
                        .style(move |_| theme::row_card(p)),
                    )
                });
            scrollable(list)
                .height(Length::Fixed(180.0))
                .style(theme::clean_scrollable(p))
                .into()
        };

        let bottom_cols = row![
            column![
                text(s.by_subject).size(13).color(p.muted),
                Space::with_height(10),
                left_breakdown,
            ]
            .width(Length::FillPortion(1)),
            Space::with_width(24),
            column![
                row![
                    text(s.sessions_list).size(13).color(p.muted),
                    Space::with_width(Length::Fill),
                    if !entries.is_empty() {
                        button(text(s.clear).size(12))
                            .padding([4, 10])
                            .style(theme::danger_button(p))
                            .on_press(Message::RequestClearPeriod)
                    } else {
                        button(text("")).padding(0).style(theme::ghost_button(p))
                    },
                ]
                .align_y(Vertical::Center),
                Space::with_height(6),
                right_records,
            ]
            .width(Length::FillPortion(1)),
        ];

        let panel = container(
            column![
                header,
                Space::with_height(18),
                kpis,
                Space::with_height(18),
                chart,
                Space::with_height(18),
                bottom_cols,
            ]
            .width(Length::Fixed(860.0)),
        )
        .padding(26)
        .style(move |_| theme::surface_card(p));

        container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }

    fn view_sound(&self, p: theme::Palette, s: Strings) -> Element<'_, Message> {
        let header = row![
            text(s.sound_title)
                .size(20)
                .font(Font {
                    weight: Weight::Semibold,
                    ..Font::DEFAULT
                })
                .color(p.text),
            Space::with_width(Length::Fill),
            button(text(s.close).size(13))
                .padding([7, 14])
                .style(theme::ghost_button(p))
                .on_press(Message::CloseOverlay),
        ]
        .align_y(Vertical::Center);

        let presets = row![
            button(text(s.sound_off).size(13))
                .padding([8, 14])
                .style(theme::secondary_button(p))
                .on_press(Message::SoundPreset(0.0, 0.0, 0.0)),
            button(text(s.preset_rain).size(13))
                .padding([8, 14])
                .style(theme::secondary_button(p))
                .on_press(Message::SoundPreset(0.55, 0.0, 0.15)),
            button(text(s.preset_deep).size(13))
                .padding([8, 14])
                .style(theme::secondary_button(p))
                .on_press(Message::SoundPreset(0.25, 0.50, 0.20)),
            Space::with_width(Length::Fill),
            button(
                text(if self.settings.sound_muted {
                    s.sound_unmute
                } else {
                    s.sound_mute
                })
                .size(13),
            )
            .padding([8, 14])
            .style(theme::ghost_button(p))
            .on_press(Message::ToggleMute),
        ]
        .spacing(8)
        .align_y(Vertical::Center);

        let sliders = column![
            mixer_row(p, s.sound_rain, self.settings.rain_vol, Message::SetRain),
            mixer_row(p, s.sound_brown, self.settings.brown_vol, Message::SetBrown),
            mixer_row(p, s.sound_room, self.settings.room_vol, Message::SetRoom),
        ]
        .spacing(16);

        let panel = container(
            column![
                header,
                Space::with_height(18),
                presets,
                Space::with_height(24),
                sliders,
            ]
            .width(Length::Fixed(460.0)),
        )
        .padding(28)
        .style(move |_| theme::surface_card(p));

        container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }

    fn view_settings(&self, p: theme::Palette, s: Strings) -> Element<'_, Message> {
        let header = row![
            text(s.settings_title)
                .size(20)
                .font(Font {
                    weight: Weight::Semibold,
                    ..Font::DEFAULT
                })
                .color(p.text),
            Space::with_width(Length::Fill),
            button(text(s.close).size(13))
                .padding([7, 14])
                .style(theme::ghost_button(p))
                .on_press(Message::CloseOverlay),
        ]
        .align_y(Vertical::Center);

        let lang_row = row![
            text(s.lang_label).size(14).color(p.text),
            Space::with_width(Length::Fill),
            container(
                row![
                    button(text("TR").size(12))
                        .padding([6, 14])
                        .style(theme::segment_button(p, self.settings.lang == Lang::Tr))
                        .on_press(Message::SetLang(Lang::Tr)),
                    button(text("EN").size(12))
                        .padding([6, 14])
                        .style(theme::segment_button(p, self.settings.lang == Lang::En))
                        .on_press(Message::SetLang(Lang::En)),
                ]
                .spacing(2),
            )
            .padding(3)
            .style(move |_| theme::segmented_bar(p)),
        ]
        .align_y(Vertical::Center);

        let theme_chip = |id: ThemeId| -> Element<'_, Message> {
            let tp = id.palette();
            let active = self.settings.theme == id;
            button(
                column![
                    row![small_dot(tp.bg, 14.0), small_dot(tp.accent, 14.0)].spacing(5),
                    text(id.label(s)).size(12).color(p.text),
                ]
                .spacing(6)
                .align_x(Horizontal::Center),
            )
            .padding([10, 12])
            .width(Length::FillPortion(1))
            .style(theme::theme_chip_button(p, active))
            .on_press(Message::SetTheme(id))
            .into()
        };

        let theme_chips = column![
            row![
                theme_chip(ThemeId::ALL[0]),
                theme_chip(ThemeId::ALL[1]),
                theme_chip(ThemeId::ALL[2]),
            ]
            .spacing(8),
            row![
                theme_chip(ThemeId::ALL[3]),
                theme_chip(ThemeId::ALL[4]),
                theme_chip(ThemeId::ALL[5]),
            ]
            .spacing(8),
        ]
        .spacing(8);

        let presets = row![
            button(text("25 / 5").size(13))
                .padding([7, 14])
                .style(theme::secondary_button(p))
                .on_press(Message::ApplyPreset(25, 5, 15)),
            button(text("50 / 10").size(13))
                .padding([7, 14])
                .style(theme::secondary_button(p))
                .on_press(Message::ApplyPreset(50, 10, 20)),
            button(text("90 / 20").size(13))
                .padding([7, 14])
                .style(theme::secondary_button(p))
                .on_press(Message::ApplyPreset(90, 20, 30)),
        ]
        .spacing(8);

        let steppers = column![
            stepper_row(
                p,
                s.focus_min_label,
                format!("{} {}", self.settings.focus_min, s.min_unit),
                Message::AdjustFocus(-5),
                Message::AdjustFocus(5),
            ),
            stepper_row(
                p,
                s.short_break_label,
                format!("{} {}", self.settings.short_break_min, s.min_unit),
                Message::AdjustShortBreak(-1),
                Message::AdjustShortBreak(1),
            ),
            stepper_row(
                p,
                s.long_break_label,
                format!("{} {}", self.settings.long_break_min, s.min_unit),
                Message::AdjustLongBreak(-5),
                Message::AdjustLongBreak(5),
            ),
            stepper_row(
                p,
                s.interval_label,
                format!("{}", self.settings.long_break_interval),
                Message::AdjustInterval(-1),
                Message::AdjustInterval(1),
            ),
        ]
        .spacing(10);

        let toggles = column![
            row![
                text(s.flow_mode_label).size(14).color(p.text),
                Space::with_width(Length::Fill),
                toggler(self.settings.flow_mode)
                    .on_toggle(Message::ToggleFlowMode)
                    .size(21.0)
                    .style(theme::modern_toggler(p)),
            ]
            .align_y(Vertical::Center),
            row![
                text(s.auto_start_label).size(14).color(p.text),
                Space::with_width(Length::Fill),
                toggler(self.settings.auto_start)
                    .on_toggle(Message::ToggleAutoStart)
                    .size(21.0)
                    .style(theme::modern_toggler(p)),
            ]
            .align_y(Vertical::Center),
            row![
                text(s.chime_label).size(14).color(p.text),
                Space::with_width(Length::Fill),
                toggler(self.settings.chime_enabled)
                    .on_toggle(Message::ToggleChime)
                    .size(21.0)
                    .style(theme::modern_toggler(p)),
            ]
            .align_y(Vertical::Center),
        ]
        .spacing(12);

        let panel = container(
            column![
                header,
                Space::with_height(16),
                lang_row,
                Space::with_height(16),
                text(s.theme_label).size(13).color(p.muted),
                Space::with_height(8),
                theme_chips,
                Space::with_height(18),
                presets,
                Space::with_height(14),
                steppers,
                Space::with_height(18),
                toggles,
            ]
            .width(Length::Fixed(500.0)),
        )
        .padding(28)
        .style(move |_| theme::surface_card(p));

        container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }
}

fn kpi_box<'a>(
    p: theme::Palette,
    label: &'static str,
    value: Element<'a, Message>,
) -> Element<'a, Message> {
    container(
        column![text(label).size(11).color(p.muted), value]
            .spacing(4)
            .width(Length::Fill),
    )
    .width(Length::FillPortion(1))
    .padding([12, 14])
    .style(move |_| theme::kpi_card(p))
    .into()
}

fn filter_btn(
    label: &'static str,
    filter: TaskFilter,
    current: TaskFilter,
    p: theme::Palette,
) -> Element<'static, Message> {
    let active = filter == current;
    button(
        text(label).size(11).font(if active {
            Font {
                weight: Weight::Semibold,
                ..Font::DEFAULT
            }
        } else {
            Font::DEFAULT
        }),
    )
    .padding([4, 9])
    .style(theme::nav_button(p, active))
    .on_press(Message::SetTaskFilter(filter))
    .into()
}

fn glyph_ctrl_btn(
    glyph: Glyph,
    p: theme::Palette,
    active: bool,
    msg: Message,
) -> Element<'static, Message> {
    button(
        canvas(GlyphIcon {
            glyph,
            color: if active { p.accent } else { p.muted },
        })
        .width(14)
        .height(14),
    )
    .width(30)
    .height(30)
    .style(theme::window_ctrl_button(p))
    .on_press(msg)
    .into()
}

fn mixer_row(
    p: theme::Palette,
    label: &'static str,
    value: f32,
    on_change: fn(f32) -> Message,
) -> Element<'static, Message> {
    row![
        text(label).size(14).color(p.text).width(Length::Fixed(104.0)),
        slider(0.0..=1.0, value, on_change)
            .step(0.01_f32)
            .width(Length::Fill)
            .style(theme::modern_slider(p)),
        text(format!("{}%", (value * 100.0).round() as u32))
            .size(13)
            .color(p.muted)
            .width(Length::Fixed(42.0))
            .align_x(Horizontal::Right),
    ]
    .spacing(14)
    .align_y(Vertical::Center)
    .into()
}

fn stepper_row(
    p: theme::Palette,
    label: &'static str,
    value: String,
    dec: Message,
    inc: Message,
) -> Element<'static, Message> {
    row![
        text(label).size(14).color(p.text),
        Space::with_width(Length::Fill),
        button(
            text("-")
                .size(16)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center),
        )
        .width(32)
        .height(32)
        .style(theme::stepper_button(p))
        .on_press(dec),
        container(text(value).size(14).color(p.text))
            .width(Length::Fixed(64.0))
            .center_x(Length::Fixed(64.0)),
        button(
            text("+")
                .size(16)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center),
        )
        .width(32)
        .height(32)
        .style(theme::stepper_button(p))
        .on_press(inc),
    ]
    .spacing(8)
    .align_y(Vertical::Center)
    .into()
}

fn small_dot(fill: Color, size: f32) -> Element<'static, Message> {
    container(Space::new(0, 0))
        .width(size)
        .height(size)
        .style(move |_| iced::widget::container::Style {
            background: Some(iced::Background::Color(fill)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 999.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn format_mmss(secs: f64) -> String {
    let safe = secs.max(0.0).ceil() as u64;
    let m = safe / 60;
    let s = safe % 60;
    format!("{m:02}:{s:02}")
}

fn format_hm(minutes: u32, s: Strings) -> String {
    if minutes >= 60 {
        let h = minutes / 60;
        let m = minutes % 60;
        if m == 0 {
            format!("{h} {}", s.hour_unit)
        } else {
            format!("{h} {} {m} {}", s.hour_unit, s.min_unit)
        }
    } else {
        format!("{minutes} {}", s.min_unit)
    }
}

fn main() -> iced::Result {
    iced::application(FullFokusApp::title, FullFokusApp::update, FullFokusApp::view)
        .subscription(FullFokusApp::subscription)
        .theme(FullFokusApp::theme)
        .antialiasing(true)
        .window(window::Settings {
            size: MAIN_SIZE,
            min_size: Some(Size::new(920.0, 620.0)),
            decorations: false,
            icon: icon::window_icon_for(ThemeId::Lav),
            ..Default::default()
        })
        .run_with(|| {
            (
                FullFokusApp::new(),
                window::get_oldest().map(Message::WindowId),
            )
        })
}
