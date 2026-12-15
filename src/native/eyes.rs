use std::time::{Duration, Instant};

pub const LENGTH: f32 = 7.0;
pub const ROLL_SECONDS: f32 = 0.38;
const ROW_HEIGHT: f32 = 30.0;
pub struct Eyes {
    pub start: Option<Instant>,
    pub due: Instant,
    cycle: u32,
    pub sleepy: bool,
}
impl Default for Eyes {
    fn default() -> Self {
        Self {
            start: None,
            due: Instant::now() + Duration::from_secs(20),
            cycle: 0,
            sleepy: false,
        }
    }
}
impl Eyes {
    pub fn update(&mut self, eligible: bool, now: Instant) -> bool {
        if !eligible {
            self.start = None;
            self.sleepy = false;
            self.due = now + Duration::from_secs(20);
            return false;
        }
        if let Some(start) = self.start {
            if now.saturating_duration_since(start).as_secs_f32() >= LENGTH {
                self.start = None;
                self.sleepy = false;
                self.cycle = self.cycle.wrapping_add(1);
                self.due = now + Duration::from_secs(22 + (self.cycle as u64 * 7 % 15));
                return false;
            }
        } else if now >= self.due {
            self.start = Some(now);
        }
        self.start.is_some()
    }
    pub fn pose(&self) -> Option<Pose> {
        self.start.map(|s| {
            let t = s.elapsed().as_secs_f32();
            let mut p = pose(t);
            if self.sleepy {
                let droop = smooth((t - 0.55) / 1.3) * smooth((LENGTH - t - 0.5) / 0.7);
                p.x *= 1. - droop;
                p.eyes_y += droop * (2.4 + 1.2 * (t * 2.2).sin());
                p.height = p.height.min(15. - 13. * droop);
            }
            p
        })
    }
}
pub struct Pose {
    pub clock_y: f32,
    pub eyes_y: f32,
    pub x: f32,
    pub height: f32,
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn pose(t: f32) -> Pose {
    let progress = smooth(t / ROLL_SECONDS) * smooth((LENGTH - t) / ROLL_SECONDS);
    let x = 5.0 * smooth((t - 0.8) / 0.45) - 10.0 * smooth((t - 2.5) / 0.5)
        + 5.0 * smooth((t - 4.6) / 0.5);
    let mut blink: f32 = 0.0;
    for center in [1.9, 4.0, 4.32, 5.9] {
        let d = (t - center).abs();
        blink = blink.max(smooth(1.0 - d / 0.12));
    }
    Pose {
        clock_y: -ROW_HEIGHT * progress,
        eyes_y: ROW_HEIGHT * (1.0 - progress),
        x,
        height: 15.0 - 13.5 * blink,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn occasional_and_interruptible() {
        let mut eyes = Eyes::default();
        let now = Instant::now();
        assert!(!eyes.update(true, now));
        assert!(eyes.update(true, now + Duration::from_secs(21)));
        assert!(!eyes.update(false, now + Duration::from_secs(22)));
        assert!(eyes.start.is_none());
        assert!(!eyes.update(true, now + Duration::from_secs(23)));
        assert!(eyes.update(true, now + Duration::from_secs(43)));
        assert!(!eyes.update(true, now + Duration::from_secs(51)));
        assert!(eyes.start.is_none());
    }
    #[test]
    fn smooth_looks_and_blinks() {
        assert!(pose(1.5).x > 4.9);
        assert!(pose(3.3).x < -4.9);
        assert!(pose(1.9).height < 2.0);
        assert!(pose(2.2).height > 14.0);
        for i in 0..700 {
            let p = pose(i as f32 / 100.0);
            assert!((1.4..=15.1).contains(&p.height));
        }
    }
    #[test]
    fn clock_and_eyes_roll_as_adjacent_rows_and_return_without_a_jump() {
        for t in [0.0, LENGTH] {
            let p = pose(t);
            assert_eq!(p.clock_y, 0.0);
            assert_eq!(p.eyes_y, ROW_HEIGHT);
        }
        for t in [ROLL_SECONDS, 3.0, LENGTH - ROLL_SECONDS] {
            let p = pose(t);
            assert!((p.clock_y + ROW_HEIGHT).abs() < 0.0001);
            assert!(p.eyes_y.abs() < 0.0001);
        }
        let mut previous = pose(0.0);
        for i in 1..=100 {
            let t = ROLL_SECONDS * i as f32 / 100.0;
            let entering = pose(t);
            let leaving = pose(LENGTH - t);
            assert!(entering.clock_y <= previous.clock_y);
            assert!((entering.clock_y - previous.clock_y).abs() < 0.5);
            assert!((entering.eyes_y - entering.clock_y - ROW_HEIGHT).abs() < 0.0001);
            assert!((entering.clock_y - leaving.clock_y).abs() < 0.0001);
            assert!((entering.eyes_y - leaving.eyes_y).abs() < 0.0001);
            previous = entering;
        }
    }
}
