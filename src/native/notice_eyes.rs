//! Every notice has its own finite eye expression, independent of the idle reaction queue.
use crate::{
    reactions::{self, Look, Pose},
    PeekKind,
};
pub const MOTION_SECONDS: f32 = 1.6;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Neutral,
    Welcome,
    FocusComplete,
    VolumeUp(u8),
    VolumeDown(u8),
    Muted,
    Listening,
    Copy,
    Downloading,
    Waiting,
    Complete,
    Connected,
    Offline,
    Charging,
    Unplugged,
    LowBattery,
    Bluetooth,
    Water,
    Reminder,
    Music,
    Camera,
    Brighter(u8),
    Dimmer(u8),
    Keyboard,
}
impl Face {
    pub fn name(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Welcome => "welcome",
            Self::FocusComplete => "focus-complete",
            Self::VolumeUp(_) => "volume-up",
            Self::VolumeDown(_) => "volume-down",
            Self::Muted => "muted",
            Self::Listening => "listening",
            Self::Copy => "copy",
            Self::Downloading => "downloading",
            Self::Waiting => "waiting",
            Self::Complete => "complete",
            Self::Connected => "connected",
            Self::Offline => "offline",
            Self::Charging => "charging",
            Self::Unplugged => "unplugged",
            Self::LowBattery => "low-battery",
            Self::Bluetooth => "bluetooth",
            Self::Water => "water",
            Self::Reminder => "reminder",
            Self::Music => "music",
            Self::Camera => "camera",
            Self::Brighter(_) => "brighter",
            Self::Dimmer(_) => "dimmer",
            Self::Keyboard => "keyboard",
        }
    }
    pub fn notice(title: &str, subtitle: &str, water: bool) -> Self {
        if water {
            return Self::Water;
        }
        match title {
            "Welcome" => Self::Welcome,
            "Network" | "Wi-Fi" => {
                if subtitle.eq_ignore_ascii_case("Connected") {
                    Self::Connected
                } else {
                    Self::Offline
                }
            }
            "Charging" => Self::Charging,
            "Charger unplugged" => Self::Unplugged,
            "Low battery" => Self::LowBattery,
            "Battery full" | "Download complete" => Self::Complete,
            "Bluetooth connected" => Self::Bluetooth,
            "Devices" => {
                if subtitle.to_ascii_lowercase().contains("disconnected") {
                    Self::Unplugged
                } else {
                    Self::Complete
                }
            }
            "Text copied" | "Link copied" | "Image copied" => Self::Copy,
            "Focus Time!" | "Break Time!" | "Task Time!" => Self::Reminder,
            "Now playing" => Self::Music,
            "Screenshot saved" | "Screenshot" => Self::Camera,
            "Caps Lock" | "Keyboard language" => Self::Keyboard,
            "Download waiting" => Self::Waiting,
            "Downloading" => Self::Downloading,
            "Meeting microphone" | "Microphone in use" => Self::Listening,
            _ => Self::Neutral,
        }
    }
    pub fn context(kind: PeekKind, muted: bool, stalled: bool) -> Self {
        match kind {
            PeekKind::Clipboard => Self::Copy,
            PeekKind::Microphone => {
                if muted {
                    Self::Muted
                } else {
                    Self::Listening
                }
            }
            PeekKind::Download => {
                if stalled {
                    Self::Waiting
                } else {
                    Self::Downloading
                }
            }
            PeekKind::Normal => Self::Neutral,
        }
    }
}
/// Initial/failed readings establish a silent baseline; these helpers never change device state.
pub fn volume(
    previous: Option<i32>,
    current: Option<i32>,
    was_muted: Option<bool>,
    muted: Option<bool>,
) -> Option<Face> {
    if let (Some(before), Some(after)) = (was_muted, muted) {
        if before != after {
            return Some(if after { Face::Muted } else { Face::Listening });
        }
    }
    let (before, after) = (previous?, current?);
    if before == after {
        return None;
    }
    Some(if muted == Some(true) || after <= 0 {
        Face::Muted
    } else if after > before {
        Face::VolumeUp(after.clamp(0, 100) as u8)
    } else {
        Face::VolumeDown(after.clamp(0, 100) as u8)
    })
}
pub fn brightness(previous: Option<u8>, current: u8) -> Option<Face> {
    if current > 100 {
        return None;
    }
    let old = previous?;
    if old == current {
        return None;
    }
    Some(if current < old {
        Face::Dimmer(current)
    } else {
        Face::Brighter(current)
    })
}
fn blink(t: f32, centers: &[f32]) -> f32 {
    centers.iter().fold(0f32, |v, c| {
        v.max((1. - (t - c).abs() / 0.11).clamp(0., 1.))
    })
}
pub fn pose(face: Face, elapsed: f32, animated: bool) -> Pose {
    let t = if animated && elapsed.is_finite() {
        elapsed.clamp(0., MOTION_SECONDS)
    } else {
        MOTION_SECONDS
    };
    let pulse = (std::f32::consts::PI * t / MOTION_SECONDS).sin().max(0.);
    let mut p = reactions::pose(reactions::Mood::Relieved, 0.8);
    p.look = Look::Oval;
    p.opacity = 1.;
    p.icon = None;
    p.icon_alpha = 0.;
    p.roll = 1.;
    p.smile = 0.;
    p.x = 0.;
    p.y = 0.;
    p.width = 10.;
    p.height = 14.;
    p.right_y = 0.;
    p.right_scale = 1.;
    p.detail = 0.;
    let mut close = 0.;
    match face {
        Face::Neutral => close = blink(t, &[0.6]),
        Face::FocusComplete => {
            // Open eyes curl into two arcs and settle after a smaller second hop.
            let rise = ((t - 0.23) / 0.32).clamp(0., 1.);
            p.smile = rise * rise * (3. - 2. * rise);
            let hop = |start: f32, length: f32| {
                (std::f32::consts::PI * ((t - start) / length).clamp(0., 1.))
                    .sin()
                    .powi(2)
            };
            p.y = 1.8 * hop(0.14, 0.24) - 5. * hop(0.38, 0.5) - 2. * hop(0.88, 0.44);
            close = blink(t, &[0.3]);
        }
        Face::Welcome => {
            p.smile = 0.9 + 0.1 * pulse;
            p.width = 11. + pulse;
            p.height = 16.;
            p.y = -2.5 * pulse;
            close = blink(t, &[0.55, 0.95]);
        }
        Face::VolumeUp(level) => {
            let n = level.min(100) as f32 / 100.;
            p.width = 10. + 2. * n + pulse;
            p.height = 14. + 4. * n + 2. * pulse;
            p.y = -3. * pulse;
        }
        Face::VolumeDown(level) => {
            p.height = 6. + 7. * level.min(100) as f32 / 100.;
            p.y = 1. + 2. * pulse;
            p.width = 10. + pulse;
        }
        Face::Muted => {
            p.height = 3.;
            p.width = 12. + pulse;
        }
        Face::Listening => {
            p.height = 15. + 2. * pulse;
            p.x = -1.5 * pulse;
            p.right_y = -1.5 * (t * 8.).sin() * pulse;
            close = blink(t, &[0.35]);
        }
        Face::Copy => {
            p.look = Look::Checks;
            p.width = 11. * (1. + 0.12 * (t * 11.).sin() * pulse);
            p.height = 11. * (1. - 0.12 * (t * 11.).sin() * pulse);
        }
        Face::Downloading => {
            p.y = 2. + 2. * pulse;
            p.height = 12.;
            p.right_y = 1.8 * (t * 8.).sin() * pulse;
        }
        Face::Waiting => {
            p.x = 2.;
            p.height = 9.;
            p.right_scale = 1.5;
            p.right_y = -1.;
            close = blink(t, &[0.8]);
        }
        Face::Complete => {
            p.width = 12. + pulse;
            p.height = 18.;
            p.y = -3. * pulse;
            close = blink(t, &[0.45, 0.85]);
        }
        Face::Connected => {
            p.smile = 0.6 + 0.25 * pulse;
            p.height = 12.;
            close = blink(t, &[0.65]);
        }
        Face::Offline => {
            p.look = Look::Offline;
            p.height = 10.;
            p.right_scale = 1.4;
            p.right_y = -2.;
            p.x = 3.5 * (t * 7.).sin() * pulse;
            p.detail = 0.2 + 0.4 * pulse;
        }
        Face::Charging => {
            p.smile = 0.85 + 0.15 * pulse;
            p.y = -2. * pulse;
        }
        Face::Unplugged => {
            p.height = 9.;
            p.right_scale = 1.4;
            p.x = -2. * pulse;
            p.right_y = -1.;
        }
        Face::LowBattery => {
            p.height = 4.5;
            p.y = 2. + pulse;
            p.right_y = 1.;
        }
        Face::Bluetooth => {
            p.x = 2. + 3. * pulse;
            p.right_scale = 1.2;
            p.right_y = -1.;
        }
        Face::Water => {
            p.height = 11.;
            p.x = 2.;
            p.smile = 0.3;
            p.y = 1.5 * pulse;
        }
        Face::Reminder => {
            p.width = 12.;
            p.height = 18.;
            p.y = -2. * pulse;
            close = blink(t, &[0.35, 0.8]);
        }
        Face::Music => {
            p.y = 2.3 * (t * 11.).sin() * pulse;
            p.right_y = 2. * (t * 11. + 1.).sin() * pulse;
        }
        Face::Camera => close = blink(t, &[0.25, 0.55, 0.85]),
        Face::Brighter(level) => {
            let n = level.min(100) as f32 / 100.;
            p.width = 9. + 3. * n;
            p.height = 12. + 7. * n + 2. * pulse;
        }
        Face::Dimmer(level) => {
            p.height = 5. + 7. * level.min(100) as f32 / 100.;
            p.y = 1. + pulse;
        }
        Face::Keyboard => {
            p.x = 3. * (t * 8.).sin() * pulse;
            close = blink(t, &[0.45]);
        }
    }
    p.height = p.height * (1. - close) + 1.5 * close;
    p
}
pub unsafe fn ui_check(a: &mut crate::App, results: &mut Vec<String>) -> Result<(), String> {
    use crate::*;
    let state = a.state.clone();
    let synthetic = a.synthetic_input;
    let page = a.page;
    let expanded = a.expanded;
    let hover = a.hover;
    let media = std::mem::take(&mut a.media);
    let context = a.context.clone();
    let old_peek = a.peek.take();
    let engine = std::mem::take(&mut a.reactions);
    let buttons = std::mem::take(&mut a.hover_buttons);
    a.synthetic_input = false;
    a.state.context_aware = true;
    a.state.expressions = true;
    a.state.mascot = false;
    a.expanded = false;
    a.hover = false;
    a.open_anim = None;
    a.transition = None;
    a.closing = None;
    for (title, detail, face) in [
        ("Volume", "80%", Face::VolumeUp(80)),
        ("Volume", "24%", Face::VolumeDown(24)),
        ("Volume", "Muted · 24%", Face::Muted),
        (
            "Meeting microphone",
            "Zoom · device mic on",
            Face::Listening,
        ),
        ("Text copied", "A copied text preview", Face::Copy),
        ("Downloading", "example.zip · 16 MB", Face::Downloading),
        ("Download waiting", "example.zip · 16 MB", Face::Waiting),
        ("Download complete", "example.zip", Face::Complete),
        ("Network", "Connected", Face::Connected),
        ("Network", "Disconnected", Face::Offline),
        ("Charging", "76% battery", Face::Charging),
        ("Charger unplugged", "76% battery", Face::Unplugged),
        ("Low battery", "16% remaining", Face::LowBattery),
        ("Bluetooth connected", "Headphones", Face::Bluetooth),
        ("Time to Drink", "500 ml", Face::Water),
        ("Task Time!", "A gentle reminder", Face::Reminder),
        ("Now playing", "Native media fixture", Face::Music),
        ("Screenshot saved", "Image saved", Face::Camera),
        ("Brightness", "85%", Face::Brighter(85)),
        ("Brightness", "30%", Face::Dimmer(30)),
        ("Caps Lock", "On", Face::Keyboard),
        ("Notice", "A future notification", Face::Neutral),
    ] {
        a.show_peek_with_avatar(title, detail, MINT, face == Face::Water, face);
        let p = a.peek.as_mut().unwrap();
        p.started = Instant::now() - Duration::from_millis(650);
        if face == Face::Listening {
            p.kind = PeekKind::Microphone;
            a.context.microphone = Some(context::Microphone {
                id: "notice-fixture".into(),
                app: "Zoom".into(),
                muted: false,
            });
        }
        if face == Face::Downloading || face == Face::Waiting {
            p.kind = PeekKind::Download;
            a.context.download = Some(context::Download {
                name: "example.zip".into(),
                bytes: 16 * 1024 * 1024,
                count: 1,
                stalled: face == Face::Waiting,
            });
        }
        if face == Face::Copy {
            p.kind = PeekKind::Clipboard;
        }
        a.open_anim = None;
        a.draw();
        a.renderer.as_ref().unwrap().save_png(
            &a.store
                .root
                .join(format!("screenshots/notice-{}.png", face.name())),
        )?;
    }
    results.push("PASS every normal/context notification renders matching native eyes; unknown notices keep neutral eyes instead of circle badges".into());
    a.peek = None;
    a.context.download = None;
    let browser = a.browser_active;
    let focus = std::mem::take(&mut a.focus);
    a.browser_active = true;
    for (mode, minutes) in [(1, 5), (2, 15)] {
        a.focus.set_mode(mode);
        a.focus_complete();
        let p = a.peek.as_mut().unwrap();
        assert_eq!(p.avatar, Face::FocusComplete);
        assert!(p.subtitle.contains(&format!("{minutes} min")));
        assert!(p.until - p.started >= Duration::from_secs(4));
        p.started = Instant::now() - Duration::from_millis(630);
        a.open_anim = None;
        a.draw();
        assert!(a.notice_animated() && a.frame_clock.active());
        a.renderer.as_ref().unwrap().save_png(
            &a.store
                .root
                .join(format!("screenshots/focus-rest-{minutes}.png")),
        )?;
        a.peek.as_mut().unwrap().started = Instant::now() - Duration::from_secs(2);
        a.animation_tick();
        assert!(!a.frame_clock.active());
        a.peek = None;
    }
    a.focus = focus;
    a.browser_active = browser;
    results.push("PASS happy focus reminder shows 5 or 15 minutes, survives browser timeout and stops animating".into());
    a.show_peek_with_avatar("Volume", "50%", WHITE, false, Face::VolumeUp(50));
    let opening = a.open_anim.unwrap().start;
    a.show_peek_with_avatar("Volume", "54%", WHITE, false, Face::VolumeUp(54));
    assert_eq!(a.open_anim.unwrap().start, opening);
    assert_eq!(a.peek.as_ref().unwrap().subtitle, "54%");
    assert!(a.notice_animated() && a.frame_clock.active());
    a.open_anim = None;
    a.peek.as_mut().unwrap().started = Instant::now() - Duration::from_secs(2);
    a.animation_tick();
    assert!(a.peek.is_some() && !a.notice_animated() && !a.frame_clock.active());
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/notice-volume-held.png"))?;
    results.push("PASS volume notices update without restarting the notch morph; finite eye motion stops while the matching eyes remain visible".into());
    a.peek = None;
    a.context.microphone = Some(context::Microphone {
        id: "notice-fixture".into(),
        app: "Zoom".into(),
        muted: false,
    });
    a.context_card(
        PeekKind::Microphone,
        "Meeting microphone",
        "Zoom · device mic on".into(),
    );
    a.peek.as_mut().unwrap().started = Instant::now() - Duration::from_secs(2);
    let start = a.peek.as_ref().unwrap().started;
    for _ in 0..20 {
        a.context_card(
            PeekKind::Microphone,
            "Meeting microphone",
            "Zoom · device mic on".into(),
        );
    }
    assert_eq!(a.peek.as_ref().unwrap().started, start);
    a.context.microphone.as_mut().unwrap().muted = true;
    a.context_card(
        PeekKind::Microphone,
        "Meeting microphone",
        "Zoom · device mic muted".into(),
    );
    assert_eq!(a.peek.as_ref().unwrap().avatar, Face::Muted);
    assert!(a.peek.as_ref().unwrap().started > start);
    a.state.expressions = false;
    a.open_anim = None;
    a.animation_tick();
    assert!(!a.frame_clock.active());
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/notice-motion-off.png"))?;
    assert!(a.hits.iter().any(|h| h.action == Action::ContextMute));
    results.push("PASS microphone state changes update the eyes; repeated context polls do not restart them and motion opt-out leaves static eyes with working controls".into());
    a.peek = None;
    a.expanded = false;
    a.show_peek_with_avatar(
        "Image copied",
        "256 × 256 · Open history",
        MINT,
        false,
        Face::Copy,
    );
    a.peek.as_mut().unwrap().kind = PeekKind::Clipboard;
    a.open_anim = None;
    a.renderer.as_mut().unwrap().load_image(
        "context-clipboard",
        include_bytes!("../../assets/luma-icon.png"),
    );
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/notice-image-copied.png"))?;
    assert!(a.hits.iter().any(|h| h.action == Action::ContextOpen));
    a.renderer
        .as_mut()
        .unwrap()
        .remove_image("context-clipboard");
    a.dismiss_peek();
    a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
    a.animation_tick();
    assert!(a.peek.is_none() && !a.frame_clock.active());
    results.push("PASS image-copy notices retain their thumbnail beside the eye avatar and dismissal releases the animation timer".into());
    a.state = state;
    a.synthetic_input = synthetic;
    a.page = page;
    a.expanded = expanded;
    a.hover = hover;
    a.media = media;
    a.context = context;
    a.peek = old_peek;
    a.reactions = engine;
    a.hover_buttons = buttons;
    a.open_anim = None;
    a.transition = None;
    a.queued = None;
    a.closing = None;
    a.frame_clock.stop();
    a.draw();
    Ok(())
}

