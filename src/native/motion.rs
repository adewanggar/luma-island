use crate::*;
use std::cell::Cell;

pub const FRAME: Duration = Duration::from_nanos(16_666_667);
pub const SLIDE: Duration = Duration::from_millis(310);
pub const LEAVE_DELAY: Duration = Duration::from_millis(90);

pub struct HeaderPose {
    pub progress: f32,
    pub battery_x: f32,
    pub clock_center_x: f32,
    pub y: f32,
    pub radius: f32,
    pub font: f32,
}
pub fn header_pose(width: f32, minimal: bool, lyrics: bool) -> HeaderPose {
    let closed = if minimal { 112.0 } else { 150.0 };
    let expanded = if lyrics { 520.0 } else { 420.0 };
    let p = ((width - closed) / (expanded - closed)).clamp(-0.05, 1.05);
    let start_battery = 265.0;
    let end_battery = (640.0 - expanded) / 2.0 + 146.0;
    let start_clock = 640.0 / 2.0;
    let end_clock = (640.0 - expanded) / 2.0 + 288.0;
    HeaderPose {
        progress: p,
        battery_x: start_battery + (end_battery - start_battery) * p,
        clock_center_x: start_clock + (end_clock - start_clock) * p,
        y: 15.0 + 3.0 * p,
        radius: 6.0 + p,
        font: 14.0 + 1.5 * p,
    }
}
// The visualizer occupies a right-aligned slot, with a measured clock-text gap.
// Omit it when an intermediate narrow frame cannot fit both elements.
pub fn visualizer_x(width: f32, clock_center: f32, clock_width: f32) -> Option<f32> {
    let x = (640.0 + width) / 2.0 - 32.0;
    (x >= clock_center + clock_width / 2.0 + 10.0).then_some(x)
}

#[derive(Clone, Copy)]
pub struct ShapeMotion {
    pub start: Instant,
    pub duration: Duration,
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub closing: bool,
}
impl ShapeMotion {
    pub fn size(&self) -> (f32, f32) {
        let t = self.start.elapsed().as_secs_f32() / self.duration.as_secs_f32();
        // A thin browser line must never shrink below its target or bounce back up.
        let p = if self.closing || self.to.1 < self.from.1 {
            glide(t)
        } else {
            bounce(t)
        };
        (
            (self.from.0 + (self.to.0 - self.from.0) * p).max(8.0),
            (self.from.1 + (self.to.1 - self.from.1) * p).max(2.0),
        )
    }
}
// Zero velocity at both ends, with one small overshoot on expansion.
pub fn bounce(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(3) * (1. + 3. * t - 8.6 * t * t)
}

// Start at rest, accelerate, then take slightly longer to settle.
pub fn glide(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    (t * t * (6. - 8. * t + 3. * t * t)).clamp(0., 1.)
}

pub fn slide_progress(transition: &Transition) -> f32 {
    glide(transition.start.elapsed().as_secs_f32() / SLIDE.as_secs_f32())
}

// Brighten controls gradually. Retarget from the current value on fast reversals.
#[derive(Default)]
pub struct Fade {
    from: f32,
    to: f32,
    start: Option<Instant>,
}
impl Fade {
    const LENGTH: Duration = Duration::from_millis(135);
    pub fn value(&self) -> f32 {
        self.start.map_or(self.to, |at| {
            self.from
                + (self.to - self.from)
                    * glide(at.elapsed().as_secs_f32() / Self::LENGTH.as_secs_f32())
        })
    }
    pub fn set(&mut self, on: bool) {
        let target = if on { 1. } else { 0. };
        if self.to != target {
            self.from = self.value();
            self.to = target;
            self.start = Some(Instant::now());
        }
    }
    pub fn finish(&mut self, on: bool) {
        self.to = if on { 1. } else { 0. };
        self.start = None;
    }
    pub fn moving(&self) -> bool {
        self.start.is_some_and(|at| at.elapsed() < Self::LENGTH)
    }
}

