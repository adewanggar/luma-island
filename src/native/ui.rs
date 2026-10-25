use crate::{graphics::*, *};
use chrono::{Datelike, Timelike};
pub const OPEN_HEIGHT: f32 = 164.0;
pub const MUSIC_SEEK_X: f32 = 110.0;
pub const MUSIC_SEEK_WIDTH: f32 = 266.0;
pub const SHELF_VISIBLE: usize = 4;
pub fn page_size(page: usize) -> (f32, f32) {
    if page == 10 {
        (widgets::WIDTH, widgets::HEIGHT)
    } else if page == 8 {
        (overview::WIDTH, overview::HEIGHT)
    } else if page == 9 {
        (mixer::WIDTH, mixer::HEIGHT)
    } else {
        (420.0, OPEN_HEIGHT)
    }
}
const EDGE: u32 = 0xff222b38;
unsafe fn expression(r: &Renderer, p: reactions::Pose, x: f32, y: f32, scale: f32, alpha: f32) {
    let alpha = alpha * p.opacity;
    let rgb = if p.look == reactions::Look::Night {
        0x00ffb454
    } else {
        0x00c7fff2
    };
    let color = ((alpha.clamp(0.0, 1.0) * 255.0) as u32) << 24 | rgb;
    for side in [-1.0_f32, 1.0] {
        let cx = x + (side * 13.0 + p.x) * scale;
        let cy = y + (p.y + if side > 0.0 { p.right_y } else { 0.0 }) * scale;
        if p.look == reactions::Look::Strain {
            let direction = if side < 0.0 { 1.0 } else { -1.0 };
            let points = [
                (cx - 5.0 * direction * scale, cy - 4.5 * scale),
                (cx + 5.0 * direction * scale, cy),
                (cx - 5.0 * direction * scale, cy + 4.5 * scale),
            ];
            for pair in points.windows(2) {
                r.line(
                    pair[0].0,
                    pair[0].1,
                    pair[1].0,
                    pair[1].1,
                    color,
                    2.7 * scale,
                );
            }
            for point in points {
                r.ellipse(
                    point.0 - 1.35 * scale,
                    point.1 - 1.35 * scale,
                    2.7 * scale,
                    2.7 * scale,
                    color,
                );
            }
        } else if p.look == reactions::Look::Checks {
            r.round_rect(
                cx - p.width * scale / 2.0,
                cy - p.height * scale / 2.0,
                p.width * scale,
                p.height * scale,
                2.2 * scale,
                color,
                None,
            );
            let (wx, hy) = (p.width / 11.0 * scale, p.height / 11.0 * scale);
            r.line(
                cx - 3.0 * wx,
                cy,
                cx - 0.8 * wx,
                cy + 2.2 * hy,
                0xff000000,
                1.5 * scale,
            );
            r.line(
                cx - 0.8 * wx,
                cy + 2.2 * hy,
                cx + 3.6 * wx,
                cy - 3.0 * hy,
                0xff000000,
                1.5 * scale,
            );
        } else if p.dizzy > 0.1 {
            let mut old = (cx, cy);
            for i in 1..=32 {
                let t = i as f32 / 32.0;
                let angle = t * std::f32::consts::TAU * 1.7;
                let point = (
                    cx + angle.cos() * t * 6.0 * scale,
                    cy + angle.sin() * t * 6.0 * scale,
                );
                r.line(old.0, old.1, point.0, point.1, color, 1.5 * scale);
                old = point;
            }
        } else if p.smile > 0.001 {
            let oval_color =
                (((alpha * (1.0 - p.smile)).clamp(0.0, 1.0) * 255.0) as u32) << 24 | 0x00c7fff2;
            let smile_color =
                (((alpha * p.smile).clamp(0.0, 1.0) * 255.0) as u32) << 24 | 0x00c7fff2;
            r.ellipse(
                cx - p.width * scale / 2.0,
                cy - p.height * scale / 2.0,
                p.width * scale,
                p.height * scale,
                oval_color,
            );
            let mut old = (cx - 6.0 * scale, cy + 2.0 * scale);
            for i in 1..=16 {
                let t = i as f32 / 16.0;
                let point = (
                    cx + (t * 12.0 - 6.0) * scale,
                    cy + (2.0 - (t * std::f32::consts::PI).sin() * 6.0 * p.smile) * scale,
                );
                r.line(old.0, old.1, point.0, point.1, smile_color, 2.4 * scale);
                old = point;
            }
        } else {
            r.ellipse(
                cx - p.width * scale / 2.0,
                cy - p.height * (if side > 0.0 { p.right_scale } else { 1.0 }) * scale / 2.0,
                p.width * scale,
                p.height * (if side > 0.0 { p.right_scale } else { 1.0 }) * scale,
                color,
            );
            if p.look == reactions::Look::Night {
                let mut old = (cx - 2.0 * scale, cy - 4.5 * scale);
                for i in 1..=12 {
                    let t = i as f32 / 12.0;
                    let next = (
                        cx + (-2.0 + 2.0 * (t * std::f32::consts::PI).sin()) * scale,
                        cy + (-4.5 + t * 9.0) * scale,
                    );
                    r.line(
                        old.0,
                        old.1,
                        next.0,
                        next.1,
                        ((alpha * 150.0) as u32) << 24 | 0xffffff,
                        0.7 * scale,
                    );
                    old = next;
                }
            }
        }
    }
    if p.look == reactions::Look::Strain {
        let x = x + 31.0 * scale;
        let y = y + (-9.0 + p.detail * 8.0) * scale;
        let c =
            (((std::f32::consts::PI * p.detail).sin().max(0.0) * alpha * 255.0) as u32) << 24 | rgb;
        r.triangle(
            [
                (x, y),
                (x - 2.0 * scale, y + 4.0 * scale),
                (x + 2.0 * scale, y + 4.0 * scale),
            ],
            c,
        );
        r.ellipse(
            x - 2.0 * scale,
            y + 2.5 * scale,
            4.0 * scale,
            4.0 * scale,
            c,
        );
    } else if p.look == reactions::Look::Offline {
        let c = (((1.0 - p.detail * 0.75) * alpha * 255.0) as u32) << 24 | rgb;
        let y = y - p.detail * 0.9 * scale;
        let points = [
            (-3.0, -5.0),
            (-2.7, -7.0),
            (-1.0, -8.0),
            (1.2, -8.0),
            (3.0, -6.6),
            (3.0, -4.7),
            (1.7, -3.1),
            (0.0, -2.0),
            (0.0, 0.0),
        ];
        for pair in points.windows(2) {
            r.line(
                x + pair[0].0 * scale,
                y + pair[0].1 * scale,
                x + pair[1].0 * scale,
                y + pair[1].1 * scale,
                c,
                1.2 * scale,
            );
        }
        r.ellipse(
            x - 0.8 * scale,
            y + 2.0 * scale,
            1.6 * scale,
            1.6 * scale,
            c,
        );
    }
    let Some(icon) = p.icon else {
        return;
    };
    if p.icon_alpha <= 0.01 {
        return;
    }
    let c = (((alpha * p.icon_alpha).clamp(0.0, 1.0) * 255.0) as u32) << 24 | 0x00c7fff2;
    let (ix, iy) = (x + 39.0 * scale, y + 2.0 * scale);
    let line = |ax: f32, ay: f32, bx: f32, by: f32| {
        r.line(
            ix + ax * scale,
            iy + ay * scale,
            ix + bx * scale,
            iy + by * scale,
            c,
            1.4 * scale,
        )
    };
    match icon {
        reactions::Mood::Happy => {
            line(1.0, -7.0, -4.0, 0.0);
            line(-4.0, 0.0, 3.0, 0.0);
            line(3.0, 0.0, -1.0, 7.0);
        }
        reactions::Mood::Bluetooth => {
            line(0.0, -7.0, 0.0, 7.0);
            line(0.0, -7.0, 5.0, -3.0);
            line(5.0, -3.0, -4.0, 4.0);
            line(-4.0, -4.0, 5.0, 3.0);
            line(5.0, 3.0, 0.0, 7.0);
        }
        reactions::Mood::Silent => {
            line(-5.0, -2.0, -2.0, -2.0);
            line(-2.0, -2.0, 1.0, -5.0);
            line(1.0, -5.0, 1.0, 5.0);
            line(1.0, 5.0, -2.0, 2.0);
            line(-2.0, 2.0, -5.0, 2.0);
            line(-5.0, 2.0, -5.0, -2.0);
            line(4.0, -2.0, 8.0, 2.0);
            line(4.0, 2.0, 8.0, -2.0);
        }
        reactions::Mood::Blink => {
            r.round_rect(
                ix - 6.0 * scale,
                iy - 4.0 * scale,
                12.0 * scale,
                9.0 * scale,
                2.0 * scale,
                0,
                Some(c),
            );
            r.ring(ix, iy, 2.5 * scale, 1.0, c, 1.1 * scale, false);
        }
        _ => {
            line(-4.0, 0.0, -1.0, 3.0);
            line(-1.0, 3.0, 5.0, -4.0);
        }
    }
}
// Native counterpart of assets/luma-theme-eyes.svg; shares idle mascot motion.
unsafe fn appearance_panel(a: &mut App, r: &mut Renderer, alpha: f32, interactive: bool) {
    let s = a.settings.as_ref().unwrap();
    let accent = theme::normalize(s.draft.accent_color);
    let focus = s.focus;
    let hex = s.hex.clone();
    let pose = eyes::pose(0.6 + s.preview_start.elapsed().as_secs_f32() % 5.8);
    let tint = |c: u32| ((alpha * (c >> 24) as f32) as u32) << 24 | (c & 0xffffff);
    r.theme_enabled = false;
    r.line(252.0, 105.0, 252.0, 222.0, tint(0xff24252a), 1.0);
    r.centered_text(
        "Make it yours.",
        136.0,
        109.0,
        214.0,
        12.0,
        true,
        tint(WHITE),
    );
    let height = pose.height * 2.5;
    for side in [-1.0, 1.0] {
        r.ellipse(
            136.0 + side * 30.0 + pose.x * 2.2 - 12.5,
            164.0 - height / 2.0,
            25.0,
            height,
            tint(accent),
        );
    }
    r.centered_text(
        "Looks around. Blinks. Feels like Luma.",
        136.0,
        205.0,
        220.0,
        9.0,
        false,
        tint(DIM),
    );
    r.text("Accent color", 279.0, 105.0, 138.0, 11.0, true, tint(WHITE));
    r.text(
        theme::name(accent),
        462.0,
        105.0,
        105.0,
        10.0,
        false,
        tint(DIM),
    );
    for (i, (name, color)) in theme::PRESETS.iter().enumerate() {
        let x = 298.0 + (i % 4) as f32 * 72.0;
        let y = 138.0 + (i / 4) as f32 * 36.0;
        let action = Action::SettingsColor(i);
        let size = 20.0 * a.button_zoom(action);
        r.ellipse(x - size / 2.0, y - size / 2.0, size, size, tint(*color));
        if accent == *color || focus == i {
            r.ring(
                x,
                y,
                13.5,
                1.0,
                tint(if accent == *color { WHITE } else { DIM }),
                1.0,
                false,
            );
        }
        r.centered_text(name, x, y + 12.0, 65.0, 8.5, false, tint(DIM));
        if interactive {
            a.hits.push(Hit {
                x: r.ox + x - 29.0,
                y: y - 14.0,
                w: 58.0,
                h: 34.0,
                action,
            });
        }
    }
    r.text("Custom HEX", 279.0, 207.0, 90.0, 10.0, false, tint(DIM));
    r.round_rect(
        369.0,
        201.0,
        200.0,
        27.0,
        7.0,
        0,
        Some(tint(if focus == theme::PRESETS.len() {
            accent
        } else {
            0xff38383f
        })),
    );
    r.text("#", 380.0, 206.0, 15.0, 11.0, false, tint(DIM));
    if focus == theme::PRESETS.len() {
        let range = hex.range();
        let before: String = hex.chars[..range.start].iter().collect();
        let selected = hex.selected();
        let x = 395.0 + r.text_width(&before, 11.0, false);
        let w = r.text_width(&selected, 11.0, false);
        if w > 0.0 {
            r.rect(x, 205.0, w, 18.0, tint(0xff34343e));
        }
        let before: String = hex.chars[..hex.cursor].iter().collect();
        let x = 395.0 + r.text_width(&before, 11.0, false);
        r.rect(x, 207.0, 1.0, 13.0, tint(accent));
    }
    r.text(&hex.text(), 395.0, 206.0, 156.0, 11.0, false, tint(WHITE));
    if interactive {
        a.hits.push(Hit {
            x: r.ox + 369.0,
            y: 201.0,
            w: 200.0,
            h: 27.0,
            action: Action::SettingsHex,
        });
    }
    r.theme_enabled = true;
}
unsafe fn settings_panel(a: &mut App, r: &mut Renderer, width: f32) {
    let s = a.settings.as_ref().unwrap();
    let tab = s.tab;
    let focus = s.focus;
    let count = s.count();
    let values: Vec<_> = (0..count.min(if tab == 4 {
        0
    } else if tab == 3 {
        1
    } else {
        PAGE_COUNT + 1
    }))
        .map(|i| s.value(i))
        .collect();
    let retention = settings::retention_label(s.retention);
    let status = s.status.clone();
    let context_on = s.draft.context_aware;
    let clipboard_on = s.draft.pages[5];
    let closing = s.closing;
    // Fade the content inside the same continuously morphing notch surface.
    let alpha = a
        .open_anim
        .map(|m| {
            let t = (m.start.elapsed().as_secs_f32() / m.duration.as_secs_f32()).clamp(0.0, 1.0);
            if m.closing {
                1.0 - easing((t * 1.6).min(1.0))
            } else {
                easing(((t - 0.15) / 0.7).clamp(0.0, 1.0))
            }
        })
        .unwrap_or(1.0);
    let tint = |c: u32| ((alpha * (c >> 24) as f32) as u32) << 24 | (c & 0xffffff);
    let interactive = alpha > 0.9 && !closing;
    let left = r.ox;
    r.ox += (width - settings::WIDTH) / 2.0;
    r.text("Settings", 24.0, 9.0, 140.0, 17.0, true, tint(WHITE));
    for (i, label) in settings::TABS.iter().enumerate() {
        let x = 24.0 + i as f32 * 110.4;
        r.centered_text(
            label,
            x + 55.2,
            48.0,
            110.4,
            12.0,
            tab == i,
            tint(if tab == i { WHITE } else { DIM }),
        );
        if tab == i {
            r.round_rect(x + 29.2, 71.0, 52.0, 2.0, 1.0, tint(MINT), None);
        }
        if interactive {
            a.hits.push(Hit {
                x: r.ox + x,
                y: 43.0,
                w: 110.4,
                h: 32.0,
                action: Action::SettingsTab(i),
            });
        }
    }
    let hint = match tab {
        0 => "Make Luma feel at home on your desktop.",
        1 => "Choose what appears in your notch. Your data stays saved.",
        2 => "Let Luma respond to what you are doing.",
        4 => "A little more you. Pick an accent, or enter your own.",
        _ => {
            if clipboard_on {
                "Your clipboard, ready when you need it."
            } else {
                "Clipboard is disabled in Features. Enable it to collect history."
            }
        }
    };
    r.text(hint, 25.0, 80.0, 550.0, 10.0, false, tint(DIM));
    for (i, on) in values.into_iter().enumerate() {
        let (col, row) = if tab == 2 {
            if i == 0 {
                (0, 0)
            } else {
                ((i - 1) / 2, 1 + (i - 1) % 2)
            }
        } else {
            let rows = if tab == 1 { 6 } else { 4 };
            (i / rows, i % rows)
        };
        let x = 25.0 + col as f32 * 288.0;
        let y = 104.0 + row as f32 * if tab == 1 { 22.0 } else { 32.0 };
        let action = Action::SettingsToggle(i);
        let zoom = a.button_zoom(action);
        let muted = (tab == 2 && i > 0 && !context_on) || (tab == 3 && !clipboard_on);
        r.text(
            settings::LABELS[tab][i],
            x,
            y + 1.0,
            228.0,
            11.0,
            false,
            tint(if muted { DIM } else { WHITE }),
        );
        let sw = 28.0 * zoom;
        let sx = x + 237.0 - (sw - 28.0) / 2.0;
        r.round_rect(
            sx,
            y + 2.0,
            sw,
            16.0,
            8.0,
            tint(if on { 0xff357e6b } else { 0xff303239 }),
            None,
        );
        r.ellipse(
            sx + if on { sw - 13.0 } else { 3.0 },
            y + 5.0,
            10.0,
            10.0,
            tint(if on { 0xffc7fff2 } else { 0xffb2b2bc }),
        );
        if focus == i {
            r.round_rect(
                x - 6.0,
                y - 3.0,
                277.0,
                if tab == 1 { 21.0 } else { 27.0 },
                6.0,
                0,
                Some(tint(MINT)),
            );
        }
        if interactive {
            a.hits.push(Hit {
                x: r.ox + x - 4.0,
                y: y - 4.0,
                w: 275.0,
                h: if tab == 1 { 20.0 } else { 28.0 },
                action,
            });
        }
    }
    if tab == 3 {
        r.text(
            "Automatically clear after",
            25.0,
            140.0,
            210.0,
            11.0,
            false,
            tint(WHITE),
        );
        if interactive {
            button(
                a,
                r,
                retention,
                262.0,
                135.0,
                110.0,
                26.0,
                0xff24252a,
                Action::SettingsRetention,
            );
        } else {
            r.text(retention, 280.0, 140.0, 110.0, 11.0, false, tint(WHITE));
        }
        if focus == 1 {
            r.round_rect(258.0, 132.0, 118.0, 32.0, 8.0, 0, Some(tint(MINT)));
        }
        r.text(
            "Pinned items are kept when history expires.",
            25.0,
            177.0,
            540.0,
            11.0,
            false,
            tint(DIM),
        );
    }
    if tab == 4 {
        appearance_panel(a, r, alpha, interactive);
    }
    r.line(24.0, 237.0, 576.0, 237.0, tint(0xff24252a), 1.0);
    r.text(
        if status.is_empty() {
            "← → tabs   ·   Tab / Space controls   ·   Esc close"
        } else {
            &status
        },
        25.0,
        251.0,
        375.0,
        10.0,
        false,
        tint(if status == "Settings saved" {
            MINT
        } else {
            DIM
        }),
    );
    if interactive {
        button(
            a,
            r,
            "Close",
            408.0,
            246.0,
            72.0,
            27.0,
            0,
            Action::SettingsClose,
        );
        button(
            a,
            r,
            "Save",
            488.0,
            246.0,
            88.0,
            27.0,
            0xff245c4b,
            Action::SettingsSave,
        );
    }
    if focus >= count && focus < count + 2 {
        r.round_rect(
            if focus == count { 406.0 } else { 486.0 },
            244.0,
            if focus == count { 76.0 } else { 92.0 },
            31.0,
            14.0,
            0,
            Some(tint(MINT)),
        );
    }
    r.ox = left;
}
pub unsafe fn draw(a: &mut App, r: &mut Renderer) {
    r.clear();
    r.theme_enabled = true;
    r.accent = theme::normalize(
        a.settings
            .as_ref()
            .filter(|s| !s.closing)
            .map(|s| s.draft.accent_color)
            .unwrap_or(a.state.accent_color),
    );
    a.hits.clear();
    let mut w = if a.settings.is_some() {
        settings::WIDTH
    } else if a.launcher.is_some() {
        launcher::WIDTH
    } else if a.expanded {
        if a.lyrics {
            520.0
        } else {
            page_size(a.page).0
        }
    } else if a.peek.is_some() {
        360.0
    } else if a.compact() {
        112.0
    } else {
        150.0
    };
    let mut h = if a.settings.is_some() {
        settings::HEIGHT
    } else if a.launcher.is_some() {
        launcher::HEIGHT
    } else if a.expanded {
        if a.lyrics {
            OPEN_HEIGHT
        } else {
            page_size(a.page).1
        }
    } else if a.peek.is_some() {
        60.0
    } else if a.compact() {
        5.0
    } else {
        30.0
    };
    if let Some(motion) = a.open_anim {
        (w, h) = motion.size();
    }
    if a.session_locked {
        w = 150.0;
        h = 30.0;
    }
    a.window_width = w;
    a.window_height = h;
    let left = (640.0 - w) / 2.0;
    r.notch(
        left,
        w,
        h,
        h.min(28.0) / 2.0 + ((h - 60.0) / 104.0).clamp(0.0, 1.0) * 18.0,
    );
    let clip = r.save();
    r.clip(left, 0.0, w, h);
    r.ox = left;
    if a.session_locked {
        if a.reactions_enabled() {
            expression(
                r,
                reactions::pose(reactions::Mood::Sleep, 1.2),
                75.0,
                15.0,
                1.0,
                1.0,
            );
        }
        r.restore(clip);
        return;
    }
    if a.settings.is_some() {
        settings_panel(a, r, w);
        shared_header(a, r, w);
        r.restore(clip);
        return;
    }
    if a.launcher.is_some() {
        launcher_panel(a, r, w, h);
        r.restore(clip);
        return;
    }
    if let Some(p) = a.peek.as_ref().filter(|p| p.kind != PeekKind::Normal) {
        let kind = p.kind;
        let title = p.title.clone();
        let subtitle = p.subtitle.clone();
        let visibility = a
            .open_anim
            .map(|m| {
                let t =
                    (m.start.elapsed().as_secs_f32() / m.duration.as_secs_f32()).clamp(0.0, 1.0);
                if m.closing {
                    1.0 - easing((t * 1.5).min(1.0))
                } else {
                    easing(((t - 0.15) / 0.65).clamp(0.0, 1.0))
                }
            })
            .unwrap_or(1.0);
        let tint =
            |color: u32| ((visibility * (color >> 24) as f32) as u32) << 24 | (color & 0xffffff);
        r.ox = left + (w - 360.0) / 2.0;
        r.oy = -5.0 * (1.0 - visibility);
        if let Some(pose) = a.reactions.pose().filter(|_| a.reaction_visible()) {
            expression(r, pose, 32.0, 28.0, 0.63, visibility);
        } else if kind == PeekKind::Clipboard && title == "Image copied" && visibility > 0.7 {
            r.image("context-clipboard", 16.0, 11.0, 38.0, 38.0, 8.0);
        } else {
            r.ring(35.0, 30.0, 20.0, 1.0, tint(MINT), 1.5, false);
            r.centered_text(
                match kind {
                    PeekKind::Clipboard => "↳",
                    PeekKind::Microphone => "MIC",
                    _ => "↓",
                },
                35.0,
                19.0,
                38.0,
                if kind == PeekKind::Microphone {
                    9.0
                } else {
                    20.0
                },
                true,
                tint(MINT),
            );
        }
        let width = if kind == PeekKind::Microphone {
            183.0
        } else {
            270.0
        };
        r.text(&title, 65.0, 10.0, width, 14.0, true, tint(WHITE));
        r.text(&subtitle, 65.0, 31.0, width, 11.0, false, tint(DIM));
        if kind == PeekKind::Download {
            r.round_rect(65.0, 52.0, 270.0, 2.0, 1.0, tint(0xff26332f), None);
            let paused = a.context.download.as_ref().is_some_and(|d| d.stalled);
            let phase = if paused {
                0.5
            } else {
                (a.context_started.elapsed().as_secs_f32() * 0.55).fract()
            };
            r.round_rect(65.0 + phase * 210.0, 52.0, 60.0, 2.0, 1.0, tint(MINT), None);
        }
        if visibility > 0.9 {
            a.hits.push(Hit {
                x: r.ox,
                y: 0.0,
                w: 360.0,
                h: 60.0,
                action: Action::ContextOpen,
            });
            if kind == PeekKind::Microphone {
                let muted = a.context.microphone.as_ref().is_some_and(|mic| mic.muted);
                button(
                    a,
                    r,
                    if muted { "Unmute" } else { "Mute" },
                    260.0,
                    15.0,
                    82.0,
                    30.0,
                    if muted { 0xff613337 } else { 0xff183e34 },
                    Action::ContextMute,
                );
            }
        }
        r.oy = 0.0;
        r.restore(clip);
        return;
    }
    if let Some(p) = &a.peek {
        let visibility = a
            .open_anim
            .map(|m| {
                let t =
                    (m.start.elapsed().as_secs_f32() / m.duration.as_secs_f32()).clamp(0.0, 1.0);
                if m.closing {
                    1.0 - easing((t * 1.5).min(1.0))
                } else {
                    easing(((t - 0.15) / 0.65).clamp(0.0, 1.0))
                }
            })
            .unwrap_or(1.0);
        let tint =
            |color: u32| ((visibility * ((color >> 24) as f32)) as u32) << 24 | (color & 0xffffff);
        // Keep notification contents centered while its container changes width.
        r.ox = left + (w - 360.0) / 2.0;
        r.oy = -5.0 * (1.0 - visibility);
        if let Some(pose) = a.reactions.pose().filter(|_| a.reaction_visible()) {
            expression(r, pose, 32.0, 28.0, 0.63, visibility);
        } else {
            r.ring(35.0, 30.0, 22.0, 1.0, tint(p.color), 2.0, false);
            r.text(
                if p.water { "♦" } else { "●" },
                24.0,
                13.0,
                30.0,
                25.0,
                true,
                tint(p.color),
            );
        }
        r.text(
            &p.title,
            65.0,
            10.0,
            if p.water { 130.0 } else { 270.0 },
            14.0,
            true,
            tint(WHITE),
        );
        r.text(
            &p.subtitle,
            65.0,
            32.0,
            if p.water { 130.0 } else { 270.0 },
            11.0,
            false,
            tint(DIM),
        );
        if p.water && visibility > 0.9 {
            button(
                a,
                r,
                "Snooze",
                205.0,
                15.0,
                62.0,
                30.0,
                0xff24242a,
                Action::Snooze,
            );
            button(
                a,
                r,
                "Drank",
                273.0,
                15.0,
                66.0,
                30.0,
                0xff10546b,
                Action::Drink,
            );
        }
        r.oy = 0.0;
        r.restore(clip);
        return;
    }
    if !a.expanded || a.open_anim.is_some_and(|m| m.closing && w < 200.0) {
        if let Some(pose) = a.reactions.pose().filter(|_| a.reaction_visible()) {
            r.oy = -30.0 * pose.roll;
            shared_header(a, r, w);
            r.oy = 30.0 * (1.0 - pose.roll);
            expression(r, pose, w / 2.0, h / 2.0, 1.0, 1.0);
            r.oy = 0.0;
            r.restore(clip);
            return;
        }
        let eyes = if a.eyes_eligible() {
            a.eyes.pose()
        } else {
            None
        };
        // Clock/status and eyes are adjacent rows rolling through the same clipped notch.
        r.oy = eyes.as_ref().map(|p| p.clock_y).unwrap_or(0.0);
        if !a.compact() && !a.capture.recording() {
            if let Some(mic) = a
                .context
                .microphone
                .as_ref()
                .filter(|_| a.state.context_feature(1))
            {
                r.ellipse(w - 23.0, 12.0, 6.0, 6.0, if mic.muted { RED } else { MINT });
            }
        }
        shared_header(a, r, w);
        if let Some(pose) = eyes {
            r.oy = pose.eyes_y;
            for offset in [-14.0, 14.0] {
                r.ellipse(
                    w / 2.0 + offset + pose.x - 5.0,
                    h / 2.0 - pose.height / 2.0,
                    10.0,
                    pose.height,
                    0xffc7fff2,
                );
            }
        }
        r.oy = 0.0;
        r.restore(clip);
        return;
    }
    if a.lyrics {
        lyrics(a, r);
        shared_header(a, r, w);
        r.restore(clip);
        return;
    }
    header(a, r);
    let pages = a.state.active_pages();
    if pages.is_empty() {
        r.centered_text(
            "Make room for what you use",
            210.0,
            61.0,
            340.0,
            15.0,
            true,
            WHITE,
        );
        r.centered_text(
            "Enable your features in Settings",
            210.0,
            88.0,
            340.0,
            11.0,
            false,
            DIM,
        );
    }
    let page_clip = r.save();
    r.clip(
        left,
        32.0,
        w,
        if a.water_editor.is_some() {
            132.0
        } else {
            h - 44.0
        },
    );
    if pages.is_empty() {
    } else if let Some(t) = &a.transition {
        let progress = easing(t.start.elapsed().as_secs_f32() / 0.34);
        let from = t.from;
        let direction = t.direction;
        page(a, r, from, -direction * w.max(420.0) * progress, false);
        page(
            a,
            r,
            a.page,
            direction * w.max(420.0) * (1.0 - progress),
            true,
        );
    } else {
        page(a, r, a.page, 0.0, true);
    }
    r.restore(page_clip);
    r.ox = left;
    if a.water_editor.is_some() || a.overview.editing() || a.widgets.editing() {
        shared_header(a, r, w);
        r.restore(clip);
        return;
    }
    if pages.len() > 1 {
        button(
            a,
            r,
            "",
            14.0,
            66.0,
            16.0,
            16.0,
            0xff30343e,
            Action::Page(-1),
        );
        let zoom = a.button_zoom(Action::Page(-1));
        r.line(
            22.0 + 2.0 * zoom,
            74.0 - 4.0 * zoom,
            22.0 - 2.0 * zoom,
            74.0,
            WHITE,
            1.5 * zoom,
        );
        r.line(
            22.0 - 2.0 * zoom,
            74.0,
            22.0 + 2.0 * zoom,
            74.0 + 4.0 * zoom,
            WHITE,
            1.5 * zoom,
        );
        button(
            a,
            r,
            "",
            w - 33.0,
            66.0,
            16.0,
            16.0,
            0xff30343e,
            Action::Page(1),
        );
        let zoom = a.button_zoom(Action::Page(1));
        r.line(
            w - 25.0 - 2.0 * zoom,
            74.0 - 4.0 * zoom,
            w - 25.0 + 2.0 * zoom,
            74.0,
            WHITE,
            1.5 * zoom,
        );
        r.line(
            w - 25.0 + 2.0 * zoom,
            74.0,
            w - 25.0 - 2.0 * zoom,
            74.0 + 4.0 * zoom,
            WHITE,
            1.5 * zoom,
        );
    }
    let total = 15.0 + pages.len().saturating_sub(1) as f32 * 8.5;
    let mut x = (w - total) / 2.0;
    for i in pages {
        let width = if a.page == i { 15.0 } else { 4.0 };
        r.round_rect(
            x,
            h - 9.0,
            width,
            3.5,
            1.75,
            if a.page == i { MINT } else { 0xff686874 },
            None,
        );
        a.hits.push(Hit {
            x: left + x - 2.0,
            y: h - 14.0,
            w: width + 4.0,
            h: 12.0,
            action: Action::Dot(i),
        });
        x += width + 4.5;
    }
    button(
        a,
        r,
        "",
        w - 70.0,
        h - 30.0,
        44.0,
        28.0,
        0,
        Action::Settings,
    );
    let settings_zoom = a.button_zoom(Action::Settings);
    r.centered_text(
        "⚙",
        w - 48.0,
        h - 16.0 - 12.0 * settings_zoom,
        40.0 * settings_zoom,
        20.0 * settings_zoom,
        false,
        WHITE,
    );
    shared_header(a, r, w);
    r.restore(clip);
    r.ox = 0.0;
}
unsafe fn system_page(a: &mut App, r: &mut Renderer) {
    let data = &a.monitor;
    for (col, label, value, color) in [
        (0, "CPU", data.cpu, MINT),
        (1, "GPU", data.gpu, BLUE),
        (2, "RAM", data.ram_percent, 0xffbaa9ff),
    ] {
        let x = 36.0 + col as f32 * 118.0;
        r.text(label, x, 36.0, 110.0, 9.0, true, DIM);
        r.text(
            &system_monitor::percent(value),
            x,
            49.0,
            110.0,
            22.0,
            true,
            WHITE,
        );
        r.line(x, 107.0, x + 108.0, 107.0, 0xff252b34, 1.0);
        let mut previous = None;
        let count = data.history.len();
        for (i, sample) in data.history.iter().enumerate() {
            let value = match col {
                0 => sample.cpu,
                1 => sample.gpu,
                _ => sample.ram,
            };
            if let Some(value) = value {
                let px = x + 108.0 * (system_monitor::HISTORY.saturating_sub(count) + i) as f32
                    / (system_monitor::HISTORY - 1) as f32;
                let py = 106.0 - value.clamp(0.0, 100.0) * 0.29;
                if let Some((last_x, last_y)) = previous {
                    r.line(last_x, last_y, px, py, color, 1.4);
                }
                previous = Some((px, py));
            } else {
                previous = None;
            }
        }
    }
    r.text(
        &format!("↑ {}", system_monitor::rate(data.upload_bps)),
        36.0,
        116.0,
        158.0,
        10.0,
        false,
        MINT,
    );
    r.text(
        &format!("↓ {}", system_monitor::rate(data.download_bps)),
        194.0,
        116.0,
        184.0,
        10.0,
        false,
        BLUE,
    );
    let temp = data
        .temperature_c
        .map(|t| format!("{t:.0}°C · {}", data.temperature_label))
        .unwrap_or_else(|| "Temperature — · Sensor unavailable".into());
    r.text(&temp, 36.0, 134.0, 300.0, 8.5, false, DIM);
    if data.gpu.is_none() {
        r.text(&data.gpu_status, 154.0, 76.0, 110.0, 7.5, false, DIM);
    }
}
pub(crate) unsafe fn button(
    a: &mut App,
    r: &mut Renderer,
    text: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: u32,
    action: Action,
) {
    let zoom = a.button_zoom(action);
    let (draw_x, draw_y, draw_w, draw_h) = (
        x - w * (zoom - 1.0) / 2.0,
        y - h * (zoom - 1.0) / 2.0,
        w * zoom,
        h * zoom,
    );
    r.round_rect(draw_x, draw_y, draw_w, draw_h, draw_h / 2.0, color, None);
    if !text.is_empty() {
        r.centered_text(
            text,
            x + w / 2.0,
            y + (h - 17.0 * zoom) / 2.0,
            draw_w - 8.0,
            11.0 * zoom,
            false,
            WHITE,
        );
    }
    a.hits.push(Hit {
        x: r.ox + x,
        y: r.oy + y,
        w,
        h,
        action,
    });
}
unsafe fn header(a: &App, r: &mut Renderer) {
    let pose = motion::header_pose(a.window_width, a.compact(), a.lyrics);
    let clip = r.save();
    r.clip(
        r.ox + 14.0,
        5.0,
        (pose.battery_x - 9.0 - r.ox - 14.0).clamp(0.0, 124.0),
        25.0,
    );
    r.text("Luma", 18.0, 7.0, 70.0, 13.0, true, WHITE);
    r.centered_text(
        if !a.state.pages.iter().any(|on| *on) {
            "Home"
        } else {
            [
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
                "Widgets",
            ][a.page]
        },
        110.0,
        11.0,
        54.0,
        8.5,
        false,
        MINT,
    );
    r.restore(clip);
}

