//! Short activity expressions. No audio sampling, image assets or perpetual frame timer.
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Mood {
    Happy,
    Sleepy,
    Excited,
    Confused,
    Relieved,
    Bluetooth,
    Silent,
    Groovy,
    Blink,
    Copy,
    Download,
    Awake,
    Sleep,
    Wake,
    Dizzy,
    Typing,
    NightLight,
}
pub const ALL: [Mood; 17] = [
    Mood::Happy,
    Mood::Sleepy,
    Mood::Excited,
    Mood::Confused,
    Mood::Relieved,
    Mood::Bluetooth,
    Mood::Silent,
    Mood::Groovy,
    Mood::Blink,
    Mood::Copy,
    Mood::Download,
    Mood::Awake,
    Mood::Sleep,
    Mood::Wake,
    Mood::Dizzy,
    Mood::Typing,
    Mood::NightLight,
];
impl Mood {
    pub fn seconds(self) -> f32 {
        match self {
            Self::Groovy => 4.0,
            Self::Typing => 2.6,
            Self::Copy => 2.2,
            Self::Blink => 1.6,
            Self::Sleep | Self::Wake => 2.5,
            _ => 3.2,
        }
    }
    fn priority(self) -> u8 {
        match self {
            Self::Typing => 0,
            Self::Dizzy => 3,
            Self::Sleep | Self::Wake => 4,
            Self::Sleepy | Self::Awake => 3,
            Self::Happy | Self::Excited | Self::Download => 2,
            _ => 1,
        }
    }
    fn cooldown(self) -> Duration {
        Duration::from_secs(match self {
            Self::Dizzy => 120,
            Self::Typing => 12,
            Self::Sleepy => 300,
            Self::Blink | Self::Copy => 2,
            Self::Groovy => 8,
            _ => 4,
        })
    }
    pub fn name(self) -> &'static str {
        [
            "happy",
            "sleepy",
            "excited",
            "confused",
            "relieved",
            "bluetooth",
            "silent",
            "groovy",
            "blink",
            "copy",
            "download",
            "awake",
            "sleep",
            "wake",
            "dizzy",
            "typing",
            "night-light",
        ][self as usize]
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    Oval,
    Strain,
    Checks,
    Offline,
    Night,
}
#[derive(Clone, Copy)]
pub struct Pose {
    pub look: Look,
    pub opacity: f32,
    pub detail: f32,
    pub right_scale: f32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub right_y: f32,
    pub smile: f32,
    pub dizzy: f32,
    pub icon: Option<Mood>,
    pub icon_alpha: f32,
    pub roll: f32,
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn blink(t: f32, centers: &[f32]) -> f32 {
    centers
        .iter()
        .fold(0.0_f32, |v, c| v.max(smooth(1.0 - (t - c).abs() / 0.13)))
}
pub fn pose(mood: Mood, t: f32) -> Pose {
    let mut p = Pose {
        look: Look::Oval,
        opacity: 1.0,
        detail: 0.0,
        right_scale: 1.0,
        x: 0.0,
        y: 0.0,
        width: 10.0,
        height: 15.0,
        right_y: 0.0,
        smile: 0.0,
        dizzy: 0.0,
        icon: None,
        icon_alpha: 0.0,
        roll: smooth(t / 0.28) * smooth((mood.seconds() - t) / 0.28),
    };
    let opening = smooth(t / 0.8);
    let mut close = 0.0;
    match mood {
        Mood::Happy => {
            p.smile = opening * (1.0 - smooth((t - 1.7) / 0.5));
            p.icon = Some(mood);
            p.icon_alpha = smooth((t - 1.6) / 0.4);
        }
        Mood::Sleepy => {
            p.height = 15.0 - 11.0 * opening;
            p.y = 3.0 * opening;
        }
        Mood::Excited | Mood::Download => {
            p.width += 3.0 * opening;
            p.height += 5.0 * opening;
            close = blink(t, &[1.5, 1.88]);
            if mood == Mood::Download {
                p.y = -4.0 * (t * 4.0).sin().abs() * smooth((2.3 - t) / 0.6);
                p.icon = Some(mood);
                p.icon_alpha = smooth((t - 1.8) / 0.3);
            }
        }
        Mood::Confused => {
            p.look = Look::Offline;
            p.height = 10.0;
            p.right_scale = 1.5;
            p.right_y = -2.0;
            p.detail = 0.5 - 0.5 * (t * std::f32::consts::TAU / 1.6).cos();
        }
        Mood::Relieved => {
            p.height = 8.0 + 7.0 * opening;
            close = blink(t, &[1.5]);
        }
        Mood::Bluetooth => {
            p.x = 5.0 * smooth((t - 0.3) / 0.5) * (1.0 - smooth((t - 2.2) / 0.4));
            p.icon = Some(mood);
            p.icon_alpha = smooth((t - 1.0) / 0.4);
        }
        Mood::Silent => {
            p.height = 15.0 - 11.0 * opening;
            p.icon = Some(mood);
            p.icon_alpha = smooth((t - 1.0) / 0.4);
        }
        Mood::Groovy => {
            let beat = t * std::f32::consts::TAU * 1.8;
            p.y = 2.5 * beat.sin() * opening;
            p.right_y = 2.0 * (beat + 1.0).sin() * opening;
            p.height += 2.0 * beat.cos() * opening;
        }
        Mood::Blink => {
            close = blink(t, &[0.5, 0.77]);
            p.icon = Some(mood);
            p.icon_alpha = smooth((t - 0.9) / 0.2);
        }
        Mood::Awake => {
            p.width += 3.0 * opening;
            p.height += 5.0 * opening;
            close = blink(t, &[1.3, 1.7]);
        }
        Mood::Sleep => {
            p.height = 15.0 - 13.5 * opening;
            p.y = 2.0 * opening;
        }
        Mood::Wake => {
            p.height = 1.5 + 13.5 * opening;
            close = blink(t, &[1.6]);
        }
        Mood::Dizzy => {
            p.look = Look::Strain;
            p.x = 0.6 * (t * std::f32::consts::TAU / 0.3).sin();
            p.y = 0.35 * (t * std::f32::consts::TAU / 0.3).cos();
            p.detail = (t / 1.5).fract();
        }
        Mood::Copy => {
            p.look = Look::Checks;
            let squash = (t * std::f32::consts::TAU / 0.55).sin() * (-t * 2.0).exp();
            p.width = 11.0 * (1.0 + 0.13 * squash);
            p.height = 11.0 * (1.0 - 0.13 * squash);
        }
        Mood::NightLight => {
            p.look = Look::Night;
            let breath = 0.5 - 0.5 * (t * std::f32::consts::TAU / 3.2).cos();
            p.opacity = 0.7 + 0.3 * breath;
            p.width = 11.0 * (0.96 + 0.06 * breath);
            p.height = 16.0 * (0.96 + 0.06 * breath);
        }
        Mood::Typing => {
            let keys = [
                (0.0, -4.0, -1.5),
                (0.25, 0.0, -1.5),
                (0.5, 4.0, -1.5),
                (0.58, -4.0, 2.0),
                (0.78, 0.5, 2.0),
                (0.92, 4.0, 2.0),
                (1.0, -4.0, -1.5),
            ];
            let phase = (t / 2.6).clamp(0.0, 1.0);
            for pair in keys.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if phase >= a.0 && phase <= b.0 {
                    let u = smooth(((phase - a.0) / (b.0 - a.0)).min(1.0));
                    p.x = a.1 + (b.1 - a.1) * u;
                    p.y = a.2 + (b.2 - a.2) * u;
                    break;
                }
            }
            close = blink(t, &[1.45]);
        }
    }
    p.height = p.height * (1.0 - close) + 1.5 * close;
    p
}
#[derive(Clone, Copy)]
pub struct Active {
    pub mood: Mood,
    pub at: Instant,
}
pub struct Engine {
    pub active: Option<Active>,
    pending: Option<Active>,
    last: [Option<Instant>; 17],
}
impl Default for Engine {
    fn default() -> Self {
        Self {
            active: None,
            pending: None,
            last: [None; 17],
        }
    }
}
impl Engine {
    pub fn trigger(&mut self, mood: Mood, now: Instant) -> bool {
        if self.last[mood as usize]
            .is_some_and(|t| now.saturating_duration_since(t) < mood.cooldown())
        {
            return false;
        }
        self.last[mood as usize] = Some(now);
        if mood != Mood::Typing && self.active.is_some_and(|a| a.mood == Mood::Typing) {
            self.active = None;
        }
        if self
            .pending
            .is_none_or(|p| mood.priority() >= p.mood.priority())
        {
            self.pending = Some(Active { mood, at: now });
        }
        true
    }
    pub fn cancel(&mut self, mood: Mood) {
        if self.active.is_some_and(|a| a.mood == mood) {
            self.active = None;
        }
        if self.pending.is_some_and(|a| a.mood == mood) {
            self.pending = None;
        }
    }
    pub fn clear(&mut self) {
        self.active = None;
        self.pending = None;
    }
    pub fn update(&mut self, enabled: bool, visible: bool, now: Instant) -> bool {
        if !enabled {
            self.clear();
            return false;
        }
        if self
            .pending
            .is_some_and(|p| now.saturating_duration_since(p.at) > Duration::from_secs(8))
        {
            self.pending = None;
        }
        if !visible {
            self.active = None;
            return false;
        }
        if self
            .active
            .is_some_and(|p| now.saturating_duration_since(p.at).as_secs_f32() >= p.mood.seconds())
        {
            self.active = None;
        }
        if self.active.is_none() {
            self.active = self.pending.take().map(|p| Active {
                mood: p.mood,
                at: now,
            });
        }
        self.active.is_some()
    }
    pub fn pose(&self) -> Option<Pose> {
        self.active
            .map(|p| pose(p.mood, p.at.elapsed().as_secs_f32()))
    }
}