fn display_interval(hz: i32) -> Duration {
    if !(48..=500).contains(&hz) {
        return FRAME;
    }
    Duration::from_secs_f64(1. / hz.min(144) as f64)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerMode {
    PluggedIn,
    Battery,
    Saver,
}
impl PowerMode {
    pub fn detect(status: &SYSTEM_POWER_STATUS) -> Self {
        if status.SystemStatusFlag == 1 {
            Self::Saver
        } else if status.ACLineStatus == 0 {
            Self::Battery
        } else {
            Self::PluggedIn
        }
    }
    pub fn economical(self) -> bool {
        self != Self::PluggedIn
    }
    // Use integer screen-refresh divisors on battery to keep frame spacing even.
    fn interval(self, display: Duration, interactive: bool) -> Duration {
        if self == Self::PluggedIn {
            return if interactive {
                display
            } else {
                display.max(FRAME)
            };
        }
        let limit = match (self, interactive) {
            (Self::Battery, true) => 90,
            (Self::Battery, false) => 36,
            (_, true) => 60,
            (_, false) => 24,
        };
        let hz = (1. / display.as_secs_f64()).round() as u32;
        display * hz.div_ceil(limit)
    }
}

unsafe fn primary_interval() -> Duration {
    let dc = GetDC(null_mut());
    if dc.is_null() {
        return FRAME;
    }
    let hz = GetDeviceCaps(dc, VREFRESH as i32);
    ReleaseDC(null_mut(), dc);
    display_interval(hz)
}

#[derive(serde::Serialize)]
struct FrameSample {
    segment: u32,
    at_ms: f64,
    render_ms: f64,
    width: f32,
    height: f32,
    phase: &'static str,
}
pub struct FrameClock {
    pub handle: HANDLE,
    active: Cell<bool>,
    next: Cell<Instant>,
    interval: Cell<Duration>,
    pub power: Cell<PowerMode>,
    origin: Instant,
    segment: Cell<u32>,
    trace: RefCell<Option<Vec<FrameSample>>>,
}
impl FrameClock {
    pub unsafe fn new(power: PowerMode) -> Result<Self, String> {
        let handle = CreateWaitableTimerExW(null(), null(), 2, TIMER_ALL_ACCESS);
        if handle.is_null() {
            return Err(format!(
                "High resolution animation timer: {}",
                std::io::Error::last_os_error()
            ));
        }
        let now = Instant::now();
        Ok(Self {
            handle,
            active: Cell::new(false),
            next: Cell::new(now),
            interval: Cell::new(primary_interval()),
            power: Cell::new(power),
            origin: now,
            segment: Cell::new(0),
            trace: RefCell::new(std::env::var_os("LUMA_TRACE_FRAMES").map(|_| Vec::new())),
        })
    }
    pub unsafe fn display_changed(&self) {
        self.interval.set(primary_interval());
    }
    pub unsafe fn start(&self) {
        if !self.active.replace(true) {
            self.segment.set(self.segment.get() + 1);
            self.next
                .set(Instant::now() + self.power.get().interval(self.interval.get(), true));
            self.arm();
        }
    }
    unsafe fn arm(&self) {
        let delay = self.next.get().saturating_duration_since(Instant::now());
        let due = -((delay.as_nanos().max(100) / 100) as i64);
        SetWaitableTimer(self.handle, &due, 0, None, null(), 0);
    }
    pub unsafe fn reschedule(&self, interactive: bool) {
        if !self.active.get() {
            return;
        }
        let now = Instant::now();
        let interval = self.power.get().interval(self.interval.get(), interactive);
        let mut next = self.next.get() + interval;
        if next <= now {
            // Drop missed frames without iterating through time spent asleep.
            let late = now.duration_since(next).as_nanos() % interval.as_nanos();
            next = now + interval - Duration::from_nanos(late as u64);
        }
        self.next.set(next);
        self.arm();
    }
    pub unsafe fn stop(&self) {
        self.active.set(false);
        CancelWaitableTimer(self.handle);
    }
    pub fn record(&self, render: Duration, size: (f32, f32), phase: &'static str) {
        if let Some(trace) = self.trace.borrow_mut().as_mut() {
            trace.push(FrameSample {
                segment: self.segment.get(),
                at_ms: self.origin.elapsed().as_secs_f64() * 1000.0,
                render_ms: render.as_secs_f64() * 1000.0,
                width: size.0,
                height: size.1,
                phase,
            });
        }
    }
    pub fn active(&self) -> bool {
        self.active.get()
    }
}
impl Drop for FrameClock {
    fn drop(&mut self) {
        unsafe {
            self.stop();
            CloseHandle(self.handle);
        }
        if let Some(trace) = self.trace.borrow().as_ref() {
            let root = Store::new().root;
            std::fs::create_dir_all(&root).ok();
            if let Ok(bytes) = serde_json::to_vec_pretty(trace) {
                std::fs::write(root.join("frame-trace.json"), bytes).ok();
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subtle_bounce_lands_exactly() {
        assert!(bounce(0.0).abs() < 0.0001);
        assert_eq!(bounce(1.0), 1.0);
        let peak = (0..=1000)
            .map(|i| bounce(i as f32 / 1000.0))
            .fold(0.0f32, f32::max);
        assert!(peak > 1.02 && peak < 1.04);
    }
    #[test]
    fn refresh_rate_is_bounded_and_invalid_modes_fall_back() {
        assert_eq!(display_interval(0), FRAME);
        assert_eq!(display_interval(1), FRAME);
        assert_eq!(display_interval(240), display_interval(144));
        assert!(display_interval(144) < Duration::from_millis(7));
        assert!(display_interval(90) < FRAME);
    }
    #[test]
    fn battery_pacing_uses_display_divisors_and_respects_saver() {
        let display = display_interval(144);
        assert_eq!(PowerMode::PluggedIn.interval(display, true), display);
        assert_eq!(PowerMode::Battery.interval(display, true), display * 2);
        assert_eq!(PowerMode::Battery.interval(display, false), display * 4);
        assert_eq!(PowerMode::Saver.interval(display, true), display * 3);
        assert_eq!(PowerMode::Saver.interval(display, false), display * 6);
        assert_eq!(PowerMode::Battery.interval(FRAME, true), FRAME);
        assert_eq!(PowerMode::Battery.interval(FRAME, false), FRAME * 2);
        let mut status = unsafe { std::mem::zeroed::<SYSTEM_POWER_STATUS>() };
        assert_eq!(PowerMode::detect(&status), PowerMode::Battery);
        status.ACLineStatus = 1;
        assert_eq!(PowerMode::detect(&status), PowerMode::PluggedIn);
        status.SystemStatusFlag = 1;
        assert_eq!(PowerMode::detect(&status), PowerMode::Saver);
    }
    #[test]
    fn slide_and_collapse_start_and_finish_at_rest() {
        assert!(glide(0.001) < 0.00001 && bounce(0.001) < 0.00002);
        let mut last = 0.;
        for step in 0..=1000 {
            let v = glide(step as f32 / 1000.);
            assert!(v + 0.000001 >= last && v <= 1.000001);
            last = v;
        }
        assert_eq!(glide(1.), 1.);
    }
    #[test]
    fn sixty_hertz_and_quick_leave() {
        assert!((FRAME.as_secs_f64() * 60.0 - 1.0).abs() < 0.00001);
        assert!(LEAVE_DELAY < Duration::from_millis(100));
    }
    #[test]
    fn thin_notch_bounce_stays_visible() {
        for elapsed in (0..=300).step_by(3) {
            let motion = ShapeMotion {
                start: Instant::now() - Duration::from_millis(elapsed),
                duration: Duration::from_millis(300),
                from: (420.0, 164.0),
                to: (112.0, 5.0),
                closing: true,
            };
            assert!(motion.size().1 >= 4.999);
        }
    }
    #[test]
    fn shared_header_grows_and_moves_continuously() {
        let closed = header_pose(150.0, false, false);
        let expanded = header_pose(420.0, false, false);
        assert_eq!(closed.battery_x, 265.0);
        assert_eq!(closed.clock_center_x, 320.0);
        assert_eq!(expanded.battery_x, 256.0);
        assert!(expanded.font > closed.font && expanded.radius > closed.radius);
        let half = header_pose(285.0, false, false);
        assert!(
            (half.clock_center_x - (closed.clock_center_x + expanded.clock_center_x) / 2.0).abs()
                < 0.001
        );
        for i in 1..=100 {
            let previous = header_pose(150.0 + 270.0 * (i - 1) as f32 / 100.0, false, false);
            let next = header_pose(150.0 + 270.0 * i as f32 / 100.0, false, false);
            assert!((next.clock_center_x - previous.clock_center_x).abs() < 1.0);
        }
    }
    #[test]
    fn visualizer_reserves_clock_space_through_all_header_widths() {
        for minimal in [false, true] {
            for lyrics in [false, true] {
                for width in 120..=620 {
                    let pose = header_pose(width as f32, minimal, lyrics);
                    for clock_width in [40.0, 50.0, 64.0, 76.0] {
                        if let Some(x) =
                            visualizer_x(width as f32, pose.clock_center_x, clock_width)
                        {
                            assert!(x >= pose.clock_center_x + clock_width / 2.0 + 10.0);
                            assert!(x + 15.0 <= (640.0 + width as f32) / 2.0 - 8.0);
                        }
                    }
                }
            }
        }
        assert!(visualizer_x(150.0, 320.0, 50.0).is_some());
        assert!(
            visualizer_x(600.0, header_pose(600.0, false, false).clock_center_x, 76.0).is_some()
        );
    }
}