unsafe fn shared_header(a: &App, r: &mut Renderer, width: f32) {
    if a.compact() && width < 125.0 {
        return;
    }
    let old = r.ox;
    r.ox = 0.0;
    let pose = motion::header_pose(width, a.compact(), a.lyrics);
    let level = if a.last_power.1 <= 100 {
        a.last_power.1 as f32 / 100.0
    } else {
        1.0
    };
    r.ring(pose.battery_x, pose.y, pose.radius, level, MINT, 1.8, false);
    if a.last_power.0 == 1 {
        r.text(
            "ϟ",
            pose.battery_x - 4.1,
            pose.y - 8.4,
            11.0,
            11.0 + pose.progress.max(0.0),
            true,
            WHITE,
        );
    } else {
        r.round_rect(
            pose.battery_x - 2.7,
            pose.y - 3.5,
            5.4,
            7.0,
            1.0,
            0,
            Some(WHITE),
        );
        r.rect(pose.battery_x - 1.0, pose.y - 5.0, 2.0, 1.5, WHITE);
        if level > 0.0 {
            r.rect(
                pose.battery_x - 1.5,
                pose.y + 2.5 - 4.5 * level,
                3.0,
                4.5 * level,
                MINT,
            );
        }
    }
    let now = Local::now();
    let clock = now.format("%H:%M").to_string();
    let clock_width = r.text_width(&clock, pose.font, true);
    if !a.expanded && a.state.pages[8] && !a.capture.recording() && pose.progress < 0.03 {
        if let Some(forecast) = a.overview.weather.forecast.as_ref() {
            let x = pose.clock_center_x - clock_width / 2.0 - 18.0;
            if x > pose.battery_x + 10.0 {
                overview::weather_icon(
                    r,
                    forecast.icon(),
                    forecast.is_day,
                    x,
                    7.0,
                    13.0,
                    if forecast.stale() { DIM } else { MINT },
                );
            }
        }
    }
    if pose.progress > 0.03 {
        let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let months = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let date = format!(
            "{} {:02} {}",
            days[now.weekday().num_days_from_monday() as usize],
            now.day(),
            months[now.month0() as usize]
        );
        let alpha = (pose.progress.clamp(0.0, 1.0) * 255.0) as u32;
        let date_clip = r.save();
        r.clip(
            pose.battery_x + 17.0,
            pose.y - 10.0,
            (pose.clock_center_x - clock_width / 2.0 - pose.battery_x - 25.0).max(0.0),
            23.0,
        );
        r.text(
            &date,
            pose.battery_x + 17.0,
            pose.y - 9.0,
            100.0,
            11.0,
            false,
            (alpha << 24) | 0xffffff,
        );
        r.restore(date_clip);
    }
    r.centered_text(
        &clock,
        pose.clock_center_x,
        pose.y - pose.font * 0.76,
        76.0,
        pose.font,
        true,
        WHITE,
    );
    if a.capture.recording() {
        let right = if pose.progress > 0.8 {
            (640.0 - width) / 2.0 + 353.0
        } else {
            349.0
        };
        r.ellipse(right, 12.0, 5.0, 5.0, RED);
        r.text(
            &format_time(a.capture.seconds()),
            right + 8.0,
            8.0,
            49.0,
            8.5,
            true,
            WHITE,
        );
    } else if a.media.playing {
        let closed = !a.expanded || a.open_anim.is_some_and(|m| m.closing && width < 200.0);
        let mic_badge = closed && a.state.context_feature(1) && a.context.microphone.is_some();
        if !mic_badge {
            if let Some(x) = motion::visualizer_x(width, pose.clock_center_x, clock_width) {
                music_bars(a, r, x, pose.y, 1.8, 3.2);
            }
        }
    }
    r.ox = old;
}
unsafe fn music_bars(a: &App, r: &Renderer, x: f32, center_y: f32, width: f32, spacing: f32) {
    for (i, height) in visualizer::heights(a.visualizer_started.elapsed().as_secs_f64())
        .into_iter()
        .enumerate()
    {
        r.round_rect(
            x + i as f32 * spacing,
            center_y - height / 2.0,
            width,
            height,
            width / 2.0,
            MINT,
            None,
        );
    }
}
unsafe fn page(a: &mut App, r: &mut Renderer, p: usize, offset: f32, interactive: bool) {
    let hits = a.hits.len();
    let base = r.ox;
    r.ox = base + offset + (a.window_width - page_size(p).0) / 2.0;
    match p {
        0 => music(a, r),
        1 => focus(a, r),
        2 => water(a, r),
        3 => shelf(a, r),
        4 => todo(a, r),
        5 => clipboard_page(a, r),
        6 => capture_page(a, r),
        7 => system_page(a, r),
        8 => overview::draw(a, r),
        9 => mixer::draw(a, r),
        10 => widgets::draw(a, r),
        _ => {}
    }
    if !interactive {
        a.hits.truncate(hits);
    }
    r.ox = base;
}
unsafe fn artwork(a: &App, r: &Renderer, x: f32, y: f32, size: f32) {
    r.image(
        if a.current_art != 0 {
            "album"
        } else {
            "artwork"
        },
        x,
        y,
        size,
        size,
        10.0,
    );
}
unsafe fn music(a: &mut App, r: &mut Renderer) {
    artwork(a, r, 36.0, 41.0, 58.0);
    r.text(&a.media.title, 110.0, 39.0, 268.0, 15.0, true, WHITE);
    r.text(&a.media.artist, 110.0, 63.0, 268.0, 10.5, false, DIM);
    let position = a.media.position();
    let f = if a.media.duration > 0 {
        position as f32 / a.media.duration as f32
    } else {
        0.0
    };
    r.round_rect(
        MUSIC_SEEK_X,
        90.0,
        MUSIC_SEEK_WIDTH,
        3.5,
        1.75,
        0xff292d35,
        None,
    );
    if f > 0.0 {
        r.round_rect(
            MUSIC_SEEK_X,
            90.0,
            MUSIC_SEEK_WIDTH * f,
            3.5,
            1.75,
            MINT,
            None,
        );
    }
    r.ellipse(
        MUSIC_SEEK_X - 2.5 + MUSIC_SEEK_WIDTH * f,
        89.0,
        5.0,
        5.0,
        WHITE,
    );
    r.text(
        &format_time(position / 1000),
        MUSIC_SEEK_X,
        98.0,
        65.0,
        8.5,
        false,
        DIM,
    );
    r.text(
        &format!(
            "-{}",
            format_time(a.media.duration.saturating_sub(position) / 1000)
        ),
        344.0,
        98.0,
        44.0,
        8.5,
        false,
        DIM,
    );
    a.hits.push(Hit {
        x: r.ox + MUSIC_SEEK_X - 3.0,
        y: 82.0,
        w: MUSIC_SEEK_WIDTH + 6.0,
        h: 21.0,
        action: Action::Seek,
    });
    button(
        a,
        r,
        "Lyrics",
        36.0,
        116.0,
        58.0,
        25.0,
        0,
        Action::ToggleLyrics,
    );
    button(a, r, "", 151.0, 111.0, 36.0, 34.0, 0, Action::MediaPrevious);
    button(a, r, "", 235.0, 111.0, 36.0, 34.0, 0, Action::MediaNext);
    for (cx, direction, action) in [
        (169.0, -1.0, Action::MediaPrevious),
        (253.0, 1.0, Action::MediaNext),
    ] {
        let zoom = a.button_zoom(action);
        let back = cx - direction * 5.0 * zoom;
        r.triangle(
            [
                (back, 128.0 - 6.0 * zoom),
                (cx + direction * 4.0 * zoom, 128.0),
                (back, 128.0 + 6.0 * zoom),
            ],
            WHITE,
        );
        r.round_rect(
            cx + (direction * 5.0 - 1.0) * zoom,
            128.0 - 6.0 * zoom,
            2.0 * zoom,
            12.0 * zoom,
            0.75,
            WHITE,
            None,
        );
    }
    button(
        a,
        r,
        "",
        194.0,
        111.0,
        34.0,
        34.0,
        0xff24282a,
        Action::MediaPlay,
    );
    let zoom = a.button_zoom(Action::MediaPlay);
    if a.media.playing {
        r.round_rect(
            211.0 - 5.0 * zoom,
            128.0 - 6.0 * zoom,
            3.5 * zoom,
            12.0 * zoom,
            0.75,
            WHITE,
            None,
        );
        r.round_rect(
            211.0 + 2.0 * zoom,
            128.0 - 6.0 * zoom,
            3.5 * zoom,
            12.0 * zoom,
            0.75,
            WHITE,
            None,
        );
    } else {
        r.triangle(
            [
                (211.0 - 3.0 * zoom, 128.0 - 6.5 * zoom),
                (211.0 + 7.0 * zoom, 128.0),
                (211.0 - 3.0 * zoom, 128.0 + 6.5 * zoom),
            ],
            WHITE,
        );
    }
}
unsafe fn focus(a: &mut App, r: &mut Renderer) {
    let accent = if a.focus.mode == 0 { 0xffbaa9ff } else { MINT };

    r.centered_text(a.focus.label(), 210.0, 37.0, 190.0, 10.0, false, accent);
    r.centered_text(
        &format_time(a.focus.seconds()),
        210.0,
        52.0,
        170.0,
        34.0,
        true,
        WHITE,
    );
    button(a, r, "Break", 36.0, 58.0, 58.0, 28.0, 0, Action::FocusShort);
    button(
        a,
        r,
        if a.focus.running { "Pause" } else { "Start" },
        324.0,
        58.0,
        58.0,
        28.0,
        0xff344737,
        Action::FocusToggle,
    );
    button(a, r, "Focus", 26.0, 103.0, 64.0, 21.0, 0, Action::FocusWork);
    button(
        a,
        r,
        "Reset",
        336.0,
        103.0,
        52.0,
        21.0,
        0,
        Action::FocusReset,
    );
    let f = 1.0 - a.focus.seconds() as f32 / a.focus.duration() as f32;
    r.round_rect(108.0, 108.0, 198.0, 4.0, 2.0, 0xff2a3040, None);
    if f > 0.0 {
        r.round_rect(108.0, 108.0, 198.0 * f, 4.0, 2.0, accent, None);
    }
    r.centered_text(
        &format!("Cycle {} of 4", a.focus.sessions % 4 + 1),
        210.0,
        117.0,
        160.0,
        8.5,
        false,
        DIM,
    );
}

