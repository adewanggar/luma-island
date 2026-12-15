#![cfg_attr(not(test), windows_subsystem = "windows")]
#![allow(non_snake_case)]
mod activity;
mod agenda;
mod bluetooth;
mod capture;
mod clipboard;
mod context;
mod devices;
mod diagnostics;
mod dialogs;
mod dock;
mod dropfiles;
mod eyes;
mod foreground;
mod graphics;
mod launcher;
mod lyrics;
mod media;
mod mixer;
mod model;
mod motion;
mod network;
mod notice_eyes;
mod overview;
mod pixels;
#[cfg(debug_assertions)]
mod promo;
mod reactions;
mod settings;
mod system_monitor;
mod theme;
mod todo;
mod ui;
mod visualizer;
mod water;
mod weather;
mod widget_builder;
mod widget_layout;
mod widgets;
use chrono::{Local, Timelike};
use graphics::*;
use media::*;
use model::*;
use std::{
    cell::RefCell,
    ffi::OsStr,
    os::windows::ffi::OsStrExt,
    path::PathBuf,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::*, Power::*, Registry::*, Threading::*},
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};
const WM_MOUSELEAVE: u32 = 0x02a3;
#[link(name = "user32")]
extern "system" {
    fn MessageBeep(kind: u32) -> i32;
}
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(sound: *const u16, module: HMODULE, flags: u32) -> i32;
}

// Keep the WAV in static storage until Windows finishes asynchronous playback.
fn play_focus_chime() -> bool {
    const SND_ASYNC: u32 = 1;
    const SND_NODEFAULT: u32 = 2;
    const SND_MEMORY: u32 = 4;
    static CHIME: &[u8] = include_bytes!("../../assets/focus-complete.wav");
    unsafe {
        PlaySoundW(
            CHIME.as_ptr().cast(),
            null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        ) != 0
    }
}
pub const WM_MEDIA: u32 = WM_APP + 1;
const WM_TRAY: u32 = WM_APP + 2;
const WM_NETWORK: u32 = WM_APP + 4;
pub const WM_CLIPBOARD_READY: u32 = WM_APP + 5;
pub const WM_SYSTEM_MONITOR: u32 = WM_APP + 16;
pub const WM_WEATHER: u32 = WM_APP + 17;
pub const WM_BLUETOOTH: u32 = WM_APP + 15;
pub const WM_SESSION: u32 = reactions::WM_SESSION;
pub const WM_CAPTURE_READY: u32 = WM_APP + 6;
pub const WM_CAPTURE_SELECTION: u32 = WM_APP + 7;
pub const WM_FOREGROUND_CHANGED: u32 = WM_APP + 8;
pub const PAGE_COUNT: usize = 11;
pub const WM_MIXER_READY: u32 = WM_APP + 18;
pub const WM_WIDGETS_READY: u32 = WM_APP + 19;
const WM_TEST_STATE: u32 = WM_APP + 20;
const PREVIEW_TIMEOUT_TIMER: usize = 7;
const SHORT_PREVIEW_DURATION: Duration = Duration::from_millis(700);
pub const WM_SETTINGS: u32 = WM_APP + 9;
pub const WM_CONTEXT_READY: u32 = WM_APP + 10;
pub const WM_LAUNCHER: u32 = WM_APP + 11;
pub const WM_LAUNCHER_RESULTS: u32 = WM_APP + 12;
const BRIGHTNESS_GUID: windows_sys::core::GUID =
    windows_sys::core::GUID::from_u128(0x8ffee2c6_2d01_46be_adb9_398addc5b4ff);
#[link(name = "iphlpapi")]
extern "system" {
    fn NotifyIpInterfaceChange(
        family: u16,
        callback: Option<
            unsafe extern "system" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, i32),
        >,
        context: *mut std::ffi::c_void,
        initial: u8,
        handle: *mut HANDLE,
    ) -> u32;
    fn CancelMibChangeNotify2(handle: HANDLE) -> u32;
}
unsafe extern "system" fn network_changed(
    context: *mut std::ffi::c_void,
    _: *mut std::ffi::c_void,
    _: i32,
) {
    PostMessageW(context, WM_NETWORK, 0, 0);
}
thread_local! {pub static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}
pub fn log(message: &str) {
    let root = Store::new().root;
    std::fs::create_dir_all(&root).ok();
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("error.log"))
    {
        writeln!(f, "{message}").ok();
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Settings,
    SettingsTab(usize),
    SettingsToggle(usize),
    SettingsRetention,
    SettingsColor(usize),
    SettingsHex,
    SettingsSave,
    SettingsClose,
    Page(i32),
    Dot(usize),
    Widget(widgets::Control),
    Builder(widget_builder::Control),
    MixerLevel(usize),
    MixerMute(usize),
    MediaPlay,
    MediaPrevious,
    MediaNext,
    Seek,
    ToggleLyrics,
    LyricsRetry,
    LyricsFollow,
    LyricsAlign,
    LyricsReset,
    Lyric(usize),
    FocusToggle,
    FocusReset,
    FocusShort,
    FocusWork,
    Drink,
    WaterSettings,
    WaterField(usize),
    WaterSave,
    WaterCancel,
    WaterReset,
    WaterToggle,
    WaterView,
    TodoAdd,
    TodoEdit(usize),
    TodoToggle(usize),
    TodoDelete(usize),
    TodoField(usize),
    TodoSave,
    TodoCancel,
    ShelfAdd,
    ShelfOpen(usize),
    ShelfRemove(usize),
    ShelfClear,
    ClipCopy(usize),
    ClipPin(usize),
    ClipDelete(usize),
    ClipClear,
    ClipRetention,
    ClipToggle,
    CaptureStart(capture::Task, bool),
    CaptureStop,
    CaptureOpenImage,
    CaptureOpenVideo,
    CaptureFolder(capture::Task),
    Snooze,
    LauncherQuery,
    LauncherRun(usize),
    LauncherPin(usize),
    ContextOpen,
    ContextMute,
    WeatherCity,
    WeatherChoose(usize),
    WeatherRefresh,
    WeatherAttribution,
    WeatherCitiesAttribution,
    OverviewField(usize),
    OverviewCancel,
    OverviewTask(usize),
    CalendarMonth(i32),
    CalendarDay(usize),
    CalendarToday,
    AgendaAdd,
    AgendaSave,
    AgendaRemove(usize),
    AgendaImport,
    Menu,
}
#[derive(Clone, Copy)]
pub struct Hit {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub action: Action,
}
impl Hit {
    fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}
