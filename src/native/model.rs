use chrono::{DateTime, Local, Timelike};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Todo {
    pub id: String,
    pub title: String,
    pub created: DateTime<Local>,
    pub done_at: Option<DateTime<Local>>,
    pub due: Option<DateTime<Local>>,
    pub reminded: bool,
}
impl Default for Todo {
    fn default() -> Self {
        let now = Local::now();
        Self {
            id: format!("{}", now.timestamp_nanos_opt().unwrap_or(0)),
            title: String::new(),
            created: now,
            done_at: None,
            due: None,
            reminded: false,
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct WaterEntry {
    pub at: DateTime<Local>,
    pub ml: u32,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct State {
    #[serde(deserialize_with = "deserialize_pages")]
    pub pages: [bool; 11],
    pub launcher_enabled: bool,
    pub accent_color: u32,
    // Clipboard, microphone, downloads, games, typing and Night Light.
    #[serde(deserialize_with = "deserialize_context_features")]
    pub context_features: [bool; 6],
    pub mascot: bool,
    pub expressions: bool,
    pub context_aware: bool,
    pub network_notifications: bool,
    pub device_notifications: bool,
    pub minimal: bool,
    pub bottle_ml: u32,
    pub goal_ml: u32,
    pub start_hour: u32,
    pub end_hour: u32,
    pub water_reminders: bool,
    pub next_water: DateTime<Local>,
    pub water: Vec<WaterEntry>,
    pub todos: Vec<Todo>,
    pub shelf: Vec<String>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            pages: [true; 11],
            launcher_enabled: true,
            accent_color: crate::theme::DEFAULT,
            context_features: [true; 6],
            mascot: true,
            expressions: true,
            context_aware: true,
            network_notifications: true,
            device_notifications: true,
            minimal: false,
            bottle_ml: 500,
            goal_ml: 2000,
            start_hour: 8,
            end_hour: 17,
            water_reminders: true,
            next_water: Local::now() + chrono::Duration::minutes(60),
            water: Vec::new(),
            todos: Vec::new(),
            shelf: Vec::new(),
        }
    }
}
fn deserialize_pages<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<[bool; 11], D::Error> {
    let saved = Vec::<bool>::deserialize(deserializer)?;
    let mut pages = [true; 11];
    for (slot, value) in pages.iter_mut().zip(saved) {
        *slot = value;
    }
    Ok(pages)
}
fn deserialize_context_features<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<[bool; 6], D::Error> {
    let saved = Vec::<bool>::deserialize(d)?;
    let mut flags = [true; 6];
    for (slot, value) in flags.iter_mut().zip(saved) {
        *slot = value;
    }
    Ok(flags)
}
impl State {
    pub fn active_pages(&self) -> Vec<usize> {
        self.pages
            .iter()
            .enumerate()
            .filter_map(|(i, on)| on.then_some(i))
            .collect()
    }
    pub fn context_feature(&self, index: usize) -> bool {
        self.context_aware && self.context_features[index] && (index != 0 || self.pages[5])
    }
    pub fn normalize(&mut self) {
        self.bottle_ml = self.bottle_ml.clamp(100, 2000);
        self.goal_ml = self.goal_ml.clamp(500, 6000);
        self.start_hour = self.start_hour.min(23);
        self.end_hour = self.end_hour.clamp(self.start_hour + 1, 24);
    }
    pub fn water_today(&self) -> u32 {
        let today = Local::now().date_naive();
        self.water
            .iter()
            .filter(|x| x.at.date_naive() == today)
            .map(|x| x.ml)
            .sum()
    }
    pub fn drink(&mut self) {
        self.water.push(WaterEntry {
            at: Local::now(),
            ml: self.bottle_ml,
        });
        self.schedule_water();
    }
    pub fn schedule_water(&mut self) {
        let minutes = ((self.end_hour - self.start_hour) as f64 * 60.0
            / (self.goal_ml as f64 / self.bottle_ml as f64))
            .max(15.0);
        self.next_water = Local::now() + chrono::Duration::minutes(minutes as i64);
    }
    pub fn hourly_water(&self) -> [u32; 24] {
        let mut out = [0; 24];
        let today = Local::now().date_naive();
        for e in &self.water {
            if e.at.date_naive() == today {
                out[e.at.hour() as usize] += e.ml;
            }
        }
        out
    }
}
pub struct Store {
    pub root: PathBuf,
}
impl Store {
    pub fn new() -> Self {
        Self {
            root: std::env::var_os("LUMA_DATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Luma")
                }),
        }
    }
    pub fn load(&self) -> State {
        let path = self.root.join("state.json");
        let legacy = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
            .join("NusaRebuilt/state.json");
        let selected =
            if !path.exists() && std::env::var_os("LUMA_DATA").is_none() && legacy.exists() {
                legacy
            } else {
                path
            };
        let mut state = fs::read(selected)
            .ok()
            .and_then(|b| serde_json::from_slice::<State>(&b).ok())
            .unwrap_or_default();
        state.normalize();
        state
    }
    pub fn save(&self, state: &State) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|e| e.to_string())?;
        let temp = self.root.join("state.json.tmp");
        fs::write(
            &temp,
            serde_json::to_vec_pretty(state).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        unsafe {
            let src = crate::wide(temp.as_os_str());
            let dst = crate::wide(self.root.join("state.json").as_os_str());
            if windows_sys::Win32::Storage::FileSystem::MoveFileExW(
                src.as_ptr(),
                dst.as_ptr(),
                windows_sys::Win32::Storage::FileSystem::MOVEFILE_REPLACE_EXISTING
                    | windows_sys::Win32::Storage::FileSystem::MOVEFILE_WRITE_THROUGH,
            ) == 0
            {
                return Err(std::io::Error::last_os_error().to_string());
            }
        }
        Ok(())
    }
}
pub struct FocusTimer {
    pub mode: usize,
    pub sessions: u32,
    pub running: bool,
    remaining: Duration,
    deadline: Instant,
}
impl Default for FocusTimer {
    fn default() -> Self {
        Self {
            mode: 0,
            sessions: 0,
            running: false,
            remaining: Duration::from_secs(1500),
            deadline: Instant::now(),
        }
    }
}
impl FocusTimer {
    pub fn duration(&self) -> u64 {
        [1500, 300, 900][self.mode]
    }
    pub fn label(&self) -> &'static str {
        ["Focus time", "Short break", "Long break"][self.mode]
    }
    pub fn seconds(&self) -> u64 {
        let remaining = if self.running {
            self.deadline.saturating_duration_since(Instant::now())
        } else {
            self.remaining
        };
        remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0)
    }
    pub fn cycle(&self) -> u32 {
        // A break belongs to the session that just finished.
        let index = if self.mode == 0 {
            self.sessions
        } else {
            self.sessions.saturating_sub(1)
        };
        index % 4 + 1
    }
    pub fn set_mode(&mut self, mode: usize) {
        self.mode = mode.min(2);
        self.running = false;
        self.remaining = Duration::from_secs(self.duration());
    }
    pub fn toggle(&mut self) {
        if self.running {
            self.remaining = self.deadline.saturating_duration_since(Instant::now());
            self.running = false;
        } else {
            self.deadline = Instant::now() + self.remaining;
            self.running = true;
        }
    }
    pub fn tick(&mut self) -> bool {
        if !self.running || Instant::now() < self.deadline {
            return false;
        }
        if self.mode == 0 {
            self.sessions += 1;
            self.set_mode(if self.sessions % 4 == 0 { 2 } else { 1 });
        } else {
            self.set_mode(0);
        }
        true
    }
}
#[derive(Clone, Default, Serialize)]
pub struct Lyric {
    pub millis: u64,
    pub text: String,
}