unsafe fn inline_water(a: &mut App, r: &mut Renderer) {
    let editor = a.water_editor.as_ref().unwrap();
    for (i, label) in [
        "Bottle · ml",
        "Daily goal · ml",
        "Reminders from · hour",
        "Until · hour",
    ]
    .iter()
    .enumerate()
    {
        let x = 36.0 + (i % 2) as f32 * 184.0;
        let y = 34.0 + (i / 2) as f32 * 41.0;
        let focused = editor.field == i;
        let field = &editor.fields[i];
        r.text(label, x, y, 160.0, 9.0, false, DIM);
        r.line(
            x,
            y + 35.0,
            x + 156.0,
            y + 35.0,
            if focused { MINT } else { EDGE },
            1.0,
        );
        let selection = field.range();
        if focused && !selection.is_empty() {
            let left = r.text_width(
                &field.chars[..selection.start].iter().collect::<String>(),
                13.0,
                false,
            );
            let right = r.text_width(
                &field.chars[..selection.end].iter().collect::<String>(),
                13.0,
                false,
            );
            r.rect(x + left, y + 16.0, right - left, 18.0, 0xff315f57);
        }
        r.text(&field.text(), x, y + 15.0, 150.0, 13.0, false, WHITE);
        if focused && (a.preview || editor.blink.elapsed().as_millis() % 1000 < 500) {
            let caret = r.text_width(
                &field.chars[..field.cursor].iter().collect::<String>(),
                13.0,
                false,
            );
            r.rect(x + caret, y + 17.0, 1.0, 16.0, MINT);
        }
        a.hits.push(Hit {
            x: r.ox + x,
            y: y + 13.0,
            w: 156.0,
            h: 25.0,
            action: Action::WaterField(i),
        });
    }
    let reset = editor.reset;
    if !editor.error.is_empty() {
        r.text(
            &editor.error,
            36.0,
            113.0,
            350.0,
            8.5,
            false,
            if reset { DIM } else { RED },
        );
    }
    button(
        a,
        r,
        if reset {
            "Confirm reset"
        } else {
            "Reset today"
        },
        30.0,
        132.0,
        112.0,
        24.0,
        0,
        Action::WaterReset,
    );
    button(
        a,
        r,
        "Cancel",
        220.0,
        132.0,
        70.0,
        24.0,
        0,
        Action::WaterCancel,
    );
    button(
        a,
        r,
        "Save",
        302.0,
        132.0,
        74.0,
        24.0,
        0xff245c4b,
        Action::WaterSave,
    );
}