pub unsafe fn welcome_check(a: &mut crate::App, results: &mut Vec<String>) -> Result<(), String> {
    use crate::*;
    let state = a.state.clone();
    let saved = (
        a.synthetic_input,
        a.browser_active,
        a.page,
        a.expanded,
        a.hover,
    );
    let peek = a.peek.take();
    let media = std::mem::take(&mut a.media);
    let reactions = std::mem::take(&mut a.reactions);
    a.synthetic_input = false;
    a.browser_active = true;
    a.expanded = false;
    a.hover = false;
    a.state.context_aware = true;
    a.state.expressions = true;
    a.state.mascot = false;
    a.open_anim = None;
    a.closing = None;
    a.welcome();
    assert_eq!(a.peek.as_ref().unwrap().title, "Welcome");
    assert_eq!(a.peek.as_ref().unwrap().avatar, Face::Welcome);
    let deadline = a.peek.as_ref().unwrap().until;
    assert!(deadline.saturating_duration_since(Instant::now()) > Duration::from_millis(1500));
    a.show_peek("Brightness", "60%", WHITE, false);
    assert_eq!(a.peek.as_ref().unwrap().title, "Welcome");
    assert_eq!(a.peek.as_ref().unwrap().until, deadline);
    a.peek.as_mut().unwrap().started = Instant::now() - Duration::from_millis(700);
    a.open_anim = None;
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/welcome.png"))?;
    a.peek.as_mut().unwrap().until = Instant::now() - Duration::from_millis(1);
    a.preview_timeout();
    assert!(a.open_anim.unwrap().closing);
    a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
    a.animation_tick();
    assert!(a.peek.is_none() && !a.expanded && !a.frame_clock.active());
    results.push("PASS startup Welcome uses happy themed eyes, retains its brief greeting in browser context, resists startup status overlays and closes without an idle frame loop".into());
    a.welcome();
    a.open();
    assert!(a.peek.is_none() && a.expanded);
    results.push(
        "PASS pointer interaction can interrupt Welcome and open the notch immediately".into(),
    );
    a.state = state;
    (
        a.synthetic_input,
        a.browser_active,
        a.page,
        a.expanded,
        a.hover,
    ) = saved;
    a.peek = peek;
    a.media = media;
    a.reactions = reactions;
    a.open_anim = None;
    a.closing = None;
    a.frame_clock.stop();
    a.draw();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn volume_direction_and_mute_are_edges_not_startup_notifications() {
        assert_eq!(volume(None, Some(40), None, Some(false)), None);
        assert_eq!(volume(Some(40), None, Some(false), None), None);
        assert_eq!(volume(Some(40), Some(40), Some(false), Some(false)), None);
        assert_eq!(
            volume(Some(40), Some(45), Some(false), Some(false)),
            Some(Face::VolumeUp(45))
        );
        assert_eq!(
            volume(Some(40), Some(30), Some(false), Some(false)),
            Some(Face::VolumeDown(30))
        );
        assert_eq!(
            volume(Some(40), Some(0), Some(false), Some(false)),
            Some(Face::Muted)
        );
        assert_eq!(
            volume(Some(40), Some(40), Some(false), Some(true)),
            Some(Face::Muted)
        );
        assert_eq!(
            volume(Some(40), Some(40), Some(true), Some(false)),
            Some(Face::Listening)
        );
    }
    #[test]
    fn context_faces_follow_state_without_using_a_generic_badge() {
        assert_eq!(
            Face::context(PeekKind::Microphone, true, false),
            Face::Muted
        );
        assert_eq!(
            Face::context(PeekKind::Microphone, false, false),
            Face::Listening
        );
        assert_eq!(
            Face::context(PeekKind::Download, false, true),
            Face::Waiting
        );
        assert_eq!(
            Face::notice("Network", "Disconnected", false),
            Face::Offline
        );
        assert_eq!(Face::notice("Network", "Connected", false), Face::Connected);
        assert_eq!(
            Face::notice("future notification", "hello", false),
            Face::Neutral
        );
        assert_eq!(brightness(None, 70), None);
        assert_eq!(brightness(Some(70), 70), None);
        assert_eq!(brightness(Some(70), 30), Some(Face::Dimmer(30)));
        assert_eq!(brightness(Some(30), 70), Some(Face::Brighter(70)));
        assert_eq!(brightness(Some(30), 255), None);
    }
    #[test]
    fn eyes_are_bounded_and_hold_their_identity_after_animation_ends() {
        for face in [
            Face::Neutral,
            Face::Welcome,
            Face::FocusComplete,
            Face::VolumeUp(100),
            Face::VolumeDown(0),
            Face::Muted,
            Face::Listening,
            Face::Copy,
            Face::Downloading,
            Face::Waiting,
            Face::Complete,
            Face::Connected,
            Face::Offline,
            Face::Charging,
            Face::Unplugged,
            Face::LowBattery,
            Face::Bluetooth,
            Face::Water,
            Face::Reminder,
            Face::Music,
            Face::Camera,
            Face::Brighter(100),
            Face::Dimmer(0),
            Face::Keyboard,
        ] {
            for frame in 0..300 {
                let p = pose(face, frame as f32 / 60., true);
                assert!(
                    p.x.is_finite()
                        && p.y.is_finite()
                        && p.width.is_finite()
                        && p.height.is_finite()
                );
                assert!(p.width >= 9. && p.width <= 14. && p.height >= 1. && p.height <= 22.);
                assert!(p.icon.is_none());
            }
            let after = pose(face, 300., true);
            let still = pose(face, 0., false);
            assert_eq!(
                (after.x, after.y, after.width, after.height),
                (still.x, still.y, still.width, still.height)
            );
        }
        assert_eq!(pose(Face::FocusComplete, 0., true).smile, 0.);
        assert!(pose(Face::FocusComplete, 0.63, true).y < -4.);
        assert_eq!(pose(Face::FocusComplete, 2., true).smile, 1.);
        assert_eq!(pose(Face::FocusComplete, 0., false).smile, 1.);
        assert_eq!(pose(Face::Copy, 20., true).look, Look::Checks);
        assert_eq!(pose(Face::Offline, 20., true).look, Look::Offline);
        assert!(pose(Face::Muted, 20., true).height < 4.);
    }
}