/// Rising-edge battery events. Unknown readings and desktops without a battery stay quiet.
pub fn power(previous: (u8, u8), current: (u8, u8), battery_present: bool) -> Option<Mood> {
    if !battery_present || current.0 > 1 || current.1 > 100 {
        return None;
    }
    if previous.0 == 0 && current.0 == 1 {
        Some(Mood::Happy)
    } else if previous.1 < 100 && current.1 == 100 && current.0 == 1 {
        Some(Mood::Excited)
    } else if previous.1 >= 20 && previous.1 <= 100 && current.1 < 20 && current.0 == 0 {
        Some(Mood::Sleepy)
    } else {
        None
    }
}
#[derive(Default)]
pub struct Cpu {
    previous: Option<(u64, u64, u64)>,
    high: Option<Instant>,
    latched: bool,
}
impl Cpu {
    pub fn sample(&mut self, sample: Option<(u64, u64, u64)>, now: Instant) -> bool {
        let Some(current) = sample else {
            self.previous = None;
            self.high = None;
            return false;
        };
        let old = self.previous.replace(current);
        let Some(old) = old else {
            return false;
        };
        let total = current.1.saturating_sub(old.1) + current.2.saturating_sub(old.2);
        let idle = current.0.saturating_sub(old.0);
        if total == 0 || idle > total {
            self.high = None;
            return false;
        }
        let usage = 1.0 - idle as f64 / total as f64;
        if usage < 0.75 {
            self.high = None;
            self.latched = false;
        } else if usage >= 0.9 {
            let start = self.high.get_or_insert(now);
            if !self.latched && now.saturating_duration_since(*start) >= Duration::from_secs(20) {
                self.latched = true;
                return true;
            }
        } else {
            self.high = None;
        }
        false
    }
}
pub fn cpu_snapshot() -> Option<(u64, u64, u64)> {
    use windows_sys::Win32::Foundation::FILETIME;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemTimes(idle: *mut FILETIME, kernel: *mut FILETIME, user: *mut FILETIME) -> i32;
    }
    unsafe {
        let mut idle: FILETIME = std::mem::zeroed();
        let mut kernel: FILETIME = std::mem::zeroed();
        let mut user: FILETIME = std::mem::zeroed();
        if GetSystemTimes(&mut idle, &mut kernel, &mut user) == 0 {
            return None;
        }
        let value = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
        Some((value(idle), value(kernel), value(user)))
    }
}
pub const WM_SESSION: u32 = 0x02b1;
pub struct SessionWatcher(windows_sys::Win32::Foundation::HWND);
#[link(name = "wtsapi32")]
extern "system" {
    fn WTSRegisterSessionNotification(
        hwnd: windows_sys::Win32::Foundation::HWND,
        flags: u32,
    ) -> i32;
    fn WTSUnRegisterSessionNotification(hwnd: windows_sys::Win32::Foundation::HWND) -> i32;
}
impl SessionWatcher {
    pub unsafe fn start(hwnd: windows_sys::Win32::Foundation::HWND) -> Option<Self> {
        (WTSRegisterSessionNotification(hwnd, 0) != 0).then_some(Self(hwnd))
    }
}
impl Drop for SessionWatcher {
    fn drop(&mut self) {
        unsafe {
            WTSUnRegisterSessionNotification(self.0);
        }
    }
}
pub fn native_check() -> Result<Vec<String>, String> {
    use windows::Win32::System::Com::*;
    let initialized = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
    let result = (|| {
        let first = cpu_snapshot().ok_or("Cannot read system CPU times")?;
        std::thread::sleep(Duration::from_millis(150));
        let second = cpu_snapshot().ok_or("Cannot read updated CPU times")?;
        if second.1 + second.2 <= first.1 + first.2 {
            return Err("System CPU counters did not advance".into());
        }
        let mut results =
            vec!["PASS native system CPU counters advance without creating CPU load".into()];
        results.extend(unsafe { crate::activity::native_check() });
        match crate::bluetooth::Watcher::start(0) {
            Ok(watcher) => {
                // AEP discovery's initial enumeration can take about 30 seconds.
                let deadline = Instant::now() + Duration::from_secs(35);
                while !watcher.ready() && Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(25));
                }
                if !watcher.ready() {
                    return Err("Bluetooth baseline enumeration did not finish".into());
                }
                if watcher.take().is_some() {
                    return Err("Existing Bluetooth device produced a startup reaction".into());
                }
                results.push("PASS native paired Bluetooth watcher enumerates a silent baseline and stops cleanly".into());
            }
            Err(error) => results.push(format!(
                "SKIP native Bluetooth watcher unavailable on this device: {error}"
            )),
        }
        Ok(results)
    })();
    if initialized {
        unsafe {
            CoUninitialize();
        }
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_expression_is_finite_bounded_and_returns_to_clock() {
        for mood in ALL {
            for n in 0..=240 {
                let t = mood.seconds() * n as f32 / 240.0;
                let p = pose(mood, t);
                assert!(p.x.is_finite() && p.y.is_finite() && (1.4..=20.1).contains(&p.height));
                assert!((0.0..=1.0).contains(&p.roll));
                if n == 0 || n == 240 {
                    assert_eq!(p.roll, 0.0);
                }
            }
        }
        assert!(pose(Mood::Happy, 1.0).smile > 0.9);
        assert!(pose(Mood::Excited, 1.5).height < 2.0 && pose(Mood::Excited, 1.88).height < 2.0);
        assert_eq!(pose(Mood::Copy, 1.6).look, Look::Checks);
        assert!(pose(Mood::Sleep, 1.0).height < 2.0 && pose(Mood::Wake, 0.0).height < 2.0);
    }
    #[test]
    fn reactions_coalesce_expire_and_stop_when_hidden_or_disabled() {
        let mut e = Engine::default();
        let now = Instant::now();
        assert!(e.trigger(Mood::Copy, now));
        assert!(!e.trigger(Mood::Copy, now));
        assert!(!e.update(true, false, now));
        assert!(e.update(true, true, now));
        assert!(!e.update(true, true, now + Duration::from_secs(5)));
        e.trigger(Mood::Awake, now + Duration::from_secs(5));
        e.trigger(Mood::Copy, now + Duration::from_secs(5));
        e.update(true, true, now + Duration::from_secs(5));
        assert_eq!(e.active.unwrap().mood, Mood::Awake);
        assert!(!e.update(false, true, now));
        assert!(e.pending.is_none());
        e.trigger(Mood::Bluetooth, now);
        assert!(!e.update(true, true, now + Duration::from_secs(9)));
    }
    #[test]
    fn new_context_shapes_and_cancellation_keep_priority() {
        assert_eq!(pose(Mood::Dizzy, 1.0).look, Look::Strain);
        assert_eq!(pose(Mood::Copy, 1.0).look, Look::Checks);
        assert_eq!(pose(Mood::Confused, 1.0).look, Look::Offline);
        assert_eq!(pose(Mood::NightLight, 1.0).look, Look::Night);
        let before = pose(Mood::Typing, 0.2);
        let after = pose(Mood::Typing, 1.0);
        assert!(before.x < after.x);
        let mut engine = Engine::default();
        let now = Instant::now();
        engine.trigger(Mood::Typing, now);
        engine.update(true, true, now);
        engine.trigger(Mood::Awake, now);
        engine.cancel(Mood::Typing);
        assert!(engine.active.is_none());
        engine.update(true, true, now);
        assert_eq!(engine.active.unwrap().mood, Mood::Awake);
    }
    #[test]
    fn battery_events_are_edges_not_percent_polling() {
        assert_eq!(power((0, 50), (1, 50), true), Some(Mood::Happy));
        assert_eq!(power((1, 99), (1, 100), true), Some(Mood::Excited));
        assert_eq!(power((0, 20), (0, 19), true), Some(Mood::Sleepy));
        for (a, b) in [
            ((0, 19), (0, 18)),
            ((1, 100), (1, 100)),
            ((255, 255), (1, 255)),
            ((0, 20), (0, 20)),
        ] {
            assert_eq!(power(a, b, true), None);
        }
        assert_eq!(power((0, 20), (0, 19), false), None);
    }
    #[test]
    fn cpu_requires_sustained_load_then_recovery_before_another_event() {
        let mut cpu = Cpu::default();
        let now = Instant::now();
        for n in 0..50 {
            assert_eq!(
                cpu.sample(Some((n * 5, n * 100, 0)), now + Duration::from_secs(n)),
                n == 21
            );
        }
        assert!(!cpu.sample(Some((10000, 10000, 10000)), now + Duration::from_secs(51)));
        assert!(!cpu.sample(None, now));
    }
}