unsafe fn water(a: &mut App, r: &mut Renderer) {
    if a.water_editor.is_some() {
        inline_water(a, r);
        return;
    }
    let ml = a.state.water_today();
    let f = (ml as f32 / a.state.goal_ml as f32).min(1.0);

    r.text(
        &format!("{:.1}", ml as f32 / 1000.0),
        36.0,
        40.0,
        68.0,
        28.0,
        true,
        WHITE,
    );
    r.text(
        &format!("/ {:.1} L", a.state.goal_ml as f32 / 1000.0),
        104.0,
        59.0,
        82.0,
        11.0,
        false,
        DIM,
    );
    button(
        a,
        r,
        if a.state.water_reminders { "On" } else { "Off" },
        142.0,
        39.0,
        38.0,
        18.0,
        if a.state.water_reminders {
            0xff254f48
        } else {
            0xff2b303d
        },
        Action::WaterToggle,
    );
    r.text(
        &if f >= 1.0 {
            "Daily goal reached".into()
        } else {
            format!("Next reminder {}", a.state.next_water.format("%H:%M"))
        },
        36.0,
        80.0,
        160.0,
        9.0,
        false,
        DIM,
    );
    button(
        a,
        r,
        "Drink",
        36.0,
        103.0,
        70.0,
        24.0,
        0xff234d5a,
        Action::Drink,
    );
    button(
        a,
        r,
        "Settings",
        112.0,
        103.0,
        76.0,
        24.0,
        0,
        Action::WaterSettings,
    );
    r.text(
        if a.water_view {
            "Hourly"
        } else {
            "Daily target"
        },
        218.0,
        45.0,
        100.0,
        9.0,
        true,
        DIM,
    );
    r.centered_text(
        &format!("{}%", (f * 100.0) as u32),
        366.0,
        40.0,
        64.0,
        21.0,
        true,
        BLUE,
    );
    r.line(201.0, 42.0, 201.0, 128.0, 0xff20232b, 1.0);
    if !a.water_view {
        r.round_rect(218.0, 86.0, 164.0, 5.0, 2.5, 0xff272e37, None);
        if f > 0.0 {
            r.round_rect(218.0, 86.0, 164.0 * f, 5.0, 2.5, BLUE, None);
        }
        r.text(
            &format!("{} ml to go", a.state.goal_ml.saturating_sub(ml)),
            218.0,
            107.0,
            110.0,
            9.0,
            false,
            DIM,
        );
    } else {
        let hours = a.state.hourly_water();
        let max = hours
            .iter()
            .copied()
            .max()
            .unwrap_or(0)
            .max(a.state.bottle_ml);
        let start = Local::now().hour().saturating_sub(10);
        for i in 0..12 {
            let hour = (start + i) % 24;
            let h = hours[hour as usize] as f32 / max as f32 * 39.0;
            if h > 0.0 {
                r.round_rect(218.0 + i as f32 * 13.5, 102.0 - h, 9.0, h, 3.0, BLUE, None);
            }
        }
        r.line(216.0, 103.0, 382.0, 103.0, 0xff324355, 1.0);
        r.text(
            &format!("{:02}:00 — {:02}:00", start, (start + 11) % 24),
            218.0,
            112.0,
            110.0,
            8.5,
            false,
            DIM,
        );
    }
    button(
        a,
        r,
        if a.water_view { "Goal" } else { "Chart" },
        330.0,
        110.0,
        56.0,
        18.0,
        0,
        Action::WaterView,
    );
}