fn lrc_timestamp(stamp: &str) -> Option<u64> {
    let (minutes, rest) = stamp.trim().split_once(':')?;
    let minutes = minutes.parse::<u32>().ok()?;
    let (seconds, fraction) = rest.split_once(['.', ',', ':']).unwrap_or((rest, ""));
    let seconds = seconds.parse::<u32>().ok()?;
    if seconds >= 60 || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // Read decimal digits directly so 00:01.001 doesn't round down to 1000 ms.
    let millis = fraction
        .bytes()
        .chain(std::iter::repeat(b'0'))
        .take(3)
        .fold(0u64, |n, b| n * 10 + u64::from(b - b'0'));
    Some(u64::from(minutes) * 60_000 + u64::from(seconds) * 1000 + millis)
}

// Enhanced LRC may include karaoke word times inside the line.
fn lyric_text(mut text: &str) -> String {
    let mut out = String::new();
    while let Some((before, tag)) = text.split_once('<') {
        out.push_str(before);
        if let Some((_, after)) = tag
            .split_once('>')
            .filter(|(time, _)| lrc_timestamp(time).is_some())
        {
            text = after;
        } else {
            out.push('<');
            text = tag;
        }
    }
    out.push_str(text);
    out.trim().to_owned()
}

pub fn parse_lrc(text: &str) -> Vec<Lyric> {
    let text = text.trim_start_matches('\u{feff}');
    let offset = text
        .lines()
        .find_map(|s| {
            let (name, value) = s
                .trim()
                .strip_prefix('[')?
                .strip_suffix(']')?
                .split_once(':')?;
            if name.trim().eq_ignore_ascii_case("offset") {
                value.trim().parse::<i32>().ok()
            } else {
                None
            }
        })
        .unwrap_or(0);
    let mut result = Vec::new();
    'lines: for line in text.lines() {
        let mut rest = line.trim_start();
        let mut stamps = Vec::new();
        while let Some((stamp, after)) = rest.strip_prefix('[').and_then(|s| s.split_once(']')) {
            let Some(ms) = lrc_timestamp(stamp) else {
                break;
            };
            stamps.push(ms);
            rest = after.trim_start();
        }
        if stamps.is_empty() || rest.len() > 4096 {
            continue;
        }
        let text = lyric_text(rest);
        for stamp in stamps {
            result.push(Lyric {
                millis: stamp.saturating_add_signed(i64::from(offset)),
                text: text.clone(),
            });
            if result.len() == 2048 {
                break 'lines;
            }
        }
    }
    result.sort_by_key(|x| x.millis);
    result.dedup_by(|a, b| a.millis == b.millis && a.text == b.text);
    result
}
pub fn easing(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(5)
}
pub fn format_time(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus_defaults() {
        let t = FocusTimer::default();
        assert_eq!(t.seconds(), 1500);
        assert_eq!(t.duration(), 1500);
    }
    #[test]
    fn timer_pause() {
        let mut t = FocusTimer::default();
        t.toggle();
        t.toggle();
        assert!(!t.running);
        assert!(t.seconds() >= 1499);
        t.remaining = Duration::from_millis(750);
        assert_eq!(t.seconds(), 1);
    }
    #[test]
    fn break_keeps_completed_cycle() {
        let mut t = FocusTimer::default();
        t.set_mode(1);
        assert_eq!(t.cycle(), 1);
        for session in 1..=4 {
            t.set_mode(0);
            assert_eq!(t.cycle(), session);
            t.running = true;
            t.deadline = Instant::now();
            assert!(t.tick());
            assert_eq!(t.cycle(), session);
        }
        t.set_mode(0);
        assert_eq!(t.cycle(), 1);
    }
    #[test]
    fn four_sessions() {
        let mut t = FocusTimer::default();
        for _ in 0..4 {
            t.set_mode(0);
            t.toggle();
            t.deadline = Instant::now() - Duration::from_millis(1);
            assert!(t.tick());
        }
        assert_eq!(t.mode, 2);
        assert_eq!(t.duration(), 900);
    }
    #[test]
    fn breaks() {
        let mut t = FocusTimer::default();
        t.set_mode(1);
        t.toggle();
        t.deadline = Instant::now() - Duration::from_millis(1);
        assert!(t.tick());
        assert_eq!(t.mode, 0);
    }
    #[test]
    fn water_day_boundary() {
        let mut s = State::default();
        s.water.push(WaterEntry {
            at: Local::now() - chrono::Duration::days(1),
            ml: 500,
        });
        s.drink();
        assert_eq!(s.water_today(), 500);
    }
    #[test]
    fn data_roundtrip() {
        let mut s = State::default();
        s.todos.push(Todo {
            title: "Test".into(),
            ..Default::default()
        });
        let b = serde_json::to_vec(&s).unwrap();
        let x: State = serde_json::from_slice(&b).unwrap();
        assert_eq!(x.todos[0].title, "Test");
    }
    #[test]
    fn seven_page_profiles_keep_user_data_when_more_pages_are_added() {
        let state:State=serde_json::from_str(r#"{"Pages":[false,true,false,true,true,false,true],"BottleMl":450,"GoalMl":2500,"Mascot":false,"ContextAware":false,"Shelf":["C:\\keep.txt"],"Todos":[{"Title":"Keep my task"}]}"#).unwrap();
        assert_eq!(
            state.pages,
            [false, true, false, true, true, false, true, true, true, true, true]
        );
        assert_eq!(state.bottle_ml, 450);
        assert_eq!(state.goal_ml, 2500);
        assert!(!state.mascot && !state.context_aware);
        assert_eq!(state.todos[0].title, "Keep my task");
        assert_eq!(state.shelf.len(), 1);
    }
    #[test]
    fn nine_page_profiles_keep_their_choices_when_mixer_and_widgets_are_added() {
        let state: State=serde_json::from_str(r#"{"Pages":[false,true,false,true,false,true,false,true,false],"AccentColor":4286442453,"BottleMl":450,"Todos":[{"Title":"Keep"}]}"#).unwrap();
        assert_eq!(
            state.pages,
            [false, true, false, true, false, true, false, true, false, true, true]
        );
        assert_eq!(state.bottle_ml, 450);
        assert_eq!(state.todos[0].title, "Keep");
        assert_eq!(state.accent_color, 4286442453);
    }
    #[test]
    fn ten_page_profiles_preserve_all_previous_switches_and_enable_widgets() {
        let state: State = serde_json::from_str(r#"{"Pages":[false,true,false,true,false,true,false,true,false,false],"AccentColor":4286442453}"#).unwrap();
        assert_eq!(
            state.pages,
            [false, true, false, true, false, true, false, true, false, false, true]
        );
        assert_eq!(state.accent_color, 4286442453);
    }
    #[test]
    fn four_context_flags_migrate_without_losing_preferences() {
        let state: State=serde_json::from_str(r#"{"ContextFeatures":[false,true,false,true],"AccentColor":4290146559,"BottleMl":450,"Shelf":["Keep.txt"]}"#).unwrap();
        assert_eq!(
            state.context_features,
            [false, true, false, true, true, true]
        );
        assert_eq!(state.bottle_ml, 450);
        assert_eq!(state.shelf, vec!["Keep.txt"]);
        assert_eq!(state.accent_color, 4290146559);
    }
    #[test]
    fn lrc_repeated_and_offset() {
        let r = parse_lrc("[offset:100]\n[00:01.50][00:10.00]hello\n[00:03]world");
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].millis, 1600);
        assert_eq!(r[2].text, "hello");
    }
    #[test]
    fn lrc_reads_word_tags_offsets_and_integer_milliseconds() {
        let r = parse_lrc(
            "\u{feff} [Offset: -50 ]\r\n [00:01.001] [00:03,52] <00:01.001>Two <00:01.200>words <3\r\n[00:00.01]Early\n[01:02:5]Late",
        );
        assert_eq!(
            r.iter().map(|l| l.millis).collect::<Vec<_>>(),
            [0, 951, 3470, 62450]
        );
        assert_eq!(r[1].text, "Two words <3");
        assert_eq!(r[2].text, r[1].text);
    }
    #[test]
    fn lrc_ignores_bad_stamps_and_keeps_timed_gaps() {
        let r = parse_lrc(
            "[ar:Artist]\n[00:60]bad\n[00:1e9]bad\n[00:02] \n[00:04.00]Line\n[00:04.00]Line",
        );
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].millis, 2000);
        assert!(r[0].text.is_empty());
        assert_eq!(r[1].text, "Line");
    }
    #[test]
    fn animation_easing() {
        assert_eq!(easing(0.0), 0.0);
        assert_eq!(easing(1.0), 1.0);
        assert!(easing(0.5) > 0.9);
        for n in 1..100 {
            assert!(easing(n as f32 / 100.0) >= easing((n - 1) as f32 / 100.0));
        }
    }
    #[test]
    fn validation() {
        let mut s = State::default();
        s.bottle_ml = 0;
        s.goal_ml = u32::MAX;
        s.start_hour = 30;
        s.end_hour = 0;
        s.normalize();
        assert_eq!(
            (s.bottle_ml, s.goal_ml, s.start_hour, s.end_hour),
            (100, 6000, 23, 24)
        );
    }
}
