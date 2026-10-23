use std::time::{Duration, Instant};

pub const LENGTH: f32 = 7.0;
pub struct Eyes {
    pub start: Option<Instant>,
    pub due: Instant,
    cycle: u32,
}
impl Default for Eyes {
    fn default() -> Self {
        Self {
            start: None,
            due: Instant::now() + Duration::from_secs(20),
            cycle: 0,
        }
    }
}
impl Eyes {
    pub fn update(&mut self, eligible: bool, now: Instant) -> bool {
        if !eligible {
            self.start = None;
            self.due = now + Duration::from_secs(20);
            return false;
        }
        if let Some(start) = self.start {
            if now.saturating_duration_since(start).as_secs_f32() >= LENGTH {
                self.start = None;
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
        self.start.map(|s| pose(s.elapsed().as_secs_f32()))
    }
}
pub struct Pose {
    pub alpha: f32,
    pub x: f32,
    pub height: f32,
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn pose(t: f32) -> Pose {
    let alpha = smooth(t / 0.4) * smooth((LENGTH - t) / 0.5);
    let x = 5.0 * smooth((t - 0.8) / 0.45) - 10.0 * smooth((t - 2.5) / 0.5)
        + 5.0 * smooth((t - 4.6) / 0.5);
    let mut blink: f32 = 0.0;
    for center in [1.9, 4.0, 4.32, 5.9] {
        let d = (t - center).abs();
        blink = blink.max(smooth(1.0 - d / 0.12));
    }
    Pose {
        alpha,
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
    fn smooth_looks_blinks_and_fades() {
        assert_eq!(pose(0.0).alpha, 0.0);
        assert_eq!(pose(LENGTH).alpha, 0.0);
        assert!(pose(1.5).x > 4.9);
        assert!(pose(3.3).x < -4.9);
        assert!(pose(1.9).height < 2.0);
        assert!(pose(2.2).height > 14.0);
        for i in 0..700 {
            let p = pose(i as f32 / 100.0);
            assert!((0.0..=1.0).contains(&p.alpha));
            assert!((1.4..=15.1).contains(&p.height));
        }
    }
}