unsafe fn shelf(a: &mut App, r: &mut Renderer) {
    if a.state.shelf.is_empty() {
        r.text("↗", 36.0, 53.0, 36.0, 27.0, false, MINT);
        r.text("Drop files here", 80.0, 49.0, 215.0, 14.0, true, WHITE);
        r.text(
            "Drag out or click to open.",
            80.0,
            75.0,
            214.0,
            10.0,
            false,
            DIM,
        );
        a.hits.push(Hit {
            x: r.ox + 14.0,
            y: 34.0,
            w: 392.0,
            h: 98.0,
            action: Action::ShelfAdd,
        });
        button(
            a,
            r,
            "Add files",
            298.0,
            64.0,
            88.0,
            28.0,
            0,
            Action::ShelfAdd,
        );
        return;
    }
    for slot in 0..SHELF_VISIBLE {
        let i = a.shelf_scroll + slot;
        if i >= a.state.shelf.len() {
            break;
        }
        let path = PathBuf::from(&a.state.shelf[i]);
        let x = 24.0 + slot as f32 * 74.0;
        let folder = path.is_dir();
        r.round_rect(
            x + 7.0,
            44.0,
            44.0,
            40.0,
            10.0,
            if folder { 0xff9a7139 } else { 0xff244757 },
            None,
        );
        r.centered_text(
            if folder { "▰" } else { "≡" },
            x + 29.0,
            47.0,
            36.0,
            25.0,
            true,
            WHITE,
        );
        r.text(
            &path.file_name().unwrap_or_default().to_string_lossy(),
            x,
            92.0,
            65.0,
            9.5,
            true,
            WHITE,
        );
        let size = if folder {
            "Folder".into()
        } else {
            std::fs::metadata(&path)
                .map(|m| {
                    if m.len() < 1024 {
                        format!("{} B", m.len())
                    } else if m.len() < 1048576 {
                        format!("{:.1} KB", m.len() as f32 / 1024.0)
                    } else {
                        format!("{:.1} MB", m.len() as f32 / 1048576.0)
                    }
                })
                .unwrap_or_else(|_| "Missing".into())
        };
        r.text(&size, x, 109.0, 65.0, 8.5, false, DIM);
        a.hits.push(Hit {
            x: r.ox + x,
            y: 39.0,
            w: 66.0,
            h: 87.0,
            action: Action::ShelfOpen(i),
        });
    }
    button(
        a,
        r,
        "Add",
        326.0,
        53.0,
        64.0,
        25.0,
        0xff263c3d,
        Action::ShelfAdd,
    );
    button(
        a,
        r,
        "Clear",
        326.0,
        89.0,
        64.0,
        25.0,
        0xff202b3a,
        Action::ShelfClear,
    );
}

