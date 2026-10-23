use crate::{graphics::*, *};
use chrono::{Datelike, Timelike};
pub unsafe fn draw(a: &mut App, r: &mut Renderer) {
    r.clear();
    a.hits.clear();
    let mut w = if a.expanded {
        if a.lyrics {
            520.0
        } else {
            420.0
        }
    } else if a.peek.is_some() {
        360.0
    } else if a.state.minimal {
        112.0
    } else {
        150.0
    };
    let mut h = if a.expanded {
        140.0
    } else if a.peek.is_some() {
        60.0
    } else if a.state.minimal {
        5.0
    } else {
        30.0
    };
    if let Some(motion) = a.open_anim {
        (w, h) = motion.size();
    }
    a.window_width = w;
    a.window_height = h;
    let left = (640.0 - w) / 2.0;
    r.notch(left, w, h, if h > 60.0 { 32.0 } else { h.min(28.0) / 2.0 });
    let clip = r.save();
    r.clip(left, 0.0, w, h);
    r.ox = left;
    if let Some(p) = &a.peek {
        r.ring(35.0, 30.0, 22.0, 1.0, p.color, 2.0, false);
        r.text(
            if p.water { "♦" } else { "●" },
            24.0,
            13.0,
            30.0,
            25.0,
            true,
            p.color,
        );
        r.text(
            &p.title,
            65.0,
            10.0,
            if p.water { 130.0 } else { 270.0 },
            14.0,
            true,
            WHITE,
        );
        r.text(
            &p.subtitle,
            65.0,
            32.0,
            if p.water { 130.0 } else { 270.0 },
            11.0,
            false,
            DIM,
        );
        if p.water {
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
        r.restore(clip);
        return;
    }
    if !a.expanded || a.open_anim.is_some_and(|m| m.closing && w < 200.0) {
        if !a.state.minimal {
            if a.media.playing {
                for i in 0..5 {
                    r.round_rect(
                        122.0 + i as f32 * 3.5,
                        10.0 + (i % 3) as f32,
                        2.0,
                        10.0 - (i % 3) as f32 * 2.0,
                        1.0,
                        MINT,
                        None,
                    );
                }
            } else if a.state.mascot {
                let mut idle: LASTINPUTINFO = std::mem::zeroed();
                idle.cbSize = std::mem::size_of::<LASTINPUTINFO>() as u32;
                GetLastInputInfo(&mut idle);
                if GetTickCount().wrapping_sub(idle.dwTime) > 15000 {
                    r.ellipse(123.0, 11.0, 4.0, 7.0, MINT);
                    r.ellipse(134.0, 11.0, 4.0, 7.0, MINT);
                }
            }
        }
        shared_header(a, r, w);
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
    let page_clip = r.save();
    r.clip(left, 0.0, w, 128.0);
    if let Some(t) = &a.transition {
        let progress = easing(t.start.elapsed().as_secs_f32() / 0.34);
        let from = t.from;
        let direction = t.direction;
        page(a, r, from, -direction * 420.0 * progress, false);
        page(a, r, a.page, direction * 420.0 * (1.0 - progress), true);
    } else {
        page(a, r, a.page, 0.0, true);
    }
    r.restore(page_clip);
    r.ox = left;
    button(
        a,
        r,
        "",
        14.0,
        62.0,
        16.0,
        16.0,
        0xff414149,
        Action::Page(-1),
    );
    r.line(24.0, 66.0, 20.0, 70.0, WHITE, 1.5);
    r.line(20.0, 70.0, 24.0, 74.0, WHITE, 1.5);
    button(
        a,
        r,
        "",
        387.0,
        62.0,
        16.0,
        16.0,
        0xff414149,
        Action::Page(1),
    );
    r.line(393.0, 66.0, 397.0, 70.0, WHITE, 1.5);
    r.line(397.0, 70.0, 393.0, 74.0, WHITE, 1.5);
    let mut dx = 179.5;
    for i in 0..5 {
        let dot_w = if a.page == i { 15.0 } else { 4.0 };
        r.round_rect(
            dx,
            131.0,
            dot_w,
            3.5,
            1.75,
            if a.page == i { MINT } else { 0xff686874 },
            None,
        );
        a.hits.push(Hit {
            x: left + dx - 2.0,
            y: 126.0,
            w: dot_w + 4.0,
            h: 12.0,
            action: Action::Dot(i),
        });
        dx += dot_w + 4.5;
    }
    shared_header(a, r, w);
    r.restore(clip);
    r.ox = 0.0;
}
unsafe fn button(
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
    r.round_rect(x, y, w, h, h / 2.0, color, None);
    if !text.is_empty() {
        let width = text.chars().count() as f32 * 5.9;
        r.text(
            text,
            x + (w - width).max(6.0) / 2.0,
            y + (h - 17.0) / 2.0,
            w - 8.0,
            11.0,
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
    if a.page == 4 {
        r.text("Todo", 15.0, 7.0, 60.0, 15.0, true, WHITE);
        r.text("List", 52.0, 7.0, 45.0, 15.0, true, MINT);
    } else {
        r.text(
            ["", "Focus", "Water", "Shelf", ""][a.page],
            15.0,
            7.0,
            110.0,
            15.0,
            true,
            if a.page == 2 { BLUE } else { WHITE },
        );
    }
}
unsafe fn shared_header(a: &App, r: &mut Renderer, width: f32) {
    if a.state.minimal && width < 125.0 {
        return;
    }
    let old = r.ox;
    r.ox = 0.0;
    let pose = motion::header_pose(width, a.state.minimal, a.lyrics);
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
    if pose.progress > 0.03 {
        let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let months = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let date = format!(
            "{} {:02} {} {}",
            days[now.weekday().num_days_from_monday() as usize],
            now.day(),
            months[now.month0() as usize],
            now.year()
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
    if a.media.playing && pose.progress > 0.8 {
        let right = (640.0 - width) / 2.0 + 388.0;
        for i in 0..5 {
            r.round_rect(
                right + i as f32 * 3.2,
                11.0 + (i % 3) as f32,
                1.8,
                12.0 - (i % 3) as f32 * 2.0,
                0.9,
                MINT,
                None,
            );
        }
    }
    r.ox = old;
}
unsafe fn page(a: &mut App, r: &mut Renderer, p: usize, offset: f32, interactive: bool) {
    let hits = a.hits.len();
    let base = r.ox;
    r.ox = base + offset;
    match p {
        0 => music(a, r),
        1 => focus(a, r),
        2 => water(a, r),
        3 => shelf(a, r),
        4 => todo(a, r),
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
    artwork(a, r, 22.0, 12.0, 62.0);
    r.text(&a.media.title, 100.0, 37.0, 274.0, 15.0, true, WHITE);
    r.text(&a.media.artist, 100.0, 57.0, 274.0, 11.0, false, DIM);
    let position = a.media.position();
    r.text(
        &format_time(position / 1000),
        43.0,
        81.0,
        54.0,
        12.0,
        false,
        DIM,
    );
    r.text(
        &format!(
            "-{}",
            format_time(a.media.duration.saturating_sub(position) / 1000)
        ),
        359.0,
        81.0,
        53.0,
        12.0,
        false,
        DIM,
    );
    r.round_rect(96.0, 89.0, 226.0, 4.0, 2.0, 0xff25252b, None);
    let f = if a.media.duration > 0 {
        position as f32 / a.media.duration as f32
    } else {
        0.0
    };
    if f > 0.0 {
        r.round_rect(96.0, 89.0, 226.0 * f, 4.0, 2.0, MINT, None);
    }
    r.ellipse(93.0 + 226.0 * f, 88.0, 6.0, 6.0, WHITE);
    a.hits.push(Hit {
        x: r.ox + 93.0,
        y: 80.0,
        w: 233.0,
        h: 22.0,
        action: Action::Seek,
    });
    button(a, r, "••", 39.0, 104.0, 28.0, 25.0, 0, Action::ToggleLyrics);
    r.round_rect(43.0, 110.0, 18.0, 11.0, 3.0, 0, Some(DIM));
    r.line(48.0, 121.0, 46.0, 124.0, DIM, 1.0);
    button(
        a,
        r,
        "◀◀",
        146.0,
        103.0,
        33.0,
        25.0,
        0,
        Action::MediaPrevious,
    );
    button(
        a,
        r,
        if a.media.playing { "Ⅱ" } else { "▶" },
        193.0,
        102.0,
        34.0,
        27.0,
        0,
        Action::MediaPlay,
    );
    button(a, r, "▶▶", 241.0, 103.0, 33.0, 25.0, 0, Action::MediaNext);
}
unsafe fn focus(a: &mut App, r: &mut Renderer) {
    let color = if a.focus.mode == 0 { RED } else { MINT };
    for i in 0..6 {
        let rr = 40.0 - i as f32 * 1.2;
        r.ellipse(
            80.0 - rr,
            74.0 - rr,
            rr * 2.0,
            rr * 2.0,
            ((5 + i) as u32) << 24 | (color & 0xffffff),
        );
    }
    r.ring(
        80.0,
        74.0,
        32.0,
        a.focus.seconds() as f32 / a.focus.duration() as f32,
        color,
        6.0,
        false,
    );
    r.ring(80.0, 76.0, 18.0, 1.0, WHITE, 2.5, false);
    r.line(80.0, 76.0, 80.0, 65.0, WHITE, 2.0);
    r.line(75.0, 51.0, 85.0, 51.0, WHITE, 3.0);
    r.line(80.0, 51.0, 80.0, 57.0, WHITE, 2.0);
    r.text(
        &format_time(a.focus.seconds()),
        225.0,
        29.0,
        116.0,
        31.0,
        true,
        WHITE,
    );
    r.text(a.focus.label(), 236.0, 68.0, 120.0, 11.0, false, DIM);
    button(
        a,
        r,
        "↻",
        319.0,
        38.0,
        24.0,
        24.0,
        0xff24242c,
        Action::FocusReset,
    );
    button(
        a,
        r,
        "Short Break",
        144.0,
        92.0,
        86.0,
        28.0,
        0xff202028,
        Action::FocusShort,
    );
    button(
        a,
        r,
        if a.focus.running { "Ⅱ" } else { "▶" },
        238.0,
        92.0,
        55.0,
        28.0,
        color,
        Action::FocusToggle,
    );
    button(
        a,
        r,
        "Focus Time",
        301.0,
        92.0,
        85.0,
        28.0,
        0xff202028,
        Action::FocusWork,
    );
}
unsafe fn water(a: &mut App, r: &mut Renderer) {
    let ml = a.state.water_today();
    let f = (ml as f32 / a.state.goal_ml as f32).min(1.0);
    r.text(
        &format!("{:.1}", ml as f32 / 1000.0),
        44.0,
        28.0,
        65.0,
        30.0,
        true,
        WHITE,
    );
    r.text(
        &format!("/ {:.1} L", a.state.goal_ml as f32 / 1000.0),
        105.0,
        44.0,
        80.0,
        12.0,
        false,
        DIM,
    );
    button(
        a,
        r,
        "●",
        162.0,
        37.0,
        34.0,
        20.0,
        if a.state.water_reminders {
            0xff1b91c6
        } else {
            0xff33333b
        },
        Action::WaterToggle,
    );
    r.text(
        &format!(
            "Today · {}% · {}",
            (f * 100.0) as u32,
            if f >= 1.0 {
                "Goal reached".into()
            } else {
                format!("Next {}", a.state.next_water.format("%H:%M"))
            }
        ),
        44.0,
        65.0,
        158.0,
        10.5,
        false,
        DIM,
    );
    r.round_rect(44.0, 83.0, 152.0, 4.0, 2.0, 0xff25252b, None);
    if f > 0.0 {
        r.round_rect(44.0, 83.0, 152.0 * f, 4.0, 2.0, BLUE, None);
    }
    button(
        a,
        r,
        "♦ Drink",
        44.0,
        98.0,
        64.0,
        26.0,
        0xff124960,
        Action::Drink,
    );
    button(
        a,
        r,
        "Settings",
        114.0,
        98.0,
        82.0,
        26.0,
        0xff202028,
        Action::WaterSettings,
    );
    r.rect(208.0, 27.0, 1.0, 93.0, 0xff202028);
    button(a, r, "••", 352.0, 32.0, 23.0, 16.0, 0, Action::WaterView);
    if !a.water_view {
        r.ring(292.0, 78.0, 33.0, f, BLUE, 6.0, true);
        r.text(
            &format!("{}", (f * 100.0) as u32),
            277.0,
            55.0,
            80.0,
            28.0,
            true,
            WHITE,
        );
        r.text("♦ %", 282.0, 88.0, 60.0, 10.0, false, BLUE);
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
            let h = hours[hour as usize] as f32 / max as f32 * 50.0;
            if h > 0.0 {
                r.round_rect(220.0 + i as f32 * 10.0, 106.0 - h, 7.0, h, 3.0, BLUE, None);
            }
        }
        r.line(216.0, 107.0, 338.0, 107.0, 0xff346083, 1.0);
        r.text(&max.to_string(), 344.0, 49.0, 39.0, 9.0, false, DIM);
        r.text(&(max / 2).to_string(), 344.0, 75.0, 39.0, 9.0, false, DIM);
        r.text("0 ml", 344.0, 100.0, 39.0, 9.0, false, DIM);
        for i in 0..3 {
            r.text(
                &format!("{:02}", (start + i * 4) % 24),
                220.0 + i as f32 * 40.0,
                112.0,
                25.0,
                9.0,
                false,
                DIM,
            );
        }
    }
}
unsafe fn shelf(a: &mut App, r: &mut Renderer) {
    if a.state.shelf.is_empty() {
        r.round_rect(44.0, 33.0, 336.0, 90.0, 16.0, 0xff07070a, Some(0xff3b3b44));
        r.image("brand", 192.0, 41.0, 32.0, 32.0, 7.0);
        r.text("Drop files here", 164.0, 78.0, 150.0, 12.0, false, WHITE);
        r.text(
            "Drag out anytime · click to open",
            135.0,
            100.0,
            240.0,
            9.0,
            false,
            DIM,
        );
        a.hits.push(Hit {
            x: r.ox + 44.0,
            y: 33.0,
            w: 336.0,
            h: 90.0,
            action: Action::ShelfAdd,
        });
        return;
    }
    button(
        a,
        r,
        "Clear",
        65.0,
        9.0,
        42.0,
        17.0,
        0xff22222b,
        Action::ShelfClear,
    );
    for slot in 0..5 {
        let i = a.shelf_scroll + slot;
        if i >= a.state.shelf.len() {
            break;
        }
        let path = PathBuf::from(&a.state.shelf[i]);
        let x = 44.0 + slot as f32 * 67.0;
        let folder = path.is_dir();
        r.round_rect(
            x + 9.0,
            39.0,
            44.0,
            43.0,
            9.0,
            if folder { 0xffdaa345 } else { 0xff143b48 },
            None,
        );
        r.text(
            if folder { "▰" } else { "≡" },
            x + 18.0,
            43.0,
            30.0,
            26.0,
            true,
            WHITE,
        );
        r.text(
            &path.file_name().unwrap_or_default().to_string_lossy(),
            x,
            89.0,
            63.0,
            10.0,
            true,
            WHITE,
        );
        let size = if folder {
            "Folder".into()
        } else {
            std::fs::metadata(&path)
                .map(|m| {
                    let n = m.len();
                    if n < 1024 {
                        format!("{} B", n)
                    } else if n < 1048576 {
                        format!("{:.1} KB", n as f32 / 1024.0)
                    } else {
                        format!("{:.1} MB", n as f32 / 1048576.0)
                    }
                })
                .unwrap_or_else(|_| "Missing".into())
        };
        r.text(&size, x, 104.0, 63.0, 9.0, false, DIM);
        a.hits.push(Hit {
            x: r.ox + x,
            y: 33.0,
            w: 64.0,
            h: 90.0,
            action: Action::ShelfOpen(i),
        });
    }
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
    r.text(
        &format!("{done}/{all}"),
        44.0,
        27.0,
        145.0,
        32.0,
        true,
        WHITE,
    );
    r.text("Task Done Today", 44.0, 67.0, 150.0, 11.0, false, DIM);
    button(
        a,
        r,
        "+ Add Task",
        41.0,
        93.0,
        73.0,
        28.0,
        0xff202028,
        Action::TodoAdd,
    );
    if !a.state.todos.is_empty() {
        button(
            a,
            r,
            "Edit Task",
            120.0,
            93.0,
            66.0,
            28.0,
            0xff202028,
            Action::TodoEdit(a.todo_scroll.min(a.state.todos.len() - 1)),
        );
    }
    if a.todo_editor.is_some() {
        inline_todo(a, r);
        return;
    }
    if a.state.todos.is_empty() {
        r.round_rect(196.0, 32.0, 180.0, 96.0, 18.0, 0xff121218, None);
        r.text("☷", 266.0, 44.0, 50.0, 32.0, false, DIM);
        r.text("No tasks yet.", 248.0, 92.0, 120.0, 11.0, false, DIM);
    } else {
        for row in 0..3 {
            let i = a.todo_scroll + row;
            if i >= a.state.todos.len() {
                break;
            }
            let t = &a.state.todos[i];
            let y = 33.0 + row as f32 * 31.0;
            let completed = t.done_at.is_some();
            r.round_rect(
                202.0,
                y,
                175.0,
                28.0,
                9.0,
                if completed { 0xff173529 } else { 0xff1b1b24 },
                None,
            );
            r.ring(
                216.0,
                y + 14.0,
                6.0,
                if completed { 1.0 } else { 0.0 },
                MINT,
                2.0,
                false,
            );
            if completed {
                r.line(213.0, y + 14.0, 216.0, y + 17.0, WHITE, 1.0);
                r.line(216.0, y + 17.0, 220.0, y + 11.0, WHITE, 1.0);
            }
            r.text(
                &t.title,
                229.0,
                y + 5.0,
                141.0,
                11.0,
                false,
                if completed { DIM } else { WHITE },
            );
            a.hits.push(Hit {
                x: r.ox + 202.0,
                y,
                w: 24.0,
                h: 28.0,
                action: Action::TodoToggle(i),
            });
            a.hits.push(Hit {
                x: r.ox + 227.0,
                y,
                w: 151.0,
                h: 28.0,
                action: Action::TodoEdit(i),
            });
        }
    }
}
unsafe fn inline_todo(a: &mut App, r: &mut Renderer) {
    r.round_rect(196.0, 32.0, 182.0, 96.0, 18.0, 0xff17171c, None);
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
            0xff242428,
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
        r.text(&editor.error, 44.0, 79.0, 148.0, 9.0, false, RED);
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
    r.rect(251.0, 15.0, 1.0, 108.0, 0xff25252b);
    if a.media.lyrics.is_empty() {
        r.text(&a.media.lyric_status, 265.0, 47.0, 233.0, 12.0, false, DIM);
        a.hits.push(Hit {
            x: r.ox + 263.0,
            y: 10.0,
            w: 240.0,
            h: 115.0,
            action: Action::ToggleLyrics,
        });
        return;
    }
    let current = a
        .media
        .lyrics
        .iter()
        .rposition(|l| l.millis <= a.media.position())
        .unwrap_or(0);
    let start = (current as i32 - 1 + a.lyric_scroll).max(0) as usize;
    for row in 0..4 {
        let i = start + row;
        if i >= a.media.lyrics.len() {
            break;
        }
        r.text(
            &a.media.lyrics[i].text,
            265.0,
            15.0 + row as f32 * 29.0,
            230.0,
            15.0,
            true,
            if i == current { WHITE } else { 0xff686876 },
        );
        a.hits.push(Hit {
            x: r.ox + 263.0,
            y: 12.0 + row as f32 * 29.0,
            w: 236.0,
            h: 28.0,
            action: Action::Lyric(i),
        });
    }
}
