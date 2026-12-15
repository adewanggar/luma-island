//! Settings live in the layered notch, with no secondary settings window.
use crate::*;
pub const WIDTH: f32 = 600.0;
pub const HEIGHT: f32 = 286.0;
const RETENTION: [u32; 5] = [1, 24, 168, 720, 0];
pub const TABS: [&str; 5] = ["General", "Features", "Context", "Clipboard", "Appearance"];
pub const LABELS: [[&str; 12]; 4] = [
    [
        "Start with Windows",
        "Idle eyes",
        "Minimal notch",
        "Network notifications",
        "USB & drive notifications",
        "Water reminders",
        "Activity expressions",
        "",
        "",
        "",
        "",
        "",
    ],
    [
        "Music",
        "Focus timer",
        "Water tracker",
        "File shelf",
        "Tasks",
        "Clipboard history",
        "Screenshot & recording",
        "System monitor",
        "Weather & daily overview",
        "Per-app volume mixer",
        "Widgets & marketplace",
        "Quick launcher",
    ],
    [
        "Context-aware notch",
        "Clipboard preview",
        "Meeting microphone",
        "Download progress",
        "Minimal while gaming",
        "Typing expressions",
        "Night Light expressions",
        "",
        "",
        "",
        "",
        "",
    ],
    [
        "Keep clipboard history",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
    ],
];
pub struct Session {
    pub draft: State,
    pub startup: bool,
    pub history: bool,
    pub retention: u32,
    pub tab: usize,
    pub focus: usize,
    pub status: String,
    pub closing: bool,
    previous: HWND,
    pub hex: todo::TextField,
    pub preview_start: Instant,
}
impl Session {
    pub fn value(&self, id: usize) -> bool {
        match self.tab {
            0 => [
                self.startup,
                self.draft.mascot,
                self.draft.minimal,
                self.draft.network_notifications,
                self.draft.device_notifications,
                self.draft.water_reminders,
                self.draft.expressions,
            ][id],
            1 => {
                if id < PAGE_COUNT {
                    self.draft.pages[id]
                } else {
                    self.draft.launcher_enabled
                }
            }
            2 => {
                if id == 0 {
                    self.draft.context_aware
                } else {
                    self.draft.context_features[id - 1]
                }
            }
            _ => self.history,
        }
    }
    pub fn count(&self) -> usize {
        [7, 12, 7, 2, theme::PRESETS.len() + 1][self.tab]
    }
}
pub unsafe fn open(a: &mut App) {
    if !a.dialog.is_null() {
        PostMessageW(a.dialog, WM_CLOSE, 0, 0);
        PostMessageW(a.hwnd, WM_SETTINGS, 0, 0);
        return;
    }
    if a.capture.busy || a.capture.selecting || a.mixer.drag.is_some() {
        return;
    }
    if a.overview.editing() || a.widgets.editing() {
        a.overview.status = "Save or cancel the current editor first.".into();
        a.draw();
        return;
    }
    if let Some(editor) = &mut a.water_editor {
        editor.error = "Save or cancel Water settings first.".into();
        a.draw();
        return;
    }
    if let Some(editor) = &mut a.todo_editor {
        editor.error = "Save or cancel this task before opening Settings.".into();
        a.draw();
        return;
    }
    if a.settings.as_ref().is_some_and(|s| !s.closing) {
        SetForegroundWindow(a.hwnd);
        SetFocus(a.hwnd);
        return;
    }
    let from = a
        .open_anim
        .map(|m| m.size())
        .unwrap_or((a.window_width, a.window_height));
    if let Some(worker) = &a.launcher_worker {
        worker.cancel();
    }
    let previous = a
        .launcher
        .as_ref()
        .map(|s| s.previous)
        .unwrap_or_else(|| GetForegroundWindow());
    a.launcher = None;
    KillTimer(a.hwnd, 3);
    a.settings = Some(Session {
        draft: a.state.clone(),
        hex: todo::TextField::new(&theme::hex(a.state.accent_color)),
        preview_start: Instant::now(),
        startup: startup(),
        history: a.clipboard.index.enabled,
        retention: a.clipboard.index.retention_hours,
        tab: 0,
        focus: usize::MAX,
        status: String::new(),
        previous,
        closing: false,
    });
    a.peek = None;
    a.transition = None;
    a.queued = None;
    a.lyrics = false;
    a.expanded = true;
    a.closing = None;
    a.eyes.update(false, Instant::now());
    a.microphone_notice.dismiss();
    a.open_anim = Some(motion::ShapeMotion {
        start: Instant::now(),
        duration: Duration::from_millis(380),
        from,
        to: (WIDTH, HEIGHT),
        closing: false,
    });
    a.fullscreen = false;
    ShowWindow(a.hwnd, SW_SHOWNOACTIVATE);
    SetForegroundWindow(a.hwnd);
    SetFocus(a.hwnd);
    a.frame_clock.record(Duration::ZERO, from, "settings-open");
    a.animate();
    a.draw();
}
pub unsafe fn close(a: &mut App) {
    let Some(s) = a.settings.as_mut() else {
        return;
    };
    if s.closing {
        return;
    }
    s.closing = true;
    let previous = s.previous;
    let from = a
        .open_anim
        .map(|m| m.size())
        .unwrap_or((a.window_width, a.window_height));
    a.closing = None;
    a.open_anim = Some(motion::ShapeMotion {
        start: Instant::now(),
        duration: Duration::from_millis(300),
        from,
        to: a.closed_size(),
        closing: true,
    });
    a.animate();
    a.draw();
    if !a.synthetic_input
        && GetForegroundWindow() == a.hwnd
        && previous != a.hwnd
        && IsWindow(previous) != 0
    {
        SetForegroundWindow(previous);
    }
}
pub unsafe fn tab(a: &mut App, tab: usize) {
    if let Some(s) = a.settings.as_mut().filter(|s| !s.closing) {
        s.tab = tab.min(TABS.len() - 1);
        s.focus = usize::MAX;
    }
    if preview_active(a) {
        a.animate();
    }
    a.draw();
}
pub unsafe fn toggle(a: &mut App, id: usize) {
    let Some(s) = a.settings.as_mut().filter(|s| !s.closing) else {
        return;
    };
    if id >= s.count() {
        return;
    }
    let value = !s.value(id);
    match s.tab {
        0 => match id {
            0 => s.startup = value,
            1 => s.draft.mascot = value,
            2 => s.draft.minimal = value,
            3 => s.draft.network_notifications = value,
            4 => s.draft.device_notifications = value,
            5 => s.draft.water_reminders = value,
            _ => s.draft.expressions = value,
        },
        1 => {
            if id < PAGE_COUNT {
                s.draft.pages[id] = value;
            } else {
                s.draft.launcher_enabled = value;
            }
        }
        2 => {
            if id == 0 {
                s.draft.context_aware = value;
            } else {
                s.draft.context_features[id - 1] = value;
            }
        }
        _ => s.history = value,
    }
    s.status = "Unsaved changes".into();
    a.draw();
}
pub unsafe fn retention(a: &mut App) {
    if let Some(s) = a.settings.as_mut().filter(|s| !s.closing) {
        let i = RETENTION
            .iter()
            .position(|v| *v == s.retention)
            .unwrap_or(2);
        s.retention = RETENTION[(i + 1) % RETENTION.len()];
        s.status = "Unsaved changes".into();
    }
    a.draw();
}
// Preserve task/water/shelf changes made since the draft was opened.
fn preferences(current: &State, draft: &State) -> State {
    let mut state = current.clone();
    state.pages = draft.pages;
    state.accent_color = theme::normalize(draft.accent_color);
    state.launcher_enabled = draft.launcher_enabled;
    state.context_features = draft.context_features;
    state.context_aware = draft.context_aware;
    state.mascot = draft.mascot;
    state.expressions = draft.expressions;
    state.minimal = draft.minimal;
    state.network_notifications = draft.network_notifications;
    state.device_notifications = draft.device_notifications;
    state.water_reminders = draft.water_reminders;
    if state.water_reminders && !current.water_reminders {
        state.schedule_water();
    }
    state
}
pub unsafe fn save(a: &mut App) {
    let Some(s) = a.settings.as_ref().filter(|s| !s.closing) else {
        return;
    };
    if theme::parse(&s.hex.text()).is_none() {
        a.settings.as_mut().unwrap().status = "Use six HEX digits, for example B6A0FF.".into();
        tab(a, 4);
        hex_focus(a);
        return;
    }
    if !s.draft.pages[6] && a.capture.recording() {
        a.settings.as_mut().unwrap().status = "Stop the recording before disabling Capture.".into();
        a.draw();
        return;
    }
    let state = preferences(&a.state, &s.draft);
    let (start, history, retention) = (s.startup, s.history, s.retention);
    if start != startup() {
        set_startup(start);
    }
    if start != startup() {
        a.settings.as_mut().unwrap().status = "Could not update Windows startup.".into();
        a.draw();
        return;
    }
    if let Err(error) = a.store.save(&state) {
        log(&error);
        a.settings.as_mut().unwrap().status = "Could not save settings. Please try again.".into();
        a.draw();
        return;
    }
    let old = a.compact();
    let launcher_changed = state.launcher_enabled != a.state.launcher_enabled;
    let master_changed = state.context_aware != a.state.context_aware;
    let context_changed = master_changed
        || [state.context_feature(1), state.context_feature(2)]
            != [a.state.context_feature(1), a.state.context_feature(2)];
    a.state = state;
    a.configure_activity();
    a.clipboard.suspended = !a.state.pages[5];
    a.clipboard.new_preview = None;
    let saved = a.clipboard.configure(history, retention);
    if context_changed {
        if let Some(worker) = &a.context_worker {
            if master_changed {
                let _ = worker
                    .tx
                    .send(context::Command::Enable(a.state.context_aware));
            }
            let _ = worker.tx.send(context::Command::Features([
                a.state.context_feature(1),
                a.state.context_feature(2),
            ]));
        }
        if !a.state.context_feature(1) {
            a.context.microphone = None;
            a.context.error.clear();
        }
        if !a.state.context_feature(2) {
            a.context.download = None;
            a.context.finished = None;
        }
    }
    a.game_active = a.state.context_feature(3) && a.game_foreground;
    if !a.state.pages[1] && a.focus.running {
        a.focus.toggle();
    }
    if a.state.pages[0] && a.worker.is_none() && !a.preview {
        a.worker = Some(MediaWorker::start(a.hwnd as isize));
    } else if !a.state.pages[0] {
        a.worker = None;
        a.media = MediaState::default();
        a.current_art = 0;
        a.cover_change = None;
        a.play_fade.finish(false);
        if let Some(r) = &mut a.renderer {
            r.remove_image("album");
            r.remove_image("prior_cover");
        }
    }
    if !a.page_enabled(a.page) {
        a.page = a.active_pages().first().copied().unwrap_or(0);
    }
    if launcher_changed && !a.synthetic_input && !a.preview {
        UnregisterHotKey(a.hwnd, 2);
        if a.state.launcher_enabled {
            launcher::register(a);
        }
    }
    if !a.state.launcher_enabled {
        a.launcher_worker = None;
    }
    a.eyes.update(false, Instant::now());
    a.compact_changed(old);
    a.settings.as_mut().unwrap().status = if saved {
        "Settings saved"
    } else {
        "Clipboard settings could not be saved. Retry Save."
    }
    .into();
    a.draw();
}
pub unsafe fn key(a: &mut App, key: u16) {
    let Some(s) = a.settings.as_mut().filter(|s| !s.closing) else {
        return;
    };
    if s.tab == 4 && s.focus == theme::PRESETS.len() {
        let field = &mut s.hex;
        let extend = GetKeyState(VK_SHIFT as i32) < 0;
        match key {
            VK_LEFT => field.move_to(field.cursor.saturating_sub(1), extend),
            VK_RIGHT => field.move_to(field.cursor + 1, extend),
            VK_HOME => field.move_to(0, extend),
            VK_END => field.move_to(field.chars.len(), extend),
            VK_DELETE => {
                field.erase(false);
                update_hex(s);
            }
            _ => {
                match key {
                    VK_TAB | VK_UP | VK_DOWN | VK_ESCAPE | VK_RETURN => {}
                    _ => return,
                };
                key_outer(a, key);
                return;
            }
        }
        a.draw();
        return;
    }
    key_outer(a, key);
}
unsafe fn key_outer(a: &mut App, key: u16) {
    let Some(s) = a.settings.as_mut().filter(|s| !s.closing) else {
        return;
    };
    match key {
        VK_ESCAPE => close(a),
        VK_LEFT | VK_RIGHT => {
            let index = (s.tab + if key == VK_RIGHT { 1 } else { TABS.len() - 1 }) % TABS.len();
            tab(a, index);
        }
        VK_TAB | VK_DOWN | VK_UP => {
            let count = s.count() + 2;
            let backwards = key == VK_UP || (key == VK_TAB && GetKeyState(VK_SHIFT as i32) < 0);
            s.focus = if s.focus == usize::MAX {
                if backwards {
                    count - 1
                } else {
                    0
                }
            } else {
                (s.focus + if backwards { count - 1 } else { 1 }) % count
            };
            a.draw();
        }
        VK_SPACE => {
            let focus = s.focus;
            if focus == s.count() {
                close(a);
            } else if focus == s.count() + 1 {
                save(a);
            } else if s.tab == 4 {
                if focus < theme::PRESETS.len() {
                    color(a, focus);
                } else {
                    hex_focus(a);
                }
            } else if s.tab == 3 && focus == 1 {
                retention(a);
            } else {
                toggle(a, focus);
            }
        }
        VK_RETURN => save(a),
        _ => {}
    }
}
pub fn preview_active(a: &App) -> bool {
    !a.session_locked
        && !a.fullscreen
        && a.settings
            .as_ref()
            .is_some_and(|s| s.tab == 4 && !s.closing)
}
pub unsafe fn color(a: &mut App, index: usize) {
    let Some((_, color)) = theme::PRESETS.get(index) else {
        return;
    };
    if let Some(s) = a.settings.as_mut().filter(|s| !s.closing) {
        s.draft.accent_color = *color;
        s.hex = todo::TextField::new(&theme::hex(*color));
        s.focus = index;
        s.status = "Unsaved changes".into();
    }
    a.draw();
}
pub unsafe fn hex_focus(a: &mut App) {
    if let Some(s) = a.settings.as_mut().filter(|s| !s.closing) {
        s.focus = theme::PRESETS.len();
        s.hex.anchor = 0;
        s.hex.cursor = s.hex.chars.len();
    }
    SetFocus(a.hwnd);
    a.draw();
}
fn update_hex(s: &mut Session) {
    if let Some(color) = theme::parse(&s.hex.text()) {
        s.draft.accent_color = color;
        s.status = "Unsaved changes".into();
    } else {
        s.status = "Use six HEX digits, for example B6A0FF.".into();
    }
}
pub unsafe fn character(a: &mut App, code: u16) {
    let paste = if code == 22 {
        todo::read_clipboard(a.hwnd)
    } else {
        None
    };
    let Some(s) = a
        .settings
        .as_mut()
        .filter(|s| !s.closing && s.tab == 4 && s.focus == theme::PRESETS.len())
    else {
        return;
    };
    match code {
        1 => {
            s.hex.anchor = 0;
            s.hex.cursor = s.hex.chars.len();
        }
        8 => s.hex.erase(true),
        22 => {
            if let Some(text) = paste {
                if let Some(color) = theme::parse(&text) {
                    s.hex = todo::TextField::new(&theme::hex(color));
                }
            }
        }
        _ => {
            if let Some(c) = char::from_u32(code as u32).filter(|c| c.is_ascii_hexdigit()) {
                s.hex.insert(&c.to_ascii_uppercase().to_string(), 6);
            } else {
                return;
            }
        }
    }
    update_hex(s);
    a.draw();
}
pub fn retention_label(hours: u32) -> &'static str {
    match hours {
        1 => "1 hour",
        24 => "1 day",
        720 => "30 days",
        0 => "Never",
        _ => "7 days",
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_profiles_enable_new_features() {
        let state: State = serde_json::from_str(r#"{"Mascot":false}"#).unwrap();
        assert_eq!(state.active_pages(), (0..11).collect::<Vec<_>>());
        assert!(state.launcher_enabled && state.context_features.iter().all(|on| *on));
        assert!(!state.mascot);
        assert_eq!(state.accent_color, theme::DEFAULT);
        assert!(state.expressions);
    }
    #[test]
    fn save_preserves_live_user_data_and_all_pages_can_be_disabled() {
        let mut current = State::default();
        let mut draft = current.clone();
        draft.pages = [false; 11];
        draft.expressions = false;
        draft.accent_color = 0x55b6a0ff;
        current.drink();
        current.todos.push(model::Todo {
            title: "Keep this task".into(),
            ..Default::default()
        });
        let saved = preferences(&current, &draft);
        assert!(saved.active_pages().is_empty());
        assert_eq!(saved.water.len(), 1);
        assert_eq!(saved.todos[0].title, "Keep this task");
        assert!(!saved.context_feature(0));
        assert!(!saved.expressions);
        assert_eq!(saved.accent_color, 0xffb6a0ff);
    }
}