unsafe fn todo(a: &mut App, r: &mut Renderer) {
    let today = Local::now().date_naive();
    let done = a
        .state
        .todos
        .iter()
        .filter(|t| t.done_at.is_some_and(|d| d.date_naive() == today))
        .count();
    let all = a
        .state
        .todos
        .iter()
        .filter(|t| t.done_at.is_none() || t.done_at.is_some_and(|d| d.date_naive() == today))
        .count();

    r.text("Tasks today", 36.0, 41.0, 140.0, 9.0, true, DIM);
    r.text(
        &format!("{done} complete"),
        36.0,
        57.0,
        158.0,
        21.0,
        true,
        WHITE,
    );
    r.round_rect(36.0, 91.0, 138.0, 3.0, 1.5, 0xff29313d, None);
    if all > 0 && done > 0 {
        r.round_rect(
            36.0,
            91.0,
            138.0 * done as f32 / all as f32,
            3.0,
            1.5,
            MINT,
            None,
        );
    }
    button(
        a,
        r,
        "+ Add task",
        36.0,
        104.0,
        78.0,
        23.0,
        0xff234638,
        Action::TodoAdd,
    );
    if !a.state.todos.is_empty() {
        button(
            a,
            r,
            "Edit",
            120.0,
            104.0,
            66.0,
            23.0,
            0,
            Action::TodoEdit(a.todo_scroll.min(a.state.todos.len() - 1)),
        );
    }
    if a.todo_editor.is_some() {
        inline_todo(a, r);
        return;
    }

    if a.state.todos.is_empty() {
        r.centered_text("No tasks yet.", 304.0, 61.0, 182.0, 12.0, true, WHITE);
        r.centered_text(
            "Add a task to get started.",
            304.0,
            87.0,
            182.0,
            9.0,
            false,
            DIM,
        );
    } else {
        for row in 0..3 {
            let i = a.todo_scroll + row;
            if i >= a.state.todos.len() {
                break;
            }
            let t = &a.state.todos[i];
            let y = 38.0 + row as f32 * 30.0;
            let completed = t.done_at.is_some();
            r.line(208.0, y + 28.0, 398.0, y + 28.0, 0xff20232b, 1.0);
            r.ring(
                220.0,
                y + 13.5,
                5.5,
                if completed { 1.0 } else { 0.0 },
                MINT,
                1.5,
                false,
            );
            if completed {
                r.line(217.0, y + 13.0, 220.0, y + 16.0, WHITE, 1.0);
                r.line(220.0, y + 16.0, 224.0, y + 10.0, WHITE, 1.0);
            }
            r.text(
                &t.title,
                232.0,
                y + 4.0,
                160.0,
                10.5,
                false,
                if completed { DIM } else { WHITE },
            );
            a.hits.push(Hit {
                x: r.ox + 208.0,
                y,
                w: 24.0,
                h: 27.0,
                action: Action::TodoToggle(i),
            });
            a.hits.push(Hit {
                x: r.ox + 232.0,
                y,
                w: 166.0,
                h: 27.0,
                action: Action::TodoEdit(i),
            });
        }
    }
}

