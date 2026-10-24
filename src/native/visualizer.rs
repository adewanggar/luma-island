//! Lightweight playback animation; does not capture audio or estimate frequencies.
pub fn heights(seconds: f64) -> [f32; 5] {
    std::array::from_fn(|i| {
        let phase = i as f64;
        let sway = (seconds * 3.7 + phase * 0.85).sin() * 0.5 + 0.5;
        let pulse = (seconds * (7.6 + phase * 0.31) + phase * 1.7).sin() * 0.5 + 0.5;
        (3.0 + 10.0 * (sway * 0.6 + pulse * 0.4)) as f32
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bars_stay_inside_the_notch_and_move_smoothly() {
        let mut previous = heights(0.0);
        for frame in 1..3600 {
            let current = heights(frame as f64 / 60.0);
            for i in 0..5 {
                assert!((3.0..=13.0).contains(&current[i]));
                assert!((current[i] - previous[i]).abs() < 0.6);
            }
            previous = current;
        }
    }
    #[test]
    fn bars_have_independent_motion_over_long_uptime() {
        for start in [0.0, 3600.0, 86400.0 * 30.0] {
            let a = heights(start);
            let b = heights(start + 0.2);
            assert!(
                a.iter()
                    .zip(b)
                    .filter(|(a, b)| (**a - *b).abs() > 0.1)
                    .count()
                    >= 3
            );
            assert!(a.windows(2).any(|pair| (pair[0] - pair[1]).abs() > 1.0));
        }
    }
}
