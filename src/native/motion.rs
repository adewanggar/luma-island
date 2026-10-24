use crate::*;
use std::cell::Cell;

pub const FRAME: Duration = Duration::from_nanos(16_666_667);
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
        let p = bounce(self.start.elapsed().as_secs_f32() / self.duration.as_secs_f32());
        (
            (self.from.0 + (self.to.0 - self.from.0) * p).max(8.0),
            (self.from.1 + (self.to.1 - self.from.1) * p).max(2.0),
        )
    }
}
// Ease out with a restrained 3.2% overshoot and a zero-velocity landing.
pub fn bounce(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 1.9 * x * x * x + 0.9 * x * x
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
    origin: Instant,
    segment: Cell<u32>,
    trace: RefCell<Option<Vec<FrameSample>>>,
}
impl FrameClock {
    pub unsafe fn new() -> Result<Self, String> {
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
            origin: now,
            segment: Cell::new(0),
            trace: RefCell::new(std::env::var_os("LUMA_TRACE_FRAMES").map(|_| Vec::new())),
        })
    }
    pub unsafe fn start(&self) {
        if !self.active.replace(true) {
            self.segment.set(self.segment.get() + 1);
            self.next.set(Instant::now() + FRAME);
            self.arm();
        }
    }
    unsafe fn arm(&self) {
        let delay = self.next.get().saturating_duration_since(Instant::now());
        let due = -((delay.as_nanos().max(100) / 100) as i64);
        SetWaitableTimer(self.handle, &due, 0, None, null(), 0);
    }
    pub unsafe fn reschedule(&self) {
        if !self.active.get() {
            return;
        }
        let now = Instant::now();
        let mut next = self.next.get() + FRAME;
        while next <= now {
            next += FRAME;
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
            assert!(motion.size().1 >= 2.0);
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