unsafe fn inline_todo(a: &mut App, r: &mut Renderer) {
    let editor = a.todo_editor.as_ref().unwrap();
    for field in 0..2 {
        let f = &editor.fields[field];
        let focused = editor.field == field;
        let (y, padding) = if field == 0 {
            (37.0, 10.0)
        } else {
            (67.0, 29.0)
        };
        r.round_rect(
            202.0,
            y,
            170.0,
            25.0,
            10.0,
            0xff1c2633,
            if focused {
                Some(if editor.error.is_empty() {
                    0xffd6d6dc
                } else {
                    RED
                })
            } else {
                None
            },
        );
        if field == 1 {
            r.ring(214.0, y + 12.0, 6.0, 1.0, WHITE, 1.2, false);
            r.line(214.0, y + 12.0, 214.0, y + 8.0, WHITE, 1.1);
            r.line(214.0, y + 12.0, 217.0, y + 14.0, WHITE, 1.1);
        }
        let prefix = f.chars[..f.cursor].iter().collect::<String>();
        let caret = r.text_width(&prefix, 12.0, false);
        let scroll = (caret - (170.0 - padding - 12.0)).max(0.0);
        let clip = r.save();
        r.clip(r.ox + 202.0 + padding, y + 2.0, 170.0 - padding - 5.0, 21.0);
        let range = f.range();
        if focused && !range.is_empty() {
            let left = r.text_width(
                &f.chars[..range.start].iter().collect::<String>(),
                12.0,
                false,
            );
            let right = r.text_width(
                &f.chars[..range.end].iter().collect::<String>(),
                12.0,
                false,
            );
            r.rect(
                202.0 + padding + left - scroll,
                y + 4.0,
                right - left,
                17.0,
                0xff315f57,
            );
        }
        let text = f.text();
        r.text(
            if text.is_empty() {
                if field == 0 {
                    "Task title"
                } else {
                    "--:--"
                }
            } else {
                &text
            },
            202.0 + padding - scroll,
            y + 3.0,
            10000.0,
            12.0,
            false,
            if text.is_empty() { DIM } else { WHITE },
        );
        if focused && (a.preview || editor.blink.elapsed().as_millis() % 1000 < 500) {
            r.rect(202.0 + padding + caret - scroll, y + 5.0, 1.0, 15.0, MINT);
        }
        r.restore(clip);
        a.hits.push(Hit {
            x: r.ox + 202.0,
            y,
            w: 170.0,
            h: 25.0,
            action: Action::TodoField(field),
        });
    }
    if !editor.error.is_empty() {
        r.text(&editor.error, 26.0, 79.0, 158.0, 8.5, false, RED);
    }
    button(
        a,
        r,
        "Cancel",
        202.0,
        99.0,
        80.0,
        25.0,
        0xff29292f,
        Action::TodoCancel,
    );
    button(
        a,
        r,
        "Save",
        287.0,
        99.0,
        85.0,
        25.0,
        0xff35b95e,
        Action::TodoSave,
    );
}
unsafe fn clipboard_page(a: &mut App, r: &mut Renderer) {
    let count = a.clipboard.index.entries.len();
    if count == 0 {
        r.centered_text("Clipboard history", 210.0, 47.0, 330.0, 15.0, true, WHITE);
        r.centered_text(
            if a.clipboard.index.enabled {
                "Copy text, a link, or an image."
            } else {
                "History is paused."
            },
            210.0,
            77.0,
            330.0,
            10.0,
            false,
            DIM,
        );
    }
    for row in 0..3 {
        let i = a.clipboard.scroll + row;
        let Some(entry) = a.clipboard.index.entries.get(i).cloned() else {
            break;
        };
        let y = 36.0 + row as f32 * 28.0;
        if entry.kind == "image" {
            let key = format!("clip-preview-{row}");
            if a.clipboard.preview_ids[row] != entry.id {
                r.remove_image(&key);
                if let Some(data) = a.clipboard.image(&entry.id) {
                    r.load_image(&key, &data);
                }
                a.clipboard.preview_ids[row] = entry.id.clone();
            }
            let ratio = entry.width as f32 / entry.height.max(1) as f32;
            let (w, h) = if ratio > 1.0 {
                (24.0, 24.0 / ratio)
            } else {
                (24.0 * ratio, 24.0)
            };
            r.image(
                &key,
                36.0 + (24.0 - w) / 2.0,
                y + (24.0 - h) / 2.0,
                w,
                h,
                2.0,
            );
        } else {
            r.text(
                if entry.kind == "link" { "↗" } else { "Aa" },
                36.0,
                y + 2.0,
                28.0,
                13.0,
                true,
                if entry.kind == "link" { MINT } else { DIM },
            );
        }
        let title = if entry.kind == "image" {
            format!("Image · {} × {}", entry.width, entry.height)
        } else {
            entry
                .text
                .split_whitespace()
                .take(30)
                .collect::<Vec<_>>()
                .join(" ")
        };
        r.text(
            &title,
            70.0,
            y + 2.0,
            238.0,
            10.0,
            false,
            if a.hover_target == Some(Action::ClipCopy(i)) {
                MINT
            } else {
                WHITE
            },
        );
        a.hits.push(Hit {
            x: r.ox + 36.0,
            y,
            w: 282.0,
            h: 24.0,
            action: Action::ClipCopy(i),
        });
        button(
            a,
            r,
            if entry.pinned { "★" } else { "☆" },
            320.0,
            y,
            25.0,
            23.0,
            0,
            Action::ClipPin(i),
        );
        button(a, r, "×", 351.0, y, 25.0, 23.0, 0, Action::ClipDelete(i));
        r.line(36.0, y + 26.0, 378.0, y + 26.0, 0xff20232b, 0.7);
    }
    if !a.clipboard.status.is_empty() {
        r.text(&a.clipboard.status, 38.0, 119.0, 340.0, 8.0, false, DIM);
    }
    let retention = a.clipboard.retention_label();
    button(
        a,
        r,
        retention,
        30.0,
        132.0,
        97.0,
        18.0,
        0,
        Action::ClipRetention,
    );
    button(
        a,
        r,
        if a.clipboard.index.enabled {
            "Pause"
        } else {
            "Resume"
        },
        132.0,
        132.0,
        66.0,
        18.0,
        0,
        Action::ClipToggle,
    );
    button(
        a,
        r,
        "Clear",
        209.0,
        132.0,
        58.0,
        18.0,
        0,
        Action::ClipClear,
    );
    r.text(&format!("{count}/100"), 329.0, 134.0, 52.0, 8.0, false, DIM);
}
unsafe fn capture_page(a: &mut App, r: &mut Renderer) {
    r.text("Screenshot", 36.0, 39.0, 166.0, 12.0, true, WHITE);
    button(
        a,
        r,
        "Select area",
        32.0,
        64.0,
        96.0,
        27.0,
        0xff24282a,
        Action::CaptureStart(capture::Task::Screenshot, true),
    );
    button(
        a,
        r,
        "Full screen",
        134.0,
        64.0,
        92.0,
        27.0,
        0,
        Action::CaptureStart(capture::Task::Screenshot, false),
    );
    if a.capture.last_image.is_some() {
        button(
            a,
            r,
            "Open PNG",
            32.0,
            98.0,
            91.0,
            22.0,
            0,
            Action::CaptureOpenImage,
        );
    }
    button(
        a,
        r,
        "Folder",
        136.0,
        98.0,
        74.0,
        22.0,
        0,
        Action::CaptureFolder(capture::Task::Screenshot),
    );
    r.line(237.0, 40.0, 237.0, 120.0, EDGE, 1.0);
    if a.capture.recording() {
        r.ellipse(254.0, 45.0, 6.0, 6.0, RED);
        r.text(
            &format_time(a.capture.seconds()),
            267.0,
            36.0,
            110.0,
            16.0,
            true,
            WHITE,
        );
        button(
            a,
            r,
            if a.capture.stopping() {
                "Saving…"
            } else {
                "■ Stop"
            },
            251.0,
            65.0,
            126.0,
            28.0,
            0xff572329,
            Action::CaptureStop,
        );
        r.text("Ctrl+Shift+R to stop", 252.0, 102.0, 127.0, 8.0, false, DIM);
    } else {
        r.text("Record screen", 253.0, 39.0, 130.0, 12.0, true, WHITE);
        button(
            a,
            r,
            "● Screen",
            249.0,
            65.0,
            80.0,
            27.0,
            0xff4b2228,
            Action::CaptureStart(capture::Task::Record, false),
        );
        button(
            a,
            r,
            "Area",
            334.0,
            65.0,
            47.0,
            27.0,
            0,
            Action::CaptureStart(capture::Task::Record, true),
        );
        if a.capture.last_video.is_some() {
            button(
                a,
                r,
                "Open MP4",
                247.0,
                98.0,
                91.0,
                22.0,
                0,
                Action::CaptureOpenVideo,
            );
        }
        button(
            a,
            r,
            "Folder",
            336.0,
            98.0,
            48.0,
            22.0,
            0,
            Action::CaptureFolder(capture::Task::Record),
        );
    }
    r.text(
        if a.capture.status.is_empty() {
            "PNG · MP4 / H.264 · screen only, up to 1080p / 30 fps"
        } else {
            &a.capture.status
        },
        36.0,
        132.0,
        302.0,
        8.0,
        false,
        DIM,
    );
}
unsafe fn lyrics(a: &mut App, r: &mut Renderer) {
    button(
        a,
        r,
        "‹",
        12.0,
        11.0,
        24.0,
        24.0,
        0xff22222a,
        Action::ToggleLyrics,
    );
    artwork(a, r, 22.0, 43.0, 54.0);
    r.text(&a.media.title, 88.0, 45.0, 153.0, 14.0, true, WHITE);
    r.text(&a.media.artist, 88.0, 67.0, 153.0, 10.0, false, DIM);
    button(
        a,
        r,
        if a.media.playing { "Ⅱ" } else { "▶" },
        99.0,
        103.0,
        34.0,
        24.0,
        0xff22222a,
        Action::MediaPlay,
    );
    r.rect(251.0, 35.0, 1.0, 114.0, EDGE);
    if a.media.lyrics.is_empty() {
        r.text(&a.media.lyric_status, 265.0, 47.0, 233.0, 12.0, false, DIM);
        a.hits.push(Hit {
            x: r.ox + 263.0,
            y: 10.0,
            w: 240.0,
            h: 115.0,
            action: Action::LyricsRetry,
        });
        return;
    }
    let current = if a.media.lyrics_synced {
        a.media
            .lyrics
            .iter()
            .rposition(|l| l.millis <= a.media.position())
            .unwrap_or(0)
    } else {
        0
    };
    let start = if a.media.lyrics_synced {
        (current as i32 - 1 + a.lyric_scroll).max(0) as usize
    } else {
        a.lyric_scroll.max(0) as usize
    };
    if !a.media.lyrics_synced {
        r.text(
            "Unsynced lyrics · scroll to read",
            265.0,
            148.0,
            233.0,
            8.0,
            false,
            DIM,
        );
    }
    for row in 0..if a.media.lyrics_synced { 5 } else { 4 } {
        let i = start + row;
        if i >= a.media.lyrics.len() {
            break;
        }
        r.text(
            &a.media.lyrics[i].text,
            265.0,
            39.0 + row as f32 * 23.0,
            230.0,
            15.0,
            true,
            if !a.media.lyrics_synced || i == current {
                WHITE
            } else {
                0xff686876
            },
        );
        if a.media.lyrics_synced {
            a.hits.push(Hit {
                x: r.ox + 263.0,
                y: 36.0 + row as f32 * 23.0,
                w: 236.0,
                h: 23.0,
                action: Action::Lyric(i),
            });
        }
    }
}