pub struct Transition {
    pub from: usize,
    pub start: Instant,
    pub direction: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PeekKind {
    Normal,
    Clipboard,
    Microphone,
    Download,
}
pub struct Peek {
    pub kind: PeekKind,
    pub avatar: notice_eyes::Face,
    pub started: Instant,
    pub title: String,
    pub subtitle: String,
    pub color: u32,
    pub until: Instant,
    pub water: bool,
}
pub struct App {
    pub hwnd: HWND,
    pub scale: f32,
    pub left: i32,
    pub state: State,
    pub store: Store,
    pub focus: FocusTimer,
    focus_digits: Option<u64>,
    focus_roll: Option<Instant>,
    pub mixer: mixer::Mixer,
    pub widgets: widgets::Widgets,
    pub media: MediaState,
    pub visualizer_started: Instant,
    pub worker: Option<MediaWorker>,
    pub renderer: Option<Renderer>,
    pub hits: Vec<Hit>,
    pub page: usize,
    pub expanded: bool,
    pub lyrics: bool,
    pub water_view: bool,
    pub transition: Option<Transition>,
    pub queued: Option<(usize, i32)>,
    pub peek: Option<Peek>,
    pub shelf_scroll: usize,
    pub shelf_drag_active: bool,
    pub shelf_ripple: Option<dropfiles::Ripple>,
    pub todo_scroll: usize,
    pub water_editor: Option<water::Editor>,
    pub todo_editor: Option<todo::InlineEditor>,
    pub lyric_view: ui::lyric_panel::View,
    pub hover: bool,
    nav_edge: i8,
    water_fill: Option<(Instant, f32)>,
    nav_footer: bool,
    arrow_fade: motion::Fade,
    dot_fade: motion::Fade,
    task_smile: Option<Instant>,
    pub mouse_down: Option<(f32, f32, Option<Action>)>,
    pub drag_started: bool,
    pub closing: Option<Instant>,
    pub open_anim: Option<motion::ShapeMotion>,
    pub frame_clock: motion::FrameClock,
    pub window_width: f32,
    pub window_height: f32,
    pub last_minute: u32,
    pub dialog: HWND,
    pub preview: bool,
    pub synthetic_input: bool,
    pub current_art: usize,
    cover_change: Option<Instant>,
    track_since: Instant,
    play_fade: motion::Fade,
    pub tray_icon: HICON,
    pub fullscreen: bool,
    pub network: network::Monitor,
    pub devices: devices::Monitor,
    pub overview: overview::Overview,
    pub monitor_worker: Option<system_monitor::Worker>,
    pub monitor: system_monitor::Snapshot,
    pub monitor_visible: bool,
    pub eyes: eyes::Eyes,
    pub reactions: reactions::Engine,
    pub wifi: network::Monitor,
    pub bluetooth: Option<bluetooth::Watcher>,
    pub bluetooth_retry: Instant,
    pub cpu: reactions::Cpu,
    pub memory_pressure: activity::MemoryPressure,
    pub typing: activity::Typing,
    pub keyboard: Option<activity::Keyboard>,
    pub keyboard_retry: Instant,
    pub night_light: Option<activity::NightLight>,
    pub night_retry: Instant,
    pub internet: network::Monitor,
    pub cpu_sample_at: Instant,
    pub session_locked: bool,
    pub last_muted: Option<bool>,
    pub browser_active: bool,
    pub game_foreground: bool,
    pub game_active: bool,
    pub context_worker: Option<context::Worker>,
    pub context: context::Snapshot,
    pub context_status: String,
    pub launcher: Option<launcher::Session>,
    pub settings: Option<settings::Session>,
    pub launcher_worker: Option<launcher::Worker>,
    pub launcher_favorites: Vec<launcher::Entry>,
    pub launcher_seq: u64,
    pub launcher_shortcut: String,
    pub microphone_notice: context::MicrophoneNotice,
    pub context_started: Instant,
    pub foreground_enabled: bool,
    pub last_foreground: HWND,
    pub last_foreground_pid: u32,
    pub last_power: (u8, u8),
    pub last_caps: bool,
    pub last_language: usize,
    pub volume: Option<windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume>,
    pub last_volume: Option<i32>,
    pub last_brightness: Option<u8>,
    pub last_wheel: Instant,
    pub clipboard: clipboard::History,
    pub capture: capture::Capture,
    pub hover_buttons: Vec<(Action, f32, f32, Instant)>,
    pub hover_target: Option<Action>,
}
impl App {
    pub unsafe fn new(hwnd: HWND, scale: f32, preview: bool) -> Result<Self, String> {
        let store = Store::new();
        let state = store.load();
        let width = (640.0 * scale).round() as i32;
        let height = (300.0 * scale).round() as i32;
        let left = (GetSystemMetrics(SM_CXSCREEN) - width) / 2;
        let renderer = Renderer::new(width, height, scale)?;
        let mut power: SYSTEM_POWER_STATUS = std::mem::zeroed();
        if GetSystemPowerStatus(&mut power) == 0 {
            power.ACLineStatus = 255;
        }
        let mut mode = motion::PowerMode::detect(&power);
        if std::env::var_os("LUMA_SYNTHETIC_INPUT").is_some() {
            mode = match std::env::var("LUMA_TEST_BATTERY").as_deref() {
                Ok("1") => motion::PowerMode::Battery,
                Ok("saver") => motion::PowerMode::Saver,
                _ => mode,
            };
        }
        let volume = audio_endpoint();
        let last_volume = audio_volume(&volume);
        let mut clipboard = clipboard::History::new(store.root.clone(), hwnd as isize);
        clipboard.suspended = !state.pages[5];
        let capture = capture::Capture::new(store.root.clone());
        let launcher_favorites = launcher::load(&store.root);
        let overview = overview::Overview::new(&store.root);
        let widgets = widgets::Widgets::new(&store.root);
        Ok(Self {
            hwnd,
            scale,
            left,
            state,
            store,
            focus: FocusTimer::default(),
            focus_digits: None,
            focus_roll: None,
            mixer: mixer::Mixer::default(),
            widgets,
            media: MediaState::default(),
            visualizer_started: Instant::now(),
            worker: None,
            renderer: Some(renderer),
            hits: Vec::new(),
            page: 0,
            expanded: false,
            lyrics: false,
            water_view: false,
            transition: None,
            queued: None,
            peek: None,
            shelf_scroll: 0,
            shelf_drag_active: false,
            shelf_ripple: None,
            todo_scroll: 0,
            water_editor: None,
            todo_editor: None,
            lyric_view: Default::default(),
            hover: false,
            nav_edge: 0,
            water_fill: None,
            nav_footer: false,
            arrow_fade: Default::default(),
            dot_fade: Default::default(),
            task_smile: None,
            mouse_down: None,
            drag_started: false,
            closing: None,
            open_anim: None,
            frame_clock: motion::FrameClock::new(mode)?,
            window_width: 150.0,
            window_height: 30.0,
            last_minute: Local::now().minute(),
            dialog: null_mut(),
            preview,
            synthetic_input: std::env::var_os("LUMA_SYNTHETIC_INPUT").is_some(),
            current_art: 0,
            cover_change: None,
            track_since: Instant::now(),
            play_fade: Default::default(),
            tray_icon: null_mut(),
            fullscreen: false,
            network: network::Monitor::new(network::snapshot()),
            devices: devices::Monitor::default(),
            overview,
            monitor_worker: None,
            monitor: system_monitor::Snapshot::default(),
            monitor_visible: false,
            eyes: eyes::Eyes::default(),
            reactions: reactions::Engine::default(),
            wifi: network::Monitor::new(network::wifi_snapshot()),
            bluetooth: None,
            bluetooth_retry: Instant::now() - Duration::from_secs(31),
            cpu: reactions::Cpu::default(),
            memory_pressure: activity::MemoryPressure::default(),
            typing: activity::Typing::default(),
            keyboard: None,
            keyboard_retry: Instant::now() - Duration::from_secs(30),
            night_light: None,
            night_retry: Instant::now() - Duration::from_secs(30),
            internet: network::Monitor::new(network::internet_snapshot()),
            cpu_sample_at: Instant::now() - Duration::from_secs(6),
            session_locked: false,
            last_muted: volume
                .as_ref()
                .and_then(|v| v.GetMute().ok())
                .map(|v| v.as_bool()),
            browser_active: false,
            game_foreground: false,
            game_active: false,
            context_worker: None,
            context: context::Snapshot::default(),
            context_status: String::new(),
            launcher: None,
            settings: None,
            launcher_worker: None,
            launcher_favorites,
            launcher_seq: 0,
            launcher_shortcut: "Alt + Space".into(),
            microphone_notice: context::MicrophoneNotice::default(),
            context_started: Instant::now(),
            foreground_enabled: !preview
                && std::env::var("LUMA_TEST_FOREGROUND")
                    .map(|v| v == "1")
                    .unwrap_or_else(|_| std::env::var_os("LUMA_SYNTHETIC_INPUT").is_none()),
            last_foreground: null_mut(),
            last_foreground_pid: 0,
            last_power: (power.ACLineStatus, power.BatteryLifePercent),
            last_caps: GetKeyState(VK_CAPITAL as i32) & 1 != 0,
            last_language: GetKeyboardLayout(0) as usize,
            volume,
            last_volume,
            last_brightness: None,
            last_wheel: Instant::now() - Duration::from_secs(1),
            clipboard,
            capture,
            hover_buttons: Vec::new(),
            hover_target: None,
        })
    }
    pub unsafe fn save(&self) {
        if let Err(e) = self.store.save(&self.state) {
            log(&e);
        }
    }
    fn focus_active(&self) -> bool {
        self.state.pages[1] && self.focus.running
    }
    fn focus_badge(&self) -> bool {
        self.focus_active()
            && !self.expanded
            && self.peek.is_none()
            && !self.capture.recording()
            && !self.session_locked
            && self.launcher.is_none()
            && self.settings.is_none()
    }
    // Animate a single step only. Resuming after sleep or a notification snaps to the deadline.
    fn sync_focus_digits(&mut self) {
        if !self.focus_badge() || self.compact() || self.fullscreen || self.open_anim.is_some() {
            self.focus_digits = None;
            self.focus_roll = None;
            return;
        }
        let seconds = self.focus.seconds();
        let previous = self.focus_digits.replace(seconds);
        if previous != Some(seconds) {
            self.focus_roll = (previous == Some(seconds + 1)).then(Instant::now);
        } else if self
            .focus_roll
            .is_some_and(|start| start.elapsed() >= ui::DIGIT_ROLL)
        {
            self.focus_roll = None;
        }
    }
    pub fn compact(&self) -> bool {
        foreground::compact(
            self.state.minimal,
            (self.browser_active && !self.focus_active()) || self.game_active,
            self.capture.recording(),
        )
    }
    pub fn closed_size(&self) -> (f32, f32) {
        if self.compact() {
            (112.0, 5.0)
        } else {
            (150.0, 30.0)
        }
    }
    pub unsafe fn compact_changed(&mut self, previous: bool) {
        if previous == self.compact()
            || self.peek.is_some()
            || !self.dialog.is_null()
            || self.capture.selecting
            || self.capture.busy
        {
            return;
        }
        if self.expanded && !self.open_anim.is_some_and(|m| m.closing) {
            if (self.browser_active || self.game_active) && !self.hover {
                self.collapse();
            }
            return;
        }
        let from = self
            .open_anim
            .as_ref()
            .map(|m| m.size())
            .unwrap_or((self.window_width, self.window_height));
        self.open_anim = Some(motion::ShapeMotion {
            start: Instant::now(),
            duration: Duration::from_millis(240),
            from,
            to: self.closed_size(),
            closing: true,
        });
        self.closing = None;
        self.animate();
        self.draw();
    }
    pub unsafe fn refresh_foreground(&mut self, hwnd: HWND) {
        if !self.foreground_enabled || hwnd.is_null() {
            return;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0
            || pid == GetCurrentProcessId()
            || (hwnd == self.last_foreground && pid == self.last_foreground_pid)
        {
            return;
        }
        self.last_foreground = hwnd;
        self.last_foreground_pid = pid;
        let previous = self.compact();
        self.browser_active = foreground::browser_pid(pid);
        let path = foreground::process_image(pid).unwrap_or_default();
        let mut class = [0u16; 128];
        let n = GetClassNameW(hwnd, class.as_mut_ptr(), 128);
        let class = String::from_utf16_lossy(&class[..n.max(0) as usize]);
        self.game_foreground = foreground::game_process(&path)
            || matches!(class.as_str(), "UnityWndClass" | "UnrealWindow");
        self.game_active = self.state.context_feature(3) && self.game_foreground;
        if self.game_active && self.peek.is_some() {
            self.peek = None;
        }
        self.frame_clock.record(
            Duration::ZERO,
            (self.window_width, self.window_height),
            if self.browser_active {
                "browser-focus"
            } else {
                "app-focus"
            },
        );
        self.compact_changed(previous);
        // Browsers retain the hover target even when their client area fills the screen.
        if (self.browser_active || self.game_active)
            && self.fullscreen
            && !self.capture.selecting
            && !self.capture.busy
        {
            self.fullscreen = false;
            ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
    }
    pub unsafe fn draw(&mut self) {
        self.auxiliary_services();
        if self.reactions.update(
            self.reactions_enabled(),
            self.reaction_visible(),
            Instant::now(),
        ) {
            self.animate();
        }
        self.paint_frame();
    }
    unsafe fn paint_frame(&mut self) {
        if self
            .cover_change
            .is_some_and(|at| at.elapsed() >= ui::COVER_FADE || !self.player_visible())
        {
            self.cover_change = None;
            if let Some(r) = &mut self.renderer {
                r.remove_image("prior_cover");
            }
        }
        self.sync_focus_digits();
        if self.player_moving()
            || self.focus_roll.is_some()
            || self.visualizer_visible()
            || self.notice_animated()
            || self.shelf_ripple_visible()
        {
            self.animate();
        }
        if let Some(mut renderer) = self.renderer.take() {
            ui::draw(self, &mut renderer);
            dropfiles::draw_ripple(self, &mut renderer);
            renderer.present(self.hwnd, self.left);
            self.renderer = Some(renderer);
        }
    }
    pub unsafe fn animate(&self) {
        self.frame_clock.start();
    }
    pub unsafe fn auxiliary_services(&mut self) {
        if self.preview || self.synthetic_input {
            return;
        }
        self.mixer_services();
        widgets::services(self);
        if self.state.pages[7] && !self.session_locked {
            if self.monitor_worker.is_none() {
                match system_monitor::Worker::start(self.hwnd as isize) {
                    Ok(worker) => {
                        if self.frame_clock.power.get().economical() {
                            let _ = worker.tx.send(system_monitor::Command::Economy(true));
                        }
                        self.monitor_worker = Some(worker);
                    }
                    Err(error) => log(&error),
                }
            }
            let visible = self.expanded
                && self.page == 7
                && self.settings.is_none()
                && self.launcher.is_none()
                && !self.fullscreen;
            if visible != self.monitor_visible {
                self.monitor_visible = visible;
                if let Some(worker) = &self.monitor_worker {
                    let _ = worker.tx.send(system_monitor::Command::Visible(visible));
                }
            }
        } else {
            self.monitor_worker = None;
            self.monitor_visible = false;
        }
        if self.state.pages[8] {
            if self.overview.weather.location.is_some() || self.overview.query.is_some() {
                overview::ensure_worker(self);
            }
        } else {
            self.overview.worker = None;
        }
    }
    pub unsafe fn mixer_services(&mut self) {
        if !self.state.pages[9] || self.session_locked {
            self.mixer.stop();
            return;
        }
        let visible = self.expanded
            && self.page == 9
            && self.settings.is_none()
            && self.launcher.is_none()
            && !self.fullscreen;
        if visible && self.mixer.worker.is_none() {
            match mixer::Worker::start(self.hwnd as isize) {
                Ok(worker) => {
                    self.mixer.snapshot.status = "Loading audio sessions…".into();
                    self.mixer.worker = Some(worker);
                    self.mixer.visible = false;
                }
                Err(error) => self.mixer.snapshot.status = error,
            }
        }
        if visible != self.mixer.visible {
            self.mixer.visible = visible;
            if !visible {
                self.mixer.drag = None;
            }
            if let Some(worker) = &self.mixer.worker {
                let _ = worker.tx.send(mixer::Command::Visible(visible));
            }
        }
    }
    pub unsafe fn poll_mixer(&mut self) {
        self.mixer.poll();
        if self.mixer.visible {
            self.draw();
        }
    }
    pub unsafe fn poll_monitor(&mut self) {
        if let Some(worker) = &self.monitor_worker {
            while let Ok(snapshot) = worker.rx.try_recv() {
                self.monitor = snapshot;
            }
        }
        if self.expanded && self.page == 7 && self.settings.is_none() {
            self.draw();
        }
    }
    pub unsafe fn sample_network(&mut self) {
        let now = Instant::now();
        let link = self.network.sample(network::snapshot(), now);
        let wifi = self.wifi.sample(network::wifi_snapshot(), now);
        let internet = self.internet.sample(network::internet_snapshot(), now);
        if self.state.network_notifications {
            if let network::Update::Changed(connected) = link {
                self.show_peek(
                    "Network",
                    if connected {
                        "Connected"
                    } else {
                        "Disconnected"
                    },
                    if connected { MINT } else { DIM },
                    false,
                );
            }
            if let network::Update::Changed(connected) = internet {
                self.react(if connected {
                    reactions::Mood::Relieved
                } else {
                    reactions::Mood::Confused
                });
            }
            if let network::Update::Changed(connected) = wifi {
                if !matches!(link, network::Update::Changed(_)) {
                    self.show_peek(
                        "Wi-Fi",
                        if connected {
                            "Connected"
                        } else {
                            "Disconnected"
                        },
                        if connected { MINT } else { DIM },
                        false,
                    );
                }
                self.react(if connected {
                    reactions::Mood::Relieved
                } else {
                    reactions::Mood::Confused
                });
            }
        }
        if link == network::Update::Recheck
            || wifi == network::Update::Recheck
            || internet == network::Update::Recheck
        {
            SetTimer(self.hwnd, 4, 500, None);
        } else {
            KillTimer(self.hwnd, 4);
        }
    }
    pub fn reactions_enabled(&self) -> bool {
        self.state.expressions && self.state.context_aware
    }
    pub fn reaction_visible(&self) -> bool {
        !self.focus_badge()
            && self.reactions_enabled()
            && !self.expanded
            && !self.hover
            && self.settings.is_none()
            && self.launcher.is_none()
            && self.water_editor.is_none()
            && self.todo_editor.is_none()
            && (!self.compact() || self.peek.is_some())
            && !self.fullscreen
            && !self.game_active
            && !self.session_locked
            && !self.capture.recording()
            && !self.capture.busy
            && !self.capture.selecting
            && self.dialog.is_null()
            && self
                .peek
                .as_ref()
                .is_none_or(|p| p.kind != PeekKind::Microphone)
    }
    pub unsafe fn react(&mut self, mood: reactions::Mood) {
        if !self.reactions_enabled() || self.synthetic_input {
            return;
        }
        if self.reactions.trigger(mood, Instant::now()) {
            self.eyes.update(false, Instant::now());
            self.draw();
        }
    }
    pub unsafe fn session_change(&mut self, locked: bool) {
        self.session_locked = locked;
        self.configure_activity();
        self.eyes.update(false, Instant::now());
        self.reactions.clear();
        self.cpu = reactions::Cpu::default();
        if locked {
            // WTS reports an already locked session. Never delay or intercept Win+L.
            self.reactions
                .trigger(reactions::Mood::Sleep, Instant::now());
            self.draw();
            self.frame_clock.stop();
        } else {
            self.react(reactions::Mood::Wake);
            self.draw();
        }
    }
    pub unsafe fn configure_activity(&mut self) {
        let enabled = self.reactions_enabled()
            && !self.preview
            && !self.synthetic_input
            && !self.session_locked;
        let now = Instant::now();
        if enabled && self.state.context_feature(4) {
            if self.keyboard.is_none()
                && now.duration_since(self.keyboard_retry) >= Duration::from_secs(30)
            {
                self.keyboard_retry = now;
                self.keyboard = activity::Keyboard::start(self.hwnd);
            }
        } else {
            self.keyboard = None;
            self.keyboard_retry = now - Duration::from_secs(30);
            self.typing = activity::Typing::default();
            self.reactions.cancel(reactions::Mood::Typing);
        }
        if enabled && self.state.context_feature(5) {
            if self.night_light.is_none()
                && now.duration_since(self.night_retry) >= Duration::from_secs(30)
            {
                self.night_retry = now;
                self.night_light = activity::NightLight::start();
            }
            if let Some(watcher) = &mut self.night_light {
                if let Some(on) = watcher.poll() {
                    if on {
                        self.react(reactions::Mood::NightLight);
                    } else {
                        self.reactions.cancel(reactions::Mood::NightLight);
                        self.draw();
                    }
                }
            }
        } else {
            self.night_light = None;
            self.night_retry = now - Duration::from_secs(30);
            self.reactions.cancel(reactions::Mood::NightLight);
        }
    }
    pub unsafe fn typing_activity(&mut self, now: Instant) {
        if self.state.context_feature(4) && self.reaction_visible() {
            if self.typing.key(now) {
                self.react(reactions::Mood::Typing);
            }
        } else {
            self.typing = activity::Typing::default();
        }
    }
    unsafe fn raw_keyboard(&mut self, raw: LPARAM) {
        if self.keyboard.is_some() && self.reaction_visible() && activity::Keyboard::press(raw) {
            self.typing_activity(Instant::now());
        }
    }
    unsafe fn sample_activity(&mut self) {
        self.configure_activity();
        let enabled = self.reactions_enabled() && !self.synthetic_input && !self.session_locked;
        if !enabled {
            self.bluetooth = None;
            self.cpu = reactions::Cpu::default();
            self.memory_pressure = activity::MemoryPressure::default();
            if !self.reactions_enabled() {
                self.reactions.clear();
            }
            return;
        }
        let now = Instant::now();
        if self.bluetooth.is_none()
            && now.duration_since(self.bluetooth_retry) >= Duration::from_secs(30)
        {
            self.bluetooth_retry = now;
            match bluetooth::Watcher::start(self.hwnd as isize) {
                Ok(watcher) => self.bluetooth = Some(watcher),
                Err(error) => log(&format!("Bluetooth activity watcher unavailable: {error}")),
            }
        }
        if now.duration_since(self.cpu_sample_at) >= Duration::from_secs(5) {
            self.cpu_sample_at = now;
            let cpu_high = self.cpu.sample(reactions::cpu_snapshot(), now);
            let ram_high = self.memory_pressure.sample(activity::memory_percent(), now);
            if cpu_high || ram_high {
                self.react(reactions::Mood::Dizzy);
            }
        }
    }
    pub fn active_pages(&self) -> Vec<usize> {
        let mut pages = self.state.active_pages();
        if self.state.pages[10] {
            pages.extend(self.widgets.library.page_ids());
        }
        pages
    }
    pub fn page_enabled(&self, page: usize) -> bool {
        self.state.pages.get(page).copied().unwrap_or_else(|| {
            self.state.pages[10] && self.widgets.library.page(page).is_some_and(|w| w.enabled)
        })
    }
    pub fn page_name(&self, page: usize) -> &str {
        const NAMES: [&str; 11] = [
            "Music",
            "Focus",
            "Water",
            "Files",
            "Tasks",
            "Clipboard",
            "Capture",
            "System",
            "Daily",
            "Mixer",
            "Marketplace",
        ];
        NAMES.get(page).copied().unwrap_or_else(|| {
            self.widgets
                .library
                .page(page)
                .map(|w| w.manifest.name.as_str())
                .unwrap_or("Widget")
        })
    }
    pub unsafe fn open(&mut self) {
        if self.settings.is_some() {
            return;
        }
        if !self.page_enabled(self.page) {
            self.page = self.active_pages().first().copied().unwrap_or(0);
        }
        self.microphone_notice.dismiss();
        self.eyes.update(false, Instant::now());
        self.closing = None;
        if !self.expanded || self.open_anim.is_some_and(|m| m.closing) {
            let from = self
                .open_anim
                .as_ref()
                .map(|m| m.size())
                .unwrap_or((self.window_width, self.window_height));
            self.expanded = true;
            self.peek = None;
            self.open_anim = Some(motion::ShapeMotion {
                start: Instant::now(),
                duration: Duration::from_millis(380),
                from,
                to: if self.lyrics {
                    ui::lyric_panel::SIZE
                } else {
                    ui::page_size(self.page)
                },
                closing: false,
            });
            self.animate();
        }
        self.draw();
    }
    pub unsafe fn collapse(&mut self) {
        if self.launcher.is_some() || self.settings.is_some() {
            return;
        }
        if self.shelf_drag_active
            || !self.dialog.is_null()
            || self.capture.selecting
            || self.capture.busy
            || self.overview.editing()
            || self.widgets.editing()
            || self.mixer.drag.is_some()
            || self.water_editor.is_some()
            || (self.page == 4 && self.todo_editor.is_some())
        {
            return;
        }
        if !self.expanded || self.open_anim.is_some_and(|m| m.closing) {
            self.closing = None;
            return;
        }
        let from = self
            .open_anim
            .as_ref()
            .map(|m| m.size())
            .unwrap_or((self.window_width, self.window_height));
        self.transition = None;
        self.queued = None;
        self.closing = None;
        self.open_anim = Some(motion::ShapeMotion {
            start: Instant::now(),
            duration: Duration::from_millis(300),
            from,
            to: self.closed_size(),
            closing: true,
        });
        self.animate();
        self.draw();
    }
    pub unsafe fn navigate(&mut self, target: usize, direction: i32) {
        if self.overview.editing()
            || self.widgets.editing()
            || self.water_editor.is_some()
            || self.settings.is_some()
            || !self.page_enabled(target)
        {
            return;
        }
        if self.launcher.take().is_some() {
            if let Some(worker) = &self.launcher_worker {
                worker.cancel();
            }
            KillTimer(self.hwnd, 3);
            self.expanded = false;
        }
        if self.transition.is_some() {
            self.queued = Some((target, direction));
            return;
        }
        if target == self.page && self.expanded && !self.lyrics {
            return;
        }
        let geometry = self
            .open_anim
            .map(|m| m.size())
            .unwrap_or((self.window_width, self.window_height));
        let from = self.page;
        let slide = self.expanded && !self.lyrics;
        self.expanded = true;
        self.lyrics = false;
        self.peek = None;
        self.page = target;
        let size = ui::page_size(target);
        if geometry.1 != size.1 && self.nav_footer {
            self.nav_footer = false;
            self.dot_fade.set(false);
            self.set_button_hover(None);
        }
        if geometry != size {
            self.open_anim = Some(motion::ShapeMotion {
                start: Instant::now(),
                duration: if slide {
                    motion::SLIDE
                } else {
                    Duration::from_millis(380)
                },
                from: geometry,
                to: size,
                closing: false,
            });
            self.animate();
        }
        self.auxiliary_services();
        self.transition = if slide {
            Some(Transition {
                from,
                start: Instant::now(),
                direction: direction.signum() as f32,
            })
        } else {
            None
        };
        if self.transition.is_some() {
            self.animate();
        }
        if self.todo_editor.is_some() {
            if self.page == 4 {
                SetTimer(self.hwnd, 3, 500, None);
            } else {
                KillTimer(self.hwnd, 3);
            }
        }
        self.draw();
    }
    pub unsafe fn restore_hover_after_picker(&mut self, hovered: bool) {
        // Show() runs a nested modal loop while APP is borrowed. A one-shot leave
        // can be consumed there, so reconcile the cursor and re-arm tracking.
        self.mouse_down = None;
        self.drag_started = false;
        self.set_button_hover(None);
        self.hover = hovered;
        self.closing = if hovered { None } else { Some(Instant::now()) };
        if !self.synthetic_input {
            let mut track = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_CANCEL | TME_LEAVE,
                hwndTrack: self.hwnd,
                dwHoverTime: 0,
            };
            TrackMouseEvent(&mut track);
            if hovered {
                track.dwFlags = TME_LEAVE;
                TrackMouseEvent(&mut track);
            }
        }
        self.frame_clock.record(
            Duration::ZERO,
            (self.window_width, self.window_height),
            "shelf-picker-return",
        );
        if self.closing.is_some() {
            self.animate();
        }
        self.draw();
    }
    pub unsafe fn step_page(&mut self, delta: i32) {
        if self.shelf_drag_active {
            return;
        }
        let pages = self.active_pages();
        if pages.is_empty() {
            return;
        }
        let base = self.queued.map(|x| x.0).unwrap_or(self.page);
        let index = pages.iter().position(|p| *p == base).unwrap_or(0) as i32;
        self.navigate(
            pages[(index + delta).rem_euclid(pages.len() as i32) as usize],
            delta,
        );
    }
    unsafe fn focus_complete(&mut self) {
        if !self.preview && !self.synthetic_input {
            play_focus_chime();
        }
        self.show_peek_with_avatar(
            "Focus complete",
            format!("Time for a {} min break", self.focus.duration() / 60),
            MINT,
            false,
            notice_eyes::Face::FocusComplete,
        );
    }
    pub unsafe fn show_peek(
        &mut self,
        title: impl Into<String>,
        subtitle: impl Into<String>,
        color: u32,
        water: bool,
    ) {
        let title = title.into();
        let subtitle = subtitle.into();
        let avatar = notice_eyes::Face::notice(&title, &subtitle, water);
        self.show_peek_with_avatar(title, subtitle, color, water, avatar);
    }
    pub fn notice_animated(&self) -> bool {
        self.reactions_enabled()
            && self
                .peek
                .as_ref()
                .is_some_and(|p| p.started.elapsed().as_secs_f32() < notice_eyes::MOTION_SECONDS)
            && !self.expanded
            && !self.fullscreen
            && !self.session_locked
            && !self.game_active
            && self.settings.is_none()
            && self.launcher.is_none()
            && !self.open_anim.is_some_and(|m| m.closing)
    }
    pub unsafe fn show_peek_with_avatar(
        &mut self,
        title: impl Into<String>,
        subtitle: impl Into<String>,
        color: u32,
        water: bool,
        avatar: notice_eyes::Face,
    ) {
        // Keep synthetic control runs independent of system volume/language/power overlays.
        if self.synthetic_input
            || self.shelf_drag_active
            || self.settings.is_some()
            || self.launcher.is_some()
            || self.game_active
            || self.capture.busy
            || self.capture.selecting
            || self.capture.recording()
        {
            return;
        }
        if self.shelf_drag_active
            || !self.dialog.is_null()
            || self.capture.selecting
            || self.capture.busy
            || self.overview.editing()
            || self.widgets.editing()
            || self.mixer.drag.is_some()
            || self.water_editor.is_some()
            || (self.page == 4 && self.todo_editor.is_some())
        {
            return;
        }
        let title = title.into();
        let subtitle = subtitle.into();
        let now = Instant::now();
        if title != "Welcome"
            && self
                .peek
                .as_ref()
                .is_some_and(|p| p.title == "Welcome" && now < p.until)
        {
            return;
        }
        let lifetime = if avatar == notice_eyes::Face::FocusComplete {
            Duration::from_secs(4)
        } else if title == "Welcome" {
            Duration::from_millis(1800)
        } else if self.browser_active {
            SHORT_PREVIEW_DURATION
        } else {
            Duration::from_secs(if water { 12 } else { 5 })
        };
        SetTimer(
            self.hwnd,
            PREVIEW_TIMEOUT_TIMER,
            lifetime.as_millis() as u32,
            None,
        );
        if let Some(p) = self
            .peek
            .as_mut()
            .filter(|p| p.kind == PeekKind::Normal && p.title == title)
        {
            if !self.open_anim.is_some_and(|m| m.closing) {
                p.subtitle = subtitle;
                p.color = color;
                p.water = water;
                p.avatar = avatar;
                p.started = now;
                p.until = now + lifetime;
                self.draw();
                return;
            }
        }
        let from = self
            .open_anim
            .map(|m| m.size())
            .unwrap_or((self.window_width, self.window_height));
        self.eyes.update(false, now);
        self.peek = Some(Peek {
            kind: PeekKind::Normal,
            avatar,
            started: now,
            title,
            subtitle,
            color,
            water,
            until: now + lifetime,
        });
        self.expanded = false;
        self.transition = None;
        self.queued = None;
        self.closing = None;
        self.open_anim = Some(motion::ShapeMotion {
            start: Instant::now(),
            duration: Duration::from_millis(380),
            from,
            to: (360.0, 60.0),
            closing: false,
        });
        self.animate();
        self.draw();
    }
    pub unsafe fn welcome(&mut self) {
        self.show_peek("Welcome", "A little light for your day.", MINT, false);
        if self.peek.as_ref().is_some_and(|p| p.title == "Welcome") {
            self.frame_clock.record(
                Duration::ZERO,
                (self.window_width, self.window_height),
                "welcome",
            );
        }
    }
    pub unsafe fn dismiss_peek(&mut self) {
        if self.peek.is_none() || self.open_anim.is_some_and(|m| m.closing) {
            return;
        }
        let from = self
            .open_anim
            .map(|m| m.size())
            .unwrap_or((self.window_width, self.window_height));
        let short = self.peek.as_ref().is_some_and(|p| {
            p.kind == PeekKind::Clipboard || (self.browser_active && p.kind == PeekKind::Normal)
        });
        self.open_anim = Some(motion::ShapeMotion {
            start: Instant::now(),
            duration: Duration::from_millis(if short { 180 } else { 300 }),
            from,
            to: self.closed_size(),
            closing: true,
        });
        self.closing = None;
        self.animate();
    }
    pub unsafe fn hit(&self, x: f32, y: f32) -> Option<Action> {
        self.hits
            .iter()
            .rev()
            .find(|h| h.contains(x, y))
            .map(|h| h.action)
    }
    pub unsafe fn action(&mut self, action: Action, x: f32) {
        if self.synthetic_input && std::env::var_os("LUMA_TRACE_ACTIONS").is_some() {
            log(&format!(
                "Action {action:?}; page={}; expanded={}; water={:?}",
                self.page,
                self.expanded,
                self.water_editor
                    .as_ref()
                    .map(|e| e.fields.each_ref().map(|f| f.text()))
            ));
        }
        match action {
            Action::WeatherCity => overview::city(self),
            Action::WeatherChoose(index) => overview::choose_city(self, index),
            Action::WeatherRefresh => {
                overview::ensure_worker(self);
                if let Some(worker) = &self.overview.worker {
                    worker.refresh();
                }
            }
            Action::WeatherAttribution => {
                ShellExecuteW(
                    self.hwnd,
                    wide("open").as_ptr(),
                    wide(weather::ATTRIBUTION_URL).as_ptr(),
                    null(),
                    null(),
                    SW_SHOWNORMAL,
                );
            }
            Action::WeatherCitiesAttribution => {
                ShellExecuteW(
                    self.hwnd,
                    wide("open").as_ptr(),
                    wide(weather::GEONAMES_URL).as_ptr(),
                    null(),
                    null(),
                    SW_SHOWNORMAL,
                );
            }
            Action::OverviewField(index) => overview::focus(self, index),
            Action::OverviewCancel => overview::cancel(self),
            Action::OverviewTask(index) => {
                self.navigate(4, 1);
                todo::begin(self, Some(index));
            }
            Action::CalendarMonth(delta) => {
                self.overview.month = agenda::shift_month(self.overview.month, delta);
                self.draw();
            }
            Action::CalendarDay(index) => {
                use chrono::Datelike;
                let month = self.overview.month;
                if let Some(day) = agenda::month_grid(month.year(), month.month())
                    .get(index)
                    .copied()
                    .flatten()
                {
                    self.overview.day = day;
                    self.overview.scroll = 0;
                    self.draw();
                }
            }
            Action::CalendarToday => {
                use chrono::Datelike;
                let today = Local::now().date_naive();
                self.overview.day = today;
                self.overview.month = today.with_day(1).unwrap();
                self.overview.scroll = 0;
                self.draw();
            }
            Action::AgendaAdd => overview::add(self),
            Action::AgendaSave => overview::save(self),
            Action::AgendaRemove(index) => overview::remove(self, index),
            Action::AgendaImport => dialogs::choose_calendar(self),
            Action::Settings => settings::open(self),
            Action::SettingsTab(tab) => settings::tab(self, tab),
            Action::SettingsToggle(id) => settings::toggle(self, id),
            Action::SettingsRetention => settings::retention(self),
            Action::SettingsColor(index) => settings::color(self, index),
            Action::SettingsHex => settings::hex_focus(self),
            Action::SettingsSave => settings::save(self),
            Action::SettingsClose => settings::close(self),
            Action::LauncherQuery => launcher::focus(self, x),
            Action::LauncherRun(index) => launcher::execute(self, index),
            Action::LauncherPin(index) => launcher::pin(self, index),
            Action::ContextOpen => {
                let kind = self.peek.as_ref().map(|p| p.kind);
                if kind == Some(PeekKind::Clipboard) {
                    self.page = 5;
                    self.open();
                } else {
                    self.open();
                }
            }
            Action::ContextMute => {
                if let (Some(mic), Some(worker)) = (&self.context.microphone, &self.context_worker)
                {
                    let _ = worker
                        .tx
                        .send(context::Command::Mute(mic.id.clone(), !mic.muted));
                    self.context_status = "Updating device microphone…".into();
                    self.draw();
                }
            }
            Action::Page(delta) => self.step_page(delta),
            Action::Dot(target) => {
                let pages = self.active_pages();
                if let (Some(from), Some(to)) = (
                    pages.iter().position(|p| *p == self.page),
                    pages.iter().position(|p| *p == target),
                ) {
                    let forward = (to + pages.len() - from) % pages.len();
                    self.navigate(target, if forward <= pages.len() / 2 { 1 } else { -1 });
                }
            }
            Action::Widget(control) => widgets::act(self, control),
            Action::Builder(control) => widget_builder::act(self, control),
            Action::MixerLevel(index) => {
                mixer::begin(self, index, x);
                mixer::end(self, x);
            }
            Action::MixerMute(index) => mixer::mute(self, index),
            Action::MediaPlay => self.send(Command::Toggle),
            Action::MediaPrevious => self.send(Command::Previous),
            Action::MediaNext => self.send(Command::Next),
            Action::Seek => {
                let (width, (start, span)) = if self.lyrics {
                    (ui::lyric_panel::SIZE.0, ui::lyric_panel::SEEK)
                } else {
                    (self.window_width, (ui::MUSIC_SEEK_X, ui::MUSIC_SEEK_WIDTH))
                };
                let left = (640.0 - width) / 2.0;
                let value = ((x - left - start) / span).clamp(0.0, 1.0);
                self.lyric_view.follow();
                self.send(Command::Seek((self.media.duration as f32 * value) as u64));
            }
            Action::ToggleLyrics => {
                self.lyrics = !self.lyrics;
                self.expanded = true;
                self.lyric_view.reopen();
                self.transition = None;
                self.nav_footer = false;
                self.dot_fade.finish(false);
                self.set_button_hover(None);
                let to = if self.lyrics {
                    self.send(if self.media.lyrics.is_empty() {
                        Command::Lyrics
                    } else {
                        Command::Refresh
                    });
                    ui::lyric_panel::SIZE
                } else {
                    ui::page_size(self.page)
                };
                self.open_anim = Some(motion::ShapeMotion {
                    start: Instant::now(),
                    duration: Duration::from_millis(310),
                    from: (self.window_width, self.window_height),
                    to,
                    closing: false,
                });
                self.animate();
                self.draw();
            }
            Action::LyricsRetry => self.send(Command::Lyrics),
            Action::LyricsFollow => {
                self.lyric_view.follow();
                self.draw();
            }
            Action::LyricsAlign => {
                self.lyric_view.toggle_align(&self.media);
                self.draw();
            }
            Action::LyricsReset => {
                self.lyric_view = Default::default();
                self.draw();
            }
            Action::Lyric(i) => {
                if let Some(line) = self
                    .media
                    .lyrics
                    .get(i)
                    .filter(|_| self.media.lyrics_synced)
                {
                    if let Some(ms) = self.lyric_view.select(line.millis, self.media.position()) {
                        self.send(Command::Seek(ms));
                    }
                    self.draw();
                }
            }
            Action::FocusToggle => {
                self.focus.toggle();
                self.draw();
            }
            Action::FocusReset => {
                self.focus.set_mode(self.focus.mode);
                self.draw();
            }
            Action::FocusShort => {
                self.focus
                    .set_mode(if self.focus.mode == 1 { 2 } else { 1 });
                self.draw();
            }
            Action::FocusWork => {
                self.focus.set_mode(0);
                self.draw();
            }
            Action::Drink => {
                let from = self.state.water_today() as f32 / self.state.goal_ml as f32;
                if from < 1. && !self.water_view {
                    self.water_fill = Some((Instant::now(), from));
                    self.animate();
                }
                self.state.drink();
                self.save();
                self.peek = None;
                self.expanded = true;
                self.page = 2;
                self.draw();
            }
            Action::WaterToggle => {
                self.state.water_reminders = !self.state.water_reminders;
                self.save();
                self.draw();
            }
            Action::WaterView => {
                self.water_view = !self.water_view;
                self.draw();
            }
            Action::WaterSettings => water::open(self),
            Action::WaterField(field) => water::focus(self, field),
            Action::WaterSave => water::save(self),
            Action::WaterCancel => water::close(self),
            Action::WaterReset => water::reset(self),
            Action::TodoAdd => todo::begin(self, None),
            Action::TodoEdit(i) => todo::begin(self, Some(i)),
            Action::TodoField(field) => todo::focus(self, field, x),
            Action::TodoSave => todo::save(self),
            Action::TodoCancel => todo::cancel(self),
            Action::TodoToggle(i) => {
                if let Some(t) = self.state.todos.get_mut(i) {
                    t.done_at = if t.done_at.is_some() {
                        None
                    } else {
                        Some(Local::now())
                    };
                    self.task_smile =
                        (t.done_at.is_some() && self.state.mascot && self.reactions_enabled())
                            .then(Instant::now);
                    if self.task_smile.is_some() {
                        self.animate();
                    }
                    self.save();
                    self.draw();
                }
            }
            Action::TodoDelete(i) => {
                self.todo_editor = None;
                KillTimer(self.hwnd, 3);
                if i < self.state.todos.len() {
                    self.state.todos.remove(i);
                    self.save();
                    self.draw();
                }
            }
            Action::ShelfClear => {
                self.state.shelf.clear();
                self.shelf_scroll = 0;
                self.save();
                self.draw();
            }
            Action::ClipCopy(i) => {
                self.clipboard.copy(i);
                self.draw();
            }
            Action::ClipPin(i) => {
                self.clipboard.pin(i);
                self.draw();
            }
            Action::ClipDelete(i) => {
                self.clipboard.delete(i);
                self.draw();
            }
            Action::ClipClear => {
                self.clipboard.clear();
                self.draw();
            }
            Action::ClipRetention => {
                self.clipboard.retention();
                self.draw();
            }
            Action::ClipToggle => {
                self.clipboard.toggle();
                self.draw();
            }
            Action::CaptureStart(task, area) => self.begin_capture(task, area),
            Action::CaptureStop => {
                self.capture.stop();
                self.draw();
            }
            Action::CaptureOpenImage => {
                if let Some(p) = &self.capture.last_image {
                    Self::open_path(p);
                }
            }
            Action::CaptureOpenVideo => {
                if let Some(p) = &self.capture.last_video {
                    Self::open_path(p);
                }
            }
            Action::CaptureFolder(task) => {
                let p = self.capture.folder(task);
                let _ = std::fs::create_dir_all(&p);
                Self::open_path(&p);
            }
            Action::ShelfAdd => dialogs::choose_files(self),
            Action::ShelfOpen(i) => {
                if let Some(path) = self.state.shelf.get(i) {
                    ShellExecuteW(
                        self.hwnd,
                        wide("open").as_ptr(),
                        wide(path).as_ptr(),
                        null(),
                        null(),
                        SW_SHOWNORMAL,
                    );
                }
            }
            Action::ShelfRemove(i) => {
                if i < self.state.shelf.len() {
                    self.state.shelf.remove(i);
                    self.save();
                    self.draw();
                }
            }
            Action::Snooze => {
                self.state.next_water = Local::now() + chrono::Duration::minutes(10);
                self.save();
                self.peek = None;
                self.collapse();
            }
            Action::Menu => self.menu(),
        }
    }
    pub fn send(&self, command: Command) {
        if let Some(worker) = &self.worker {
            let _ = worker.tx.send(command);
        }
    }
    pub unsafe fn open_path(path: &std::path::Path) {
        ShellExecuteW(
            null_mut(),
            wide("open").as_ptr(),
            wide(path).as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
    }
    pub unsafe fn begin_capture(&mut self, task: capture::Task, area: bool) {
        if !self.state.pages[6] || self.settings.is_some() {
            return;
        }
        if self.capture.busy || self.capture.selecting || self.capture.recording() {
            return;
        }
        self.peek = None;
        self.closing = None;
        self.transition = None;
        self.open_anim = None;
        self.lyrics = false;
        self.page = 6;
        self.expanded = true;
        self.hover_target = None;
        self.hover_buttons.clear();
        self.frame_clock.stop();
        SetWindowDisplayAffinity(self.hwnd, 0x11);
        ShowWindow(self.hwnd, SW_HIDE);
        if area {
            self.capture.selecting = true;
            if let Err(e) = capture::select(self.hwnd, task) {
                self.capture.selecting = false;
                self.capture.status = e;
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                self.draw();
            }
        } else {
            self.capture
                .start(task, capture::Region::desktop(), self.hwnd as isize);
        }
    }
    pub fn button_zoom(&self, action: Action) -> f32 {
        self.hover_buttons
            .iter()
            .find(|h| h.0 == action)
            .map(|(_, from, to, start)| {
                let t = (start.elapsed().as_secs_f32() / 0.14).clamp(0.0, 1.0);
                1.0 + 0.05 * (from + (to - from) * (1.0 - (1.0 - t).powi(3)))
            })
            .unwrap_or(1.0)
    }
    pub unsafe fn set_button_hover(&mut self, target: Option<Action>) {
        if target == self.hover_target {
            return;
        }
        self.hover_target = target;
        let values: Vec<_> = self
            .hover_buttons
            .iter()
            .map(|h| (h.0, (self.button_zoom(h.0) - 1.0) / 0.05))
            .collect();
        for (action, from) in values {
            if let Some(h) = self.hover_buttons.iter_mut().find(|h| h.0 == action) {
                *h = (
                    action,
                    from,
                    if target == Some(action) { 1.0 } else { 0.0 },
                    Instant::now(),
                );
            }
        }
        if let Some(action) = target {
            if !self.hover_buttons.iter().any(|h| h.0 == action) {
                self.hover_buttons.push((action, 0.0, 1.0, Instant::now()));
            }
        }
        self.animate();
    }
    pub unsafe fn add_files(&mut self, files: Vec<String>) {
        if !self.state.pages[3] || self.settings.is_some() {
            return;
        }
        for path in files {
            if PathBuf::from(&path).exists()
                && !self
                    .state
                    .shelf
                    .iter()
                    .any(|x| x.eq_ignore_ascii_case(&path))
            {
                self.state.shelf.push(path);
            }
        }
        self.page = 3;
        self.expanded = true;
        self.peek = None;
        self.save();
        self.draw();
    }
    pub unsafe fn preview_timeout(&mut self) {
        KillTimer(self.hwnd, PREVIEW_TIMEOUT_TIMER);
        if let Some(p) = self
            .peek
            .as_ref()
            .filter(|p| matches!(p.kind, PeekKind::Normal | PeekKind::Clipboard))
        {
            let now = Instant::now();
            if now < p.until {
                // A newer copy owns the deadline; ignore an already queued old timer message.
                SetTimer(
                    self.hwnd,
                    PREVIEW_TIMEOUT_TIMER,
                    (p.until - now).as_millis().clamp(1, u32::MAX as u128) as u32,
                    None,
                );
            } else {
                self.dismiss_peek();
            }
        }
    }
    pub unsafe fn poll_clipboard(&mut self) -> bool {
        let changed = self.clipboard.poll();
        if let Some(entry) = self.clipboard.new_preview.take() {
            if self.state.context_feature(0)
                && self.launcher.is_none()
                && !self.expanded
                && self.dialog.is_null()
                && !self.game_active
                && !self.capture.recording()
                && !self.capture.selecting
                && !self.capture.busy
            {
                let title = if entry.kind == "image" {
                    "Image copied"
                } else if entry.kind == "link" {
                    "Link copied"
                } else {
                    "Text copied"
                };
                let text = if entry.kind == "image" {
                    format!("{} × {} · Open history", entry.width, entry.height)
                } else {
                    entry
                        .text
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                        .chars()
                        .take(120)
                        .collect()
                };
                self.show_peek(title, text, MINT, false);
                if entry.kind != "image" {
                    self.react(reactions::Mood::Copy);
                }
                if let Some(p) = self.peek.as_mut().filter(|p| p.title == title) {
                    p.kind = PeekKind::Clipboard;
                    p.until = Instant::now() + SHORT_PREVIEW_DURATION;
                    SetTimer(
                        self.hwnd,
                        PREVIEW_TIMEOUT_TIMER,
                        SHORT_PREVIEW_DURATION.as_millis() as u32,
                        None,
                    );
                }
                if let Some(r) = &mut self.renderer {
                    r.remove_image("context-clipboard");
                }
                if entry.kind == "image" {
                    if let Some(data) = self.clipboard.image(&entry.id) {
                        if let Some(r) = &mut self.renderer {
                            r.load_image("context-clipboard", &data);
                        }
                    }
                }
                self.draw();
            }
        }
        changed
    }
    pub unsafe fn context_card(&mut self, kind: PeekKind, title: &str, subtitle: String) {
        let avatar = notice_eyes::Face::context(
            kind,
            self.context.microphone.as_ref().is_some_and(|m| m.muted),
            self.context.download.as_ref().is_some_and(|d| d.stalled),
        );
        if self.peek.as_ref().is_some_and(|p| p.kind == kind)
            && !self.open_anim.is_some_and(|m| m.closing)
        {
            let p = self.peek.as_mut().unwrap();
            if p.avatar != avatar {
                p.avatar = avatar;
                p.started = Instant::now();
            }
            p.title = title.into();
            p.subtitle = subtitle;
            p.until = Instant::now() + Duration::from_secs(3);
        } else {
            self.show_peek_with_avatar(title, subtitle, MINT, false, avatar);
            if let Some(p) = self.peek.as_mut().filter(|p| p.title == title) {
                p.kind = kind;
                p.until = Instant::now() + Duration::from_secs(3);
            }
        }
        if kind == PeekKind::Download && !self.context.download.as_ref().is_some_and(|d| d.stalled)
        {
            self.animate();
        }
        self.draw();
    }
    pub unsafe fn reconcile_context(&mut self) {
        let show_microphone = self.microphone_notice.show(
            if self.state.context_feature(1) {
                self.context.microphone.as_ref()
            } else {
                None
            },
            self.hover,
            Instant::now(),
        );
        if !self.state.context_aware
            || self.settings.is_some()
            || self.launcher.is_some()
            || self.game_active
            || self.capture.recording()
            || self.capture.busy
            || self.capture.selecting
            || !self.dialog.is_null()
            || self.overview.editing()
            || self.widgets.editing()
            || self.mixer.drag.is_some()
            || self.water_editor.is_some()
        {
            if self
                .peek
                .as_ref()
                .is_some_and(|p| p.kind != PeekKind::Normal)
            {
                self.dismiss_peek();
            }
            return;
        }
        if self.expanded
            || self
                .peek
                .as_ref()
                .is_some_and(|p| matches!(p.kind, PeekKind::Normal | PeekKind::Clipboard))
        {
            return;
        }
        if let Some(mic) = self.context.microphone.clone().filter(|_| show_microphone) {
            let subtitle = if self.context_status.is_empty() {
                format!(
                    "{} · device mic {}",
                    mic.app,
                    if mic.muted { "muted" } else { "on" }
                )
            } else {
                self.context_status.clone()
            };
            self.context_card(
                PeekKind::Microphone,
                if context::meeting_app(&mic.app) {
                    "Meeting microphone"
                } else {
                    "Microphone in use"
                },
                subtitle,
            );
            if let Some(p) = self
                .peek
                .as_mut()
                .filter(|p| p.kind == PeekKind::Microphone)
            {
                p.until = if self.hover {
                    Instant::now() + Duration::from_secs(3)
                } else {
                    self.microphone_notice.until.unwrap_or_else(Instant::now)
                };
            }
        } else if let Some(download) = self
            .context
            .download
            .clone()
            .filter(|_| self.state.context_feature(2))
        {
            self.context_card(
                PeekKind::Download,
                if download.stalled {
                    "Download waiting"
                } else {
                    "Downloading"
                },
                format!(
                    "{} · {}{}",
                    download.name,
                    context::bytes(download.bytes),
                    if download.count > 1 {
                        format!(" · {} files", download.count)
                    } else {
                        String::new()
                    }
                ),
            );
        } else if self
            .peek
            .as_ref()
            .is_some_and(|p| matches!(p.kind, PeekKind::Microphone | PeekKind::Download))
        {
            self.dismiss_peek();
        }
    }
    pub unsafe fn poll_context(&mut self) {
        let mut latest = None;
        if let Some(worker) = &self.context_worker {
            while let Ok(snapshot) = worker.rx.try_recv() {
                latest = Some(snapshot);
            }
        }
        if let Some(snapshot) = latest {
            self.context_status = snapshot.error.clone();
            let finished = snapshot.finished.clone();
            self.context = snapshot;
            if let Some(name) = finished.filter(|_| self.state.context_feature(2)) {
                if !self.expanded
                    && self.context.microphone.is_none()
                    && self
                        .peek
                        .as_ref()
                        .is_none_or(|p| p.kind == PeekKind::Download)
                {
                    self.show_peek("Download complete", name, MINT, false);
                }
                self.react(reactions::Mood::Download);
            }
            self.reconcile_context();
            // Refresh the small indicator even while the meeting card is dismissed.
            self.draw();
        }
    }
    fn player_visible(&self) -> bool {
        self.expanded
            && (self.page == 0 || self.lyrics)
            && self.state.pages[0]
            && self.settings.is_none()
            && self.launcher.is_none()
            && self.peek.is_none()
            && !self.session_locked
            && !self.fullscreen
    }
    fn player_moving(&self) -> bool {
        self.player_visible()
            && (self.play_fade.moving()
                || self.cover_change.is_some()
                || (self.lyrics && self.lyric_view.moving()))
    }
    unsafe fn update_player(&mut self, next: &MediaState, ptr: usize) {
        let visible = self.player_visible();
        if self.media.playing != next.playing {
            if visible {
                self.play_fade.set(next.playing);
            } else {
                self.play_fade.finish(next.playing);
            }
        }
        if self.media.lyrics_synced != next.lyrics_synced {
            self.lyric_view.reopen();
        }
        if self.media.title != next.title || self.media.source_artist != next.source_artist {
            self.lyric_view = Default::default();
            self.track_since = Instant::now();
        } else if !self.media.playing && next.playing {
            self.track_since = Instant::now();
        }
        if self.current_art != ptr {
            if let Some(renderer) = &mut self.renderer {
                if visible && renderer.has_album() && next.artwork.is_some() {
                    renderer.retain_cover();
                    self.cover_change = Some(Instant::now());
                } else {
                    self.cover_change = None;
                    renderer.remove_image("prior_cover");
                }
                if let Some(bytes) = &next.artwork {
                    renderer.load_image("album", bytes);
                } else {
                    renderer.remove_image("album");
                }
            }
            self.current_art = ptr;
        }
    }
    fn visualizer_visible(&self) -> bool {
        !self.focus_badge()
            && self.state.pages[0]
            && !self.session_locked
            && self.media.playing
            && !self.fullscreen
            && !self.capture.recording()
            && !self.capture.busy
            && !self.capture.selecting
            && self.launcher.is_none()
            && self.peek.is_none()
            && (self.expanded
                || (!self.compact()
                    && self.eyes.start.is_none()
                    && self.reactions.active.is_none()
                    && (!self.state.context_feature(1) || self.context.microphone.is_none())))
    }
    unsafe fn update_eyes(&mut self) -> bool {
        let starting = self.eyes.start.is_none();
        let active = self.eyes.update(self.eyes_eligible(), Instant::now());
        // Sample idle duration only on entry, never on every frame.
        if starting && active && !self.preview && !self.media.playing && self.reactions_enabled() {
            let mut input = LASTINPUTINFO {
                cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
                dwTime: 0,
            };
            self.eyes.sleepy = GetLastInputInfo(&mut input) != 0
                && windows_sys::Win32::System::SystemInformation::GetTickCount()
                    .wrapping_sub(input.dwTime)
                    >= 120_000;
        }
        active
    }
    fn eyes_eligible(&self) -> bool {
        !self.focus_badge()
            && self.reactions.active.is_none()
            && !self.session_locked
            && self.state.mascot
            && self.settings.is_none()
            && self.launcher.is_none()
            && (!self.state.context_feature(1) || self.context.microphone.is_none())
            && !self.expanded
            && !self.hover
            && self.peek.is_none()
            && self.open_anim.is_none()
            && !self.compact()
            && !self.fullscreen
            && !self.capture.recording()
            && !self.capture.busy
            && !self.capture.selecting
            && self.dialog.is_null()
            && !self.synthetic_input
    }
    pub unsafe fn tick(&mut self) {
        self.auxiliary_services();
        self.sample_activity();
        if self.session_locked {
            self.frame_clock.stop();
            return;
        }
        self.refresh_foreground(GetForegroundWindow());
        let now = Local::now();
        let mut redraw = self.overview.roll_day(now.date_naive()) && self.page == 8;
        redraw |= self.expanded
            && (self.page == 10 || self.widgets.library.page(self.page).is_some())
            && self.settings.is_none()
            && self.launcher.is_none();
        if self.update_eyes() {
            self.animate();
            redraw = true;
        }
        redraw |= self.poll_clipboard() && self.page == 5 && self.expanded;
        let previous = self.compact();
        let mut notification_state = 0;
        let d3d = !self.synthetic_input
            && SHQueryUserNotificationState(&mut notification_state) >= 0
            && notification_state == QUNS_RUNNING_D3D_FULL_SCREEN;
        self.game_active = self.state.context_feature(3) && (self.game_foreground || d3d);
        if previous != self.compact() {
            if self.game_active && self.peek.is_some() {
                self.peek = None;
            }
            self.compact_changed(previous);
        }
        self.reconcile_context();
        if self.capture.recording() {
            redraw = true;
        }
        if self
            .peek
            .as_ref()
            .is_some_and(|p| Instant::now() >= p.until)
        {
            self.dismiss_peek();
        }
        redraw |= self.focus_badge() && !self.fullscreen;
        if self.state.pages[1] && self.focus.tick() {
            redraw = true;
            if self.focus.mode == 0 {
                MessageBeep(MB_OK);
                self.show_peek("Focus Time!", self.focus.label(), RED, false);
                self.react(reactions::Mood::Awake);
            } else {
                self.focus_complete();
            }
        }
        let resting_notice = self.peek.as_ref().is_some_and(|p| {
            p.avatar == notice_eyes::Face::FocusComplete && Instant::now() < p.until
        });
        if !resting_notice
            && self.dialog.is_null()
            && !self.overview.editing()
            && self.water_editor.is_none()
            && !(self.page == 4 && self.todo_editor.is_some())
        {
            if let Some(i) = self.state.todos.iter().position(|t| {
                self.state.pages[4]
                    && t.done_at.is_none()
                    && !t.reminded
                    && t.due.is_some_and(|d| d <= now)
            }) {
                let title = self.state.todos[i].title.clone();
                self.state.todos[i].reminded = true;
                self.save();
                self.show_peek("Task Time!", title, MINT, false);
            } else if self.peek.is_none()
                && self.state.water_reminders
                && self.state.pages[2]
                && now.hour() >= self.state.start_hour
                && now.hour() < self.state.end_hour
                && now >= self.state.next_water
                && self.state.water_today() < self.state.goal_ml
            {
                self.state.schedule_water();
                self.save();
                self.show_peek(
                    "Time to Drink",
                    format!("Stay hydrated! · {} ml", self.state.bottle_ml),
                    BLUE,
                    true,
                );
            }
        }
        if now.minute() != self.last_minute {
            self.last_minute = now.minute();
            redraw = true;
        }
        let mut p: SYSTEM_POWER_STATUS = std::mem::zeroed();
        if !self.synthetic_input && GetSystemPowerStatus(&mut p) != 0 {
            let mode = motion::PowerMode::detect(&p);
            if self.frame_clock.power.replace(mode).economical() != mode.economical() {
                if let Some(worker) = &self.monitor_worker {
                    let _ = worker
                        .tx
                        .send(system_monitor::Command::Economy(mode.economical()));
                }
            }
            let mood = reactions::power(
                self.last_power,
                (p.ACLineStatus, p.BatteryLifePercent),
                p.BatteryFlag & 128 == 0 && p.BatteryFlag != 255,
            );
            if p.ACLineStatus != self.last_power.0 {
                self.show_peek(
                    if p.ACLineStatus == 1 {
                        "Charging"
                    } else {
                        "Charger unplugged"
                    },
                    format!("{}% battery", p.BatteryLifePercent),
                    MINT,
                    false,
                );
            } else if mood == Some(reactions::Mood::Sleepy) {
                self.show_peek(
                    "Low battery",
                    format!("{}% remaining", p.BatteryLifePercent),
                    RED,
                    false,
                );
            } else if mood == Some(reactions::Mood::Excited) {
                self.show_peek("Battery full", "100% · Ready to unplug", MINT, false);
            }
            self.last_power = (p.ACLineStatus, p.BatteryLifePercent);
            if let Some(mood) = mood {
                self.react(mood);
            }
        }
        let caps = GetKeyState(VK_CAPITAL as i32) & 1 != 0;
        if caps != self.last_caps {
            self.last_caps = caps;
            self.show_peek("Caps Lock", if caps { "On" } else { "Off" }, WHITE, false);
        }
        let language =
            GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow(), null_mut())) as usize;
        if language != self.last_language {
            self.last_language = language;
            self.show_peek(
                "Keyboard language",
                format!("{:04X}", language & 0xffff),
                WHITE,
                false,
            );
        }
        let volume = audio_volume(&self.volume);
        let muted = self
            .volume
            .as_ref()
            .and_then(|v| v.GetMute().ok())
            .map(|v| v.as_bool());
        if let Some(avatar) = notice_eyes::volume(self.last_volume, volume, self.last_muted, muted)
        {
            let detail = if let Some(level) = volume {
                format!(
                    "{}{level}%",
                    if muted == Some(true) { "Muted · " } else { "" }
                )
            } else {
                if muted == Some(true) {
                    "Muted"
                } else {
                    "Unmuted"
                }
                .into()
            };
            self.show_peek_with_avatar("Volume", detail, WHITE, false, avatar);
        }
        self.last_volume = volume;
        if muted == Some(true) && self.last_muted == Some(false) {
            self.react(reactions::Mood::Silent);
        }
        self.last_muted = muted;
        let fullscreen = !self.browser_active
            && !self.game_active
            && !self.capture.recording()
            && is_fullscreen(self.hwnd);
        if fullscreen != self.fullscreen && !self.capture.busy && !self.capture.selecting {
            self.fullscreen = fullscreen;
            redraw = true;
            ShowWindow(
                self.hwnd,
                if fullscreen {
                    SW_HIDE
                } else {
                    SW_SHOWNOACTIVATE
                },
            );
        }
        if self.expanded && self.settings.is_none() && self.launcher.is_none() {
            redraw |= (self.page == 1 && self.focus_active())
                || ((self.page == 0 || self.lyrics)
                    && self.media.playing
                    && !self.visualizer_visible());
        }
        if redraw && !self.fullscreen {
            self.draw();
        }
    }
    pub unsafe fn animation_tick(&mut self) {
        if self.session_locked {
            self.frame_clock.stop();
            return;
        }
        if self.shelf_drag_active
            || !self.dialog.is_null()
            || self.settings.as_ref().is_some_and(|s| !s.closing)
            || self.launcher.as_ref().is_some_and(|s| !s.closing)
            || self.overview.editing()
            || self.widgets.editing()
            || self.mixer.drag.is_some()
            || self.water_editor.is_some()
            || (self.page == 4 && self.todo_editor.is_some())
        {
            self.closing = None;
        }
        if self
            .closing
            .is_some_and(|t| t.elapsed() >= motion::LEAVE_DELAY)
            && !self.hover
        {
            if self
                .peek
                .as_ref()
                .is_some_and(|p| p.kind == PeekKind::Microphone)
            {
                self.microphone_notice.dismiss();
                self.dismiss_peek();
            } else {
                self.collapse();
            }
        }
        let mut active = self.reactions.update(
            self.reactions_enabled(),
            self.reaction_visible(),
            Instant::now(),
        );
        active |= self.update_eyes();
        active |= self.notice_animated() || self.arrow_fade.moving() || self.dot_fade.moving();
        if self.shelf_ripple.as_ref().is_some_and(|r| !r.active()) {
            self.shelf_ripple = None;
        }
        active |= self.shelf_ripple_visible();
        active |= self
            .peek
            .as_ref()
            .is_some_and(|p| p.kind == PeekKind::Download)
            && self.context.download.as_ref().is_some_and(|d| !d.stalled)
            && !self.open_anim.is_some_and(|m| m.closing);
        self.hover_buttons
            .retain(|(_, _, to, start)| *to > 0.0 || start.elapsed() < Duration::from_millis(140));
        active |= self
            .hover_buttons
            .iter()
            .any(|(_, _, _, start)| start.elapsed() < Duration::from_millis(140));
        if let Some(motion) = self.open_anim {
            if motion.start.elapsed() < motion.duration {
                active = true;
            } else {
                self.open_anim = None;
                if motion.closing {
                    self.launcher = None;
                    self.settings = None;
                    self.peek = None;
                    self.expanded = false;
                    self.lyrics = false;
                    self.auxiliary_services();
                }
            }
        }
        if let Some(t) = &self.transition {
            if t.start.elapsed() < motion::SLIDE {
                active = true;
            } else {
                self.transition = None;
                if let Some((target, direction)) = self.queued.take() {
                    self.navigate(target, direction);
                    active |= self.transition.is_some();
                }
            }
        }
        if let Some((start, _)) = self.water_fill {
            if self.expanded
                && self.page == 2
                && !self.water_view
                && start.elapsed().as_secs_f32() < 0.38
            {
                active = true;
            } else {
                self.water_fill = None;
            }
        }
        if let Some(start) = self.task_smile {
            if self.expanded && self.page == 4 && start.elapsed().as_secs_f32() < 0.75 {
                active = true;
            } else {
                self.task_smile = None;
            }
        }
        active |= self.visualizer_visible() || self.player_moving();
        active |= settings::preview_active(self);
        // Do not resubmit an unchanged panel while waiting for the leave delay.
        if active || self.focus_roll.is_some() || self.closing.is_none() {
            self.paint_frame();
        }
        if !active && self.focus_roll.is_none() && self.closing.is_none() {
            self.frame_clock.stop();
        }
    }
    pub unsafe fn menu(&mut self) {
        self.closing = None;
        let menu = CreatePopupMenu();
        AppendMenuW(
            menu,
            MF_STRING
                | if self.state.launcher_enabled {
                    0
                } else {
                    MF_GRAYED
                },
            109,
            wide(format!("Quick launcher ({})", self.launcher_shortcut)).as_ptr(),
        );
        AppendMenuW(menu, MF_STRING, 108, wide("Settings").as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(
            menu,
            MF_STRING | if startup() { MF_CHECKED } else { 0 },
            100,
            wide("Start with Windows").as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_STRING | if self.state.mascot { MF_CHECKED } else { 0 },
            101,
            wide("Luma Mascot").as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_STRING | if self.state.minimal { MF_CHECKED } else { 0 },
            102,
            wide("Minimal notch").as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(
            menu,
            MF_STRING | if self.state.pages[5] { 0 } else { MF_GRAYED },
            105,
            wide("Clipboard history").as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_STRING | if self.state.pages[6] { 0 } else { MF_GRAYED },
            106,
            wide("Screenshot / recording").as_ptr(),
        );
        if self.capture.recording() {
            AppendMenuW(menu, MF_STRING, 107, wide("Stop recording").as_ptr());
        }
        AppendMenuW(menu, MF_STRING, 103, wide("About Luma").as_ptr());
        AppendMenuW(menu, MF_STRING, 104, wide("Exit").as_ptr());
        let mut p: POINT = std::mem::zeroed();
        GetCursorPos(&mut p);
        SetForegroundWindow(self.hwnd);
        let selected = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            0,
            self.hwnd,
            null(),
        );
        DestroyMenu(menu);
        if selected != 0 && selected != 109 && self.launcher.is_some() {
            launcher::close(self, false);
        }
        match selected {
            109 => launcher::open(self),
            108 => settings::open(self),
            100 => set_startup(!startup()),
            101 => {
                self.state.mascot = !self.state.mascot;
                self.save();
                self.draw();
            }
            102 => {
                let previous = self.compact();
                self.state.minimal = !self.state.minimal;
                self.save();
                self.compact_changed(previous);
                self.draw();
            }
            103 => {
                MessageBoxW(self.hwnd,wide(concat!("Luma ", env!("CARGO_PKG_VERSION"), "\nA little light for your desktop.\n\nBuilt with Rust and native Windows APIs.\nLyrics: LRCLIB. Research credits: Rama.")).as_ptr(),wide("About Luma").as_ptr(),MB_OK);
            }
            104 => {
                PostMessageW(self.hwnd, WM_CLOSE, 0, 0);
            }
            105 => {
                self.navigate(5, 1);
                self.open();
            }
            106 => {
                self.navigate(6, 1);
                self.open();
            }
            107 => {
                self.capture.stop();
                self.draw();
            }
            _ => {}
        }
    }
    pub unsafe fn tray(&mut self, add: bool) {
        let mut n: NOTIFYICONDATAW = std::mem::zeroed();
        n.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        n.hWnd = self.hwnd;
        n.uID = 1;
        n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        n.uCallbackMessage = WM_TRAY;
        if self.tray_icon.is_null() {
            self.tray_icon = LoadImageW(
                GetModuleHandleW(null()),
                1usize as _,
                IMAGE_ICON,
                32,
                32,
                LR_DEFAULTCOLOR,
            ) as _;
        }
        n.hIcon = self.tray_icon;
        let tip = wide("Luma");
        n.szTip[..tip.len()].copy_from_slice(&tip);
        Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &n);
    }
}
unsafe fn audio_endpoint() -> Option<windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume>
{
    use windows::Win32::{Media::Audio::*, System::Com::*};
    let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
    e.GetDefaultAudioEndpoint(eRender, eMultimedia)
        .ok()?
        .Activate(CLSCTX_ALL, None)
        .ok()
}
unsafe fn audio_volume(
    volume: &Option<windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume>,
) -> Option<i32> {
    let v = volume.as_ref()?;
    if v.GetMute().ok()?.as_bool() {
        Some(0)
    } else {
        Some((v.GetMasterVolumeLevelScalar().ok()? * 100.0).round() as i32)
    }
}
unsafe fn is_fullscreen(own: HWND) -> bool {
    let h = GetForegroundWindow();
    if h.is_null() || h == own {
        return false;
    }
    let mut name = [0u16; 128];
    GetClassNameW(h, name.as_mut_ptr(), 128);
    let name = String::from_utf16_lossy(&name[..name.iter().position(|x| *x == 0).unwrap_or(128)]);
    if ["Progman", "WorkerW", "Shell_TrayWnd"].contains(&name.as_str()) {
        return false;
    }
    let mut r: RECT = std::mem::zeroed();
    GetClientRect(h, &mut r);
    let mut p = POINT { x: 0, y: 0 };
    ClientToScreen(h, &mut p);
    let monitor = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
    let mut info: MONITORINFO = std::mem::zeroed();
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(monitor, &mut info);
    p.x <= info.rcMonitor.left
        && p.y <= info.rcMonitor.top
        && p.x + r.right >= info.rcMonitor.right
        && p.y + r.bottom >= info.rcMonitor.bottom
}
pub unsafe fn startup() -> bool {
    let mut size = 0;
    RegGetValueW(
        HKEY_CURRENT_USER,
        wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run").as_ptr(),
        wide("Luma").as_ptr(),
        RRF_RT_REG_SZ,
        null_mut(),
        null_mut(),
        &mut size,
    ) == ERROR_SUCCESS
}
pub unsafe fn set_startup(on: bool) {
    let key = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let value = wide("Luma");
    if on {
        if let Ok(exe) = std::env::current_exe() {
            let data = wide(format!("\"{}\"", exe.display()));
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                value.as_ptr(),
                REG_SZ,
                data.as_ptr().cast(),
                (data.len() * 2) as u32,
            );
        }
    } else {
        RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr());
    }
}
unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_DESTROY {
        PostQuitMessage(0);
        return 0;
    }
    if msg == WM_ERASEBKGND {
        return 1;
    }
    if msg == WM_CLOSE {
        APP.with(|a| {
            if let Some(app) = a.borrow_mut().as_mut() {
                app.capture.shutdown();
                app.capture.poll();
                windows_sys::Win32::System::DataExchange::RemoveClipboardFormatListener(hwnd);
                UnregisterHotKey(hwnd, 1);
                UnregisterHotKey(hwnd, 2);
                app.save();
                app.tray(false);
            }
        });
        DestroyWindow(hwnd);
        return 0;
    }
    let handled = matches!(
        msg,
        WM_TIMER
            | WM_DISPLAYCHANGE
            | WM_MOUSEMOVE
            | WM_MOUSELEAVE
            | WM_LBUTTONDOWN
            | WM_LBUTTONUP
            | WM_RBUTTONUP
            | WM_MOUSEWHEEL
            | WM_MOUSEHWHEEL
            | WM_KEYDOWN
            | WM_ACTIVATEAPP
            | WM_CHAR
            | WM_INPUT
            | WM_MEDIA
            | WM_TRAY
            | WM_DROPFILES
            | WM_NETWORK
            | WM_SETTINGS
            | WM_CONTEXT_READY
            | WM_LAUNCHER
            | WM_LAUNCHER_RESULTS
            | WM_DEVICECHANGE
            | WM_POWERBROADCAST
            | WM_CLIPBOARD_READY
            | WM_CLIPBOARDUPDATE
            | WM_CAPTURE_READY
            | WM_CAPTURE_SELECTION
            | WM_HOTKEY
            | WM_FOREGROUND_CHANGED
            | WM_MIXER_READY
            | WM_WIDGETS_READY
            | WM_TEST_STATE
            | WM_CAPTURECHANGED
            | WM_CANCELMODE
            | WM_SYSTEM_MONITOR
            | WM_WEATHER
            | WM_BLUETOOTH
            | WM_SESSION
    );
    if !handled {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    APP.with(|cell| {
        let Ok(mut guard) = cell.try_borrow_mut() else {
            return;
        };
        let Some(a) = guard.as_mut() else { return };
        // Synthetic test profiles accept only tagged pointer messages from their harness.
        // Normal physical pointer activity continues to work in the user's main instance.
        if a.synthetic_input
            && matches!(
                msg,
                WM_MOUSEMOVE
                    | WM_MOUSELEAVE
                    | WM_LBUTTONDOWN
                    | WM_LBUTTONUP
                    | WM_RBUTTONUP
                    | WM_MOUSEWHEEL
                    | WM_MOUSEHWHEEL
            )
            && w & 0x40000000 == 0
        {
            return;
        }
        let x = (l as u16 as i16) as f32 / a.scale;
        let y = ((l as u32 >> 16) as u16 as i16) as f32 / a.scale;
        match msg {
            WM_DISPLAYCHANGE => a.frame_clock.display_changed(),
            WM_INPUT => a.raw_keyboard(l),
            WM_TIMER => {
                if w == PREVIEW_TIMEOUT_TIMER {
                    a.preview_timeout();
                } else if w == 6 {
                    overview::search(a);
                } else if w == 5 {
                    KillTimer(hwnd, 5);
                    if let Some(message) = a.devices.flush() {
                        if a.state.device_notifications {
                            a.show_peek("Devices", message, MINT, false);
                        }
                    }
                } else if w == 4 {
                    a.sample_network();
                } else if w == 3 {
                    if a.launcher.is_some()
                        || a.overview.editing()
                        || a.water_editor.is_some()
                        || (a.page == 4 && a.todo_editor.is_some())
                    {
                        a.draw();
                    } else {
                        KillTimer(a.hwnd, 3);
                    }
                } else if w == 2 {
                    a.animation_tick()
                } else {
                    a.tick()
                }
            }
            WM_MOUSEMOVE => {
                if !a.hover {
                    a.frame_clock.record(
                        Duration::ZERO,
                        (a.window_width, a.window_height),
                        "enter",
                    );
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    if !a.synthetic_input {
                        TrackMouseEvent(&mut track);
                    }
                    a.hover = true;
                    if !a.expanded
                        && a.state.context_feature(1)
                        && a.context.microphone.is_some()
                        && a.peek
                            .as_ref()
                            .is_none_or(|p| p.kind == PeekKind::Microphone)
                    {
                        a.reconcile_context();
                    }
                    if a.launcher.is_none()
                        // Passing across browser tabs should not turn a brief toast into an open page.
                        && !(a.browser_active && a.peek.is_some())
                        && !a.peek.as_ref().is_some_and(|p| p.kind != PeekKind::Normal)
                    {
                        a.open();
                    }
                }
                if a.mixer.drag.is_some() {
                    mixer::drag(a, x);
                    return;
                }
                if let Some((sx, sy, action)) = a.mouse_down {
                    if GetKeyState(VK_LBUTTON as i32) < 0 {
                        let dx = x - sx;
                        let dy = y - sy;
                        if let Some(Action::ShelfOpen(i)) = action {
                            if dx.abs() + dy.abs() > 8.0 && !a.drag_started {
                                a.drag_started = true;
                                if let Some(path) = a.state.shelf.get(i) {
                                    dropfiles::drag_file(path);
                                }
                                a.mouse_down = None;
                            }
                        } else if action.is_none() && dx.abs() > 42.0 && dx.abs() > dy.abs() * 1.4 {
                            a.mouse_down = None;
                            a.step_page(if dx < 0.0 { 1 } else { -1 });
                        }
                    }
                }
                a.closing = None;
                let edge = if (x - 320.).abs() >= a.window_width * 0.5 - 46. {
                    (x - 320.).signum() as i8
                } else {
                    0
                };
                let footer = a.expanded && !a.lyrics && a.settings.is_none() && a.launcher.is_none()
                    && a.water_editor.is_none() && !a.overview.editing() && !a.widgets.editing()
                    && a.window_height > 150. && y >= a.window_height - 14.
                    && (x - 320.).abs() <= 140.;
                if (edge, footer) != (a.nav_edge, a.nav_footer) {
                    (a.nav_edge, a.nav_footer) = (edge, footer);
                    a.arrow_fade.set(edge != 0);
                    a.dot_fade.set(footer);
                    if a.expanded { a.animate(); }
                }
                a.set_button_hover(a.hit(x, y));
            }
            WM_MOUSELEAVE => {
                a.nav_edge = 0;
                a.nav_footer = false;
                a.arrow_fade.set(false);
                a.dot_fade.set(false);
                a.set_button_hover(None);
                a.frame_clock
                    .record(Duration::ZERO, (a.window_width, a.window_height), "leave");
                a.hover = false;
                a.closing = if a.shelf_drag_active || a.capture.busy || a.capture.selecting || a.mixer.drag.is_some() {
                    None
                } else {
                    Some(Instant::now())
                };
                if a.dialog.is_null() && a.closing.is_some() {
                    a.animate();
                }
            }
            WM_LBUTTONDOWN => {
                a.mouse_down = Some((x, y, a.hit(x, y)));
                a.drag_started = false;
                if !a.synthetic_input {
                    SetCapture(hwnd);
                }
                if let Some(Action::MixerLevel(index)) = a.hit(x, y) {
                    a.mouse_down = None;
                    mixer::begin(a, index, x);
                }
            }
            WM_LBUTTONUP => {
                if a.mixer.drag.is_some() {
                    mixer::end(a, x);
                    a.mouse_down = None;
                    if !a.synthetic_input {
                        ReleaseCapture();
                    }
                    return;
                }

                if !a.synthetic_input {
                    ReleaseCapture();
                }
                if let Some((sx, sy, action)) = a.mouse_down.take() {
                    if (x - sx).abs() + (y - sy).abs() < 10.0 {
                        if let Some(action) = action {
                            a.action(action, x);
                        }
                    }
                }
            }
            WM_CAPTURECHANGED | WM_CANCELMODE => {
                if a.mixer.drag.take().is_some() {
                    a.mouse_down = None;
                    if !a.hover {
                        a.closing = Some(Instant::now());
                        a.animate();
                    }
                }
            }
            WM_RBUTTONUP => {
                if let Some(Action::TodoEdit(i) | Action::TodoToggle(i)) = a.hit(x, y) {
                    let m = CreatePopupMenu();
                    AppendMenuW(m, MF_STRING, 1, wide("Edit task").as_ptr());
                    AppendMenuW(m, MF_STRING, 2, wide("Delete task").as_ptr());
                    let mut p: POINT = std::mem::zeroed();
                    GetCursorPos(&mut p);
                    let selected = TrackPopupMenu(m, TPM_RETURNCMD, p.x, p.y, 0, hwnd, null());
                    DestroyMenu(m);
                    if selected == 1 {
                        a.action(Action::TodoEdit(i), x);
                    } else if selected == 2 {
                        a.action(Action::TodoDelete(i), x);
                    }
                } else if let Some(Action::ShelfOpen(i)) = a.hit(x, y) {
                    a.action(Action::ShelfRemove(i), x);
                } else {
                    a.menu();
                }
            }
            WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                if a.settings.is_some() {
                    return;
                }
                if a.last_wheel.elapsed() > Duration::from_millis(100) && a.dialog.is_null() {
                    a.last_wheel = Instant::now();
                    let delta = ((w >> 16) as u16 as i16) as i32;
                    if a.launcher.is_some() {
                        launcher::key(a, if delta < 0 { VK_DOWN } else { VK_UP });
                        return;
                    }
                    if a.widgets.builder.is_some() {
                        widget_builder::scroll(a, delta);
                        return;
                    }
                    if a.widgets.library.page(a.page).is_some() && a.expanded {
                        a.step_page(if delta < 0 { 1 } else { -1 });
                        return;
                    }
                    if a.page == 10 && a.expanded {
                        widgets::scroll(a, delta);
                        return;
                    }
                    if a.page == 9 && a.expanded {
                        mixer::scroll(a, delta);
                        return;
                    }
                    if a.page == 8 && a.expanded {
                        a.overview.scroll = if delta < 0 {
                            a.overview.scroll + 1
                        } else {
                            a.overview.scroll.saturating_sub(1)
                        };
                        a.draw();
                        return;
                    }
                    if a.lyrics {
                        a.lyric_view.scroll(&a.media, delta < 0);
                        a.draw();
                    } else if a.page == 5 && a.expanded && a.clipboard.index.entries.len() > 3 {
                        a.clipboard.scroll = if delta < 0 {
                            (a.clipboard.scroll + 1)
                                .min(a.clipboard.index.entries.len().saturating_sub(3))
                        } else {
                            a.clipboard.scroll.saturating_sub(1)
                        };
                        a.draw();
                    } else if a.page == 4 && a.expanded && a.state.todos.len() > 3 {
                        a.todo_scroll = if delta < 0 {
                            (a.todo_scroll + 1).min(a.state.todos.len() - 1)
                        } else {
                            a.todo_scroll.saturating_sub(1)
                        };
                        a.draw();
                    } else if a.page == 3 && a.expanded && a.state.shelf.len() > ui::SHELF_VISIBLE {
                        a.shelf_scroll = if delta < 0 {
                            (a.shelf_scroll + 1).min(a.state.shelf.len() - 1)
                        } else {
                            a.shelf_scroll.saturating_sub(1)
                        };
                        a.draw();
                    } else {
                        a.step_page(
                            if (msg == WM_MOUSEHWHEEL && delta > 0)
                                || (msg == WM_MOUSEWHEEL && delta < 0)
                            {
                                1
                            } else {
                                -1
                            },
                        );
                    }
                }
            }
            WM_CHAR => {
                if a.settings.is_some() {
                    settings::character(a, w as u16);
                    return;
                }
                if a.widgets.builder.is_some() {
                    widget_builder::character(a, w as u16);
                } else if a.widgets.editing() {
                    widgets::character(a, w as u16);
                } else if a.overview.editing() {
                    overview::character(a, w as u16);
                } else if a.water_editor.is_some() {
                    water::character(a, w as u16);
                } else if a.launcher.is_some() {
                    launcher::character(a, w as u16);
                } else {
                    todo::character(a, w as u16);
                }
            }
            WM_KEYDOWN => {
                if a.settings.is_some() {
                    settings::key(a, w as u16);
                    return;
                }
                if a.launcher.is_some() {
                    launcher::key(a, w as u16);
                    return;
                }
                if !widget_builder::key(a, w as u16)
                    && !widgets::key(a, w as u16)
                    && !overview::key(a, w as u16)
                    && !water::key(a, w as u16)
                    && !todo::key(a, w as u16)
                {
                    match w as u16 {
                        VK_LEFT => a.step_page(-1),
                        VK_RIGHT => a.step_page(1),
                        VK_ESCAPE => a.collapse(),
                        _ => {}
                    }
                }
            }
            WM_MEDIA => {
                let mut last = None;
                if let Some(worker) = &a.worker {
                    while let Ok(s) = worker.rx.try_recv() {
                        last = Some(s);
                    }
                }
                if let Some(s) = last {
                    let ptr = s.artwork.as_ref().map(|x| x.as_ptr() as usize).unwrap_or(0);
                    let changed = ptr != a.current_art
                        || s.title != a.media.title
                        || s.artist != a.media.artist
                        || s.playing != a.media.playing
                        || s.available != a.media.available
                        || s.duration != a.media.duration
                        || s.lyric_status != a.media.lyric_status
                        || s.lyrics_synced != a.media.lyrics_synced
                        || s.lyrics.len() != a.media.lyrics.len();
                    // Only look up new songs while this panel is actually open. A
                    // browser can publish the duration after the first track event.
                    if a.lyrics && s.available && !a.open_anim.is_some_and(|m| m.closing)
                        && (!a.media.available || a.media.title != s.title
                            || a.media.source_artist != s.source_artist
                            || (a.media.duration == 0 && s.duration > 0))
                    {
                        a.send(Command::Lyrics);
                    }
                    let delta = s.position().abs_diff(a.media.position());
                    let seeked = delta > 750 || (!s.playing && delta > 0);
                    if seeked && s.lyrics_synced {
                        a.lyric_view.reopen();
                    }
                    a.update_player(&s, ptr);
                    let began = s.playing
                        && a.media.available
                        && (!a.media.playing || s.title != a.media.title);
                    a.media = s;
                    if began && a.state.pages[0] {
                        if a.reactions_enabled() && !a.expanded && a.peek.is_none() {
                            a.show_peek("Now playing", a.media.title.clone(), MINT, false);
                        }
                        a.react(reactions::Mood::Groovy);
                    }
                    if changed || (a.expanded && (a.page == 0 || a.lyrics) && seeked) {
                        a.draw();
                    }
                }
            }
            WM_CLIPBOARDUPDATE => {
                if a.state.pages[5] {
                    a.clipboard.changed();
                }
            }
            WM_FOREGROUND_CHANGED => a.refresh_foreground(GetForegroundWindow()),
            WM_CLIPBOARD_READY => {
                if a.poll_clipboard() && a.page == 5 && a.expanded {
                    a.draw();
                }
            }
            WM_CAPTURE_READY => {
                let previous = a.compact();
                let old_image = a.capture.last_image.clone();
                if a.capture.poll() {
                    if a.capture.last_image != old_image && a.capture.status == "Screenshot saved" {
                        a.react(reactions::Mood::Blink);
                    }
                    a.compact_changed(previous);
                    if a.capture.recording() && !a.capture.stopping() {
                        RegisterHotKey(
                            hwnd,
                            1,
                            MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
                            b'R' as u32,
                        );
                    }
                    if !a.capture.recording() {
                        UnregisterHotKey(hwnd, 1);
                        SetWindowDisplayAffinity(hwnd, 0);
                    }
                    if !a.capture.busy && !a.capture.selecting {
                        a.fullscreen = false;
                        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                        a.draw();
                    }
                }
            }
            WM_CAPTURE_SELECTION => {
                let selected = Box::from_raw(l as *mut capture::Selection);
                a.capture.selecting = false;
                if let Some(region) = selected.region {
                    a.capture.start(selected.task, region, hwnd as isize);
                } else {
                    SetWindowDisplayAffinity(hwnd, 0);
                    a.capture.status = "Selection cancelled".into();
                    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    a.draw();
                }
            }
            WM_HOTKEY if w == 2 => launcher::open(a),
            WM_HOTKEY if w == 1 => {
                a.capture.stop();
                a.draw();
            }
            WM_TRAY => {
                if l as u32 == WM_LBUTTONUP || l as u32 == WM_RBUTTONUP {
                    a.menu();
                }
            }
            WM_DROPFILES => {
                let drop = w as HDROP;
                let count = DragQueryFileW(drop, u32::MAX, null_mut(), 0);
                let mut files = Vec::new();
                for i in 0..count {
                    let n = DragQueryFileW(drop, i, null_mut(), 0);
                    let mut path = vec![0u16; n as usize + 1];
                    DragQueryFileW(drop, i, path.as_mut_ptr(), n + 1);
                    files.push(String::from_utf16_lossy(&path[..n as usize]));
                }
                let mut point = POINT { x: 0, y: 0 };
                DragQueryPoint(drop, &mut point);
                DragFinish(drop);
                a.shelf_drop(files, (point.x as f32 / a.scale, point.y as f32 / a.scale));
            }
            WM_DEVICECHANGE => {
                if a.devices.receive(w, l) {
                    SetTimer(hwnd, 5, 900, None);
                }
            }
            WM_ACTIVATEAPP if w == 0 && a.launcher.is_some() && !a.synthetic_input => {
                launcher::close(a, false)
            }
            WM_LAUNCHER => launcher::open(a),
            WM_LAUNCHER_RESULTS => launcher::poll(a),
            WM_CONTEXT_READY => a.poll_context(),
            WM_SETTINGS => {
                if a.launcher.is_some() {
                    launcher::close(a, false);
                }
                settings::open(a);
            }
            WM_WEATHER => overview::poll(a),
            WM_MIXER_READY => a.poll_mixer(),
            WM_WIDGETS_READY => widgets::poll(a),
            WM_TEST_STATE if a.synthetic_input => {
                // Owned test profiles can wait for UI readiness instead of guessing COM startup time.
                let value=serde_json::json!({
                    "page":a.page,"expanded":a.expanded,"animating":a.open_anim.is_some()||a.transition.is_some(),
                    "launcher":a.launcher.as_ref().map(|s|serde_json::json!({"query":s.field.text(),"closing":s.closing,"target":s.results.get(s.selected).map(|e|e.target.as_str())})),
                    "focusDigits":a.focus_digits,"focusRunning":a.focus.running,"focusRoll":a.focus_roll.is_some(),
                    "review":a.widgets.review.is_some(),"builder":a.widgets.builder.is_some(),"pages":a.active_pages()
                });
                let _=std::fs::create_dir_all(&a.store.root);
                let _=std::fs::write(a.store.root.join("ui-state.json"),value.to_string());
            }
            WM_SYSTEM_MONITOR => a.poll_monitor(),
            WM_BLUETOOTH => {
                let name = a.bluetooth.as_ref().and_then(|b| b.take());
                if let Some(name) = name.filter(|_| a.state.device_notifications) {
                    a.show_peek("Bluetooth connected", name, MINT, false);
                    a.react(reactions::Mood::Bluetooth);
                }
            }
            WM_SESSION => {
                if w == 7 || w == 8 {
                    a.session_change(w == 7);
                }
            }
            WM_NETWORK => {
                if a.network.event() {
                    SetTimer(hwnd, 4, 350, None);
                }
            }
            WM_POWERBROADCAST => {
                if w == PBT_POWERSETTINGCHANGE as usize
                    && !((l as *const POWERBROADCAST_SETTING).is_null())
                {
                    let setting = &*(l as *const POWERBROADCAST_SETTING);
                    if setting.PowerSetting.data1 == BRIGHTNESS_GUID.data1
                        && setting.PowerSetting.data2 == BRIGHTNESS_GUID.data2
                        && setting.PowerSetting.data3 == BRIGHTNESS_GUID.data3
                        && setting.PowerSetting.data4 == BRIGHTNESS_GUID.data4
                        && setting.DataLength >= 4
                    {
                        let level = std::ptr::addr_of!(setting.Data)
                            .cast::<u32>()
                            .read_unaligned();
                        if level<=100 {
                            let avatar=notice_eyes::brightness(a.last_brightness,level as u8);
                            a.last_brightness=Some(level as u8);
                            if let Some(avatar) = avatar {
                                a.show_peek_with_avatar("Brightness",format!("{level}%"),WHITE,false,avatar);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    });
    if matches!(msg, WM_INPUT | WM_CANCELMODE | WM_CAPTURECHANGED) {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    if msg == WM_POWERBROADCAST || msg == WM_DEVICECHANGE {
        1
    } else {
        0
    }
}
fn main() {
    if let Err(e) = unsafe { run() } {
        log(&e);
        std::process::exit(1);
    }
}
unsafe fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let _ = windows::Win32::System::Ole::OleInitialize(None);
    #[cfg(debug_assertions)]
    if let Some(index) = args.iter().position(|v| v == "--promo-export") {
        return promo::export(args.get(index + 1).ok_or("Missing export directory")?);
    }
    if args
        .iter()
        .any(|s| s == "--foreground-fixture" || s == "--foreground-fixture-fullscreen")
    {
        return foreground::fixture(args.iter().any(|s| s == "--foreground-fixture-fullscreen"));
    }
    if args.iter().any(|s| s == "--mixer-test") {
        let root = Store::new().root;
        let result = std::thread::spawn(mixer::integration_check)
            .join()
            .map_err(|_| "Mixer test thread panicked")??;
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        std::fs::write(root.join("mixer-test-results.txt"), result.join("\n"))
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if args.iter().any(|s| s == "--widgets-live-check") {
        let root = Store::new().root;
        let results = std::thread::spawn(widgets::live_check)
            .join()
            .map_err(|_| "Widget check thread panicked")??;
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        std::fs::write(root.join("widgets-live-results.txt"), results.join("\n"))
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if args.iter().any(|s| s == "--clipboard-test") {
        let root = Store::new().root;
        let results = clipboard::integration_check(&root)?;
        std::fs::write(root.join("clipboard-test-results.txt"), results.join("\n"))
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if args.iter().any(|s| s == "--launcher-test") {
        let root = Store::new().root;
        let results = launcher::integration_check(&root)?;
        std::fs::write(root.join("launcher-test-results.txt"), results.join("\n"))
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if args.iter().any(|s| s == "--context-test") {
        let root = Store::new().root;
        let results = context::integration_check(&root)?;
        std::fs::write(root.join("context-test-results.txt"), results.join("\n"))
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if args
        .iter()
        .any(|s| s == "--monitor-test" || s == "--weather-live-check")
    {
        let root = Store::new().root;
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let weather = args.iter().any(|s| s == "--weather-live-check");
        let results = std::thread::spawn(move || {
            if weather {
                weather::live_check()
            } else {
                system_monitor::integration_check()
            }
        })
        .join()
        .map_err(|_| "System/weather check failed")??;
        std::fs::write(
            root.join(if weather {
                "weather-live-results.txt"
            } else {
                "monitor-test-results.txt"
            }),
            results.join("\n"),
        )
        .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if args.iter().any(|s| s == "--capture-test") {
        let root = Store::new().root;
        let check_root = root.clone();
        let results = std::thread::spawn(move || capture::integration_check(&check_root))
            .join()
            .map_err(|_| "Capture test thread failed")??;
        std::fs::write(root.join("capture-test-results.txt"), results.join("\n"))
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if args.iter().any(|s| s == "--media-fixture") {
        let root = Store::new().root;
        return media::fixture(&root, 120).map_err(|e| e.to_string());
    }
    if args.iter().any(|s| s == "--media-check") {
        return diagnostics::media_check();
    }
    if args.iter().any(|s| s == "--lyrics-live-check") {
        let root = Store::new().root;
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let results = std::thread::spawn(lyrics::live_check)
            .join()
            .map_err(|_| "Lyrics check failed")??;
        std::fs::write(root.join("lyrics-live-results.txt"), results.join("\n"))
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if args.iter().any(|s| s == "--activity-test") {
        let root = Store::new().root;
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let results = std::thread::spawn(reactions::native_check)
            .join()
            .map_err(|_| "Activity check failed")??;
        std::fs::write(root.join("activity-test-results.txt"), results.join("\n"))
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    let shelf_drag_test = args.iter().any(|s| s == "--shelf-drag-test");
    if shelf_drag_test && std::env::var_os("LUMA_DATA").is_none() {
        return Err("Shelf drag test requires an isolated LUMA_DATA directory".into());
    }
    let preview = args
        .iter()
        .any(|s| s == "--screenshots" || s == "--ui-test");
    if preview && std::env::var_os("LUMA_DATA").is_none() {
        std::env::set_var(
            "LUMA_DATA",
            std::env::current_dir()
                .unwrap()
                .join("analysis/luma-preview"),
        );
    }
    let mutex_name = if let Some(data) = std::env::var_os("LUMA_DATA") {
        use std::hash::{Hash, Hasher};
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        data.hash(&mut hash);
        format!("Luma.Profile.{:016x}", hash.finish())
    } else {
        "Luma.SingleInstance".into()
    };
    let settings_requested = args.iter().any(|s| s == "--settings");
    let launcher_requested = args.iter().any(|s| s == "--launcher");
    let instance_property = wide(format!("Luma.Instance.{mutex_name}"));
    let mutex = CreateMutexW(null(), 0, wide(&mutex_name).as_ptr());
    if GetLastError() == ERROR_ALREADY_EXISTS {
        if settings_requested || launcher_requested {
            for _ in 0..40 {
                let mut existing = null_mut();
                loop {
                    existing = FindWindowExW(
                        null_mut(),
                        existing,
                        wide("Luma.Native.Notch").as_ptr(),
                        null(),
                    );
                    if existing.is_null() {
                        break;
                    }
                    if !GetPropW(existing, instance_property.as_ptr()).is_null() {
                        let mut pid = 0;
                        GetWindowThreadProcessId(existing, &mut pid);
                        AllowSetForegroundWindow(pid);
                        PostMessageW(
                            existing,
                            if launcher_requested {
                                WM_LAUNCHER
                            } else {
                                WM_SETTINGS
                            },
                            0,
                            0,
                        );
                        if !mutex.is_null() {
                            CloseHandle(mutex);
                        }
                        return Ok(());
                    }
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            return Err("Luma is starting. Please try opening Settings again.".into());
        }
        if !mutex.is_null() {
            CloseHandle(mutex);
        }
        return Ok(());
    }
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let scale = GetDpiForSystem() as f32 / 96.0;
    let class = wide("Luma.Native.Notch");
    let instance = GetModuleHandleW(null());
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(wnd_proc),
        hInstance: instance,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        lpszClassName: class.as_ptr(),
        ..std::mem::zeroed()
    };
    RegisterClassExW(&wc);
    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        class.as_ptr(),
        wide("Luma").as_ptr(),
        WS_POPUP,
        0,
        0,
        (640.0 * scale) as i32,
        (300.0 * scale) as i32,
        null_mut(),
        null_mut(),
        instance,
        null(),
    );
    if hwnd.is_null() {
        return Err(std::io::Error::last_os_error().to_string());
    }
    SetPropW(hwnd, instance_property.as_ptr(), 1usize as HANDLE);
    let mut app = App::new(hwnd, scale, preview)?;
    app.draw();
    app.refresh_foreground(GetForegroundWindow());
    if preview {
        if args.iter().any(|x| x == "--focus-chime") && !play_focus_chime() {
            return Err("Windows could not play the Focus chime".into());
        }
        diagnostics::ui_check(&mut app, args.iter().any(|x| x == "--ui-test"))?;
        app.save();
        DestroyWindow(hwnd);
        CloseHandle(mutex);
        return Ok(());
    }
    if !app.synthetic_input || std::env::var_os("LUMA_TEST_CONTEXT").is_some() {
        app.context_worker = Some(context::Worker::start(
            hwnd as isize,
            app.state.context_aware,
            context::downloads_folder(),
            !app.synthetic_input,
        ));
    }
    if app.state.pages[0] {
        app.worker = Some(MediaWorker::start(hwnd as isize));
    }
    if let Some(worker) = &app.context_worker {
        let _ = worker.tx.send(context::Command::Features([
            app.state.context_feature(1),
            app.state.context_feature(2),
        ]));
    }
    if !app.synthetic_input || std::env::var_os("LUMA_TEST_CLIPBOARD").is_some() {
        windows_sys::Win32::System::DataExchange::AddClipboardFormatListener(hwnd);
    }
    if !app.synthetic_input && app.state.launcher_enabled {
        launcher::register(&mut app);
    }
    app.tray(true);
    DragAcceptFiles(hwnd, 1);
    let frame_handle = app.frame_clock.handle;
    let observe_foreground = app.foreground_enabled;
    APP.with(|c| *c.borrow_mut() = Some(app));
    let _foreground_watcher = if observe_foreground {
        foreground::Watcher::start(hwnd)
    } else {
        None
    };
    let _connectivity_watcher = if std::env::var_os("LUMA_SYNTHETIC_INPUT").is_none() {
        network::InternetWatcher::start(hwnd as isize)
    } else {
        None
    };
    let _device_watcher = devices::Watcher::start(hwnd);
    let _session_watcher = if !std::env::var_os("LUMA_SYNTHETIC_INPUT").is_some() {
        reactions::SessionWatcher::start(hwnd)
    } else {
        None
    };
    let _drop_target = dropfiles::register(hwnd);
    let power_notification =
        RegisterPowerSettingNotification(hwnd, &BRIGHTNESS_GUID, DEVICE_NOTIFY_WINDOW_HANDLE);
    let mut network_notification = null_mut();
    NotifyIpInterfaceChange(0, Some(network_changed), hwnd, 0, &mut network_notification);
    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    if shelf_drag_test {
        let results = dropfiles::integration_check(
            _drop_target
                .as_ref()
                .ok_or("Drop target registration failed")?,
            hwnd,
        )?;
        let root = Store::new().root;
        std::fs::write(root.join("shelf-drag-test-results.txt"), results.join("\n"))
            .map_err(|e| e.to_string())?;
        PostMessageW(hwnd, WM_CLOSE, 0, 0);
    } else if !launcher_requested && !settings_requested {
        APP.with(|c| {
            if let Some(a) = c.borrow_mut().as_mut().filter(|a| !a.synthetic_input) {
                a.welcome();
            }
        });
    }
    SetTimer(hwnd, 1, 1000, None);
    if launcher_requested {
        PostMessageW(hwnd, WM_LAUNCHER, 0, 0);
    } else if settings_requested {
        PostMessageW(hwnd, WM_SETTINGS, 0, 0);
    }
    let mut msg: MSG = std::mem::zeroed();
    'pump: loop {
        let ready = MsgWaitForMultipleObjectsEx(
            1,
            &frame_handle,
            INFINITE,
            QS_ALLINPUT,
            MWMO_INPUTAVAILABLE,
        );
        if ready == WAIT_FAILED {
            break;
        }
        if ready == WAIT_OBJECT_0 {
            APP.with(|c| {
                if let Some(a) = c.borrow_mut().as_mut() {
                    let started = Instant::now();
                    a.animation_tick();
                    let phase = if let Some(m) = a.open_anim {
                        if m.closing {
                            "closing"
                        } else {
                            "opening"
                        }
                    } else if a.transition.is_some() {
                        "slide"
                    } else if a.closing.is_some() {
                        "leave-delay"
                    } else if a.expanded {
                        "open"
                    } else {
                        "closed"
                    };
                    a.frame_clock.record(
                        started.elapsed(),
                        (a.window_width, a.window_height),
                        phase,
                    );
                    let interactive = a.open_anim.is_some()
                        || a.transition.is_some()
                        || a.arrow_fade.moving()
                        || a.dot_fade.moving()
                        || a.player_moving()
                        || a.hover_buttons
                            .iter()
                            .any(|h| h.3.elapsed() < Duration::from_millis(140))
                        || a.notice_animated()
                        || a.shelf_ripple_visible();
                    a.frame_clock.reschedule(interactive);
                }
            });
        }
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                break 'pump;
            }
            let dialog = APP.with(|c| c.borrow().as_ref().map(|a| a.dialog).unwrap_or(null_mut()));
            if !dialog.is_null() && IsDialogMessageW(dialog, &msg) != 0 {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    if !network_notification.is_null() {
        CancelMibChangeNotify2(network_notification);
    }
    UnregisterPowerSettingNotification(power_notification);
    APP.with(|c| {
        c.borrow_mut().take();
    });
    CloseHandle(mutex);
    windows::Win32::System::Ole::OleUninitialize();
    Ok(())
}