unsafe fn launcher_panel(a: &mut App, r: &mut Renderer, w: f32, h: f32) {
    let Some(s) = a.launcher.as_ref() else {
        return;
    };
    r.ox += (w - launcher::WIDTH) / 2.0;
    r.text("LAUNCHER", 24.0, 4.0, 140.0, 8.0, true, DIM);
    let query_clip = r.save();
    r.clip(r.ox + 24.0, 21.0, 470.0, 31.0);
    let f = &s.field;
    let caret = r.text_width(&f.chars[..f.cursor].iter().collect::<String>(), 14.0, false);
    let scroll = (caret - 450.0).max(0.0);
    let range = f.range();
    if !range.is_empty() {
        let x = r.text_width(
            &f.chars[..range.start].iter().collect::<String>(),
            14.0,
            false,
        );
        let end = r.text_width(
            &f.chars[..range.end].iter().collect::<String>(),
            14.0,
            false,
        );
        r.rect(30.0 + x - scroll, 24.0, end - x, 20.0, 0xff294a42);
    }
    let text = f.text();
    r.text(
        if text.is_empty() {
            "Search apps, files, commands or a website…"
        } else {
            &text
        },
        30.0 - scroll,
        22.0,
        10000.0,
        14.0,
        false,
        if text.is_empty() { DIM } else { WHITE },
    );
    if !s.closing && (a.preview || s.blink.elapsed().as_millis() % 1000 < 500) {
        r.rect(30.0 + caret - scroll, 25.0, 1.0, 18.0, MINT);
    }
    r.restore(query_clip);
    r.line(24.0, 57.0, 536.0, 57.0, 0xff28302e, 1.0);
    a.hits.push(Hit {
        x: r.ox + 24.0,
        y: 18.0,
        w: 470.0,
        h: 35.0,
        action: Action::LauncherQuery,
    });
    let error = s.error.clone();
    let start = s.selected.saturating_sub(launcher::VISIBLE - 1);
    let selected = s.selected;
    let entries: Vec<_> = s
        .results
        .iter()
        .enumerate()
        .skip(start)
        .take(launcher::VISIBLE)
        .map(|(i, e)| (i, e.clone()))
        .collect();
    let busy = s.busy;
    let limited = s.limited;
    let empty = s.results.is_empty();
    if empty {
        r.text(
            if busy {
                "Searching…"
            } else {
                "No matches. Try another name or paste a website URL."
            },
            30.0,
            91.0,
            495.0,
            12.0,
            false,
            DIM,
        );
    }
    for (row, (index, entry)) in entries.into_iter().enumerate() {
        let y = 67.0 + row as f32 * 35.0;
        if index == selected {
            r.round_rect(17.0, y, 526.0, 33.0, 7.0, 0xff17231f, None);
        }
        r.text(
            match entry.kind {
                launcher::Kind::App => "APP",
                launcher::Kind::File => "FILE",
                launcher::Kind::Website => "WEB",
                launcher::Kind::Command => ">",
            },
            27.0,
            y + 10.0,
            35.0,
            8.0,
            true,
            MINT,
        );
        r.text(
            &entry.title,
            70.0,
            y + 1.0,
            422.0,
            12.0,
            index == selected,
            WHITE,
        );
        r.text(&entry.detail(), 70.0, y + 18.0, 422.0, 8.5, false, DIM);
        a.hits.push(Hit {
            x: r.ox + 20.0,
            y,
            w: 478.0,
            h: 33.0,
            action: Action::LauncherRun(index),
        });
        let pinned = a.launcher_favorites.iter().any(|e| e.key() == entry.key());
        button(
            a,
            r,
            if pinned { "★" } else { "☆" },
            505.0,
            y + 4.0,
            29.0,
            25.0,
            0,
            Action::LauncherPin(index),
        );
    }
    let footer = if !error.is_empty() {
        error
    } else if limited {
        "Partial results · narrow the name or use / for files".into()
    } else if busy {
        "Searching Desktop, Documents and Downloads…".into()
    } else {
        "↑↓ select   Enter open   Ctrl+D pin   Esc close   > commands   / files".into()
    };
    r.text(
        &footer,
        26.0,
        h.min(launcher::HEIGHT) - 23.0,
        if a.capture.recording() { 400.0 } else { 510.0 },
        8.5,
        false,
        if a.launcher.as_ref().is_some_and(|s| !s.error.is_empty()) {
            RED
        } else {
            DIM
        },
    );
    if a.capture.recording() {
        r.ellipse(468.0, 252.0, 5.0, 5.0, RED);
        r.text(
            &format_time(a.capture.seconds()),
            480.0,
            247.0,
            58.0,
            10.0,
            true,
            WHITE,
        );
    }
}
