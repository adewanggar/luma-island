//! Offline promotional capture from the production renderer (debug builds only).
//! Isolated example data, no desktop pixels, no injected OS input and no live clipboard.
use crate::*;
use std::{
    fs,
    io::Write,
    os::windows::process::CommandExt,
    process::{Command, Stdio},
};
const FPS: usize = 60;
const SECONDS: usize = 95;
const WIDTH: usize = 1280;
const HEIGHT: usize = 600;

pub unsafe fn export(destination: &str) -> Result<(), String> {
    let out = PathBuf::from(destination);
    if out.exists() {
        return Err("Use a new export directory".into());
    }
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let root = out.join("demo-profile");
    fs::create_dir_all(root.join("clipboard")).map_err(|e| e.to_string())?;
    fs::create_dir_all(root.join("files")).map_err(|e| e.to_string())?;
    std::env::set_var("LUMA_DATA", &root);
    std::env::remove_var("LUMA_SYNTHETIC_INPUT");
    let now = Local::now();
    let mut state = State::default();
    state.water_reminders = false;
    state.context_aware = true;
    state.todos = vec![
        Todo {
            title: "Plan the next small thing".into(),
            ..Default::default()
        },
        Todo {
            title: "Make space for a good idea".into(),
            ..Default::default()
        },
    ];
    fs::write(
        root.join("files/Ideas.txt"),
        "A little space for your next idea.\n",
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        root.join("files/Launch artwork.png"),
        include_bytes!("../../assets/luma-artwork.png"),
    )
    .map_err(|e| e.to_string())?;
    state.shelf = vec![
        root.join("files/Ideas.txt").to_string_lossy().into(),
        root.join("files/Launch artwork.png")
            .to_string_lossy()
            .into(),
    ];
    fs::write(
        root.join("state.json"),
        serde_json::to_vec_pretty(&state).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    let clips = serde_json::json!({"Enabled":true,"RetentionHours":168,"Entries":[
        {"Id":"0000000000000001","Kind":"text","Text":"A little light for your desktop.","At":now,"Pinned":true,"Width":0,"Height":0},
        {"Id":"0000000000000002","Kind":"link","Text":"https://github.com/adewanggar/luma-island","At":now,"Pinned":false,"Width":0,"Height":0},
        {"Id":"0000000000000003","Kind":"image","Text":"","At":now,"Pinned":false,"Width":256,"Height":256}]});
    fs::write(
        root.join("clipboard/history.json"),
        serde_json::to_vec(&clips).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        root.join("clipboard/0000000000000003.png"),
        include_bytes!("../../assets/luma-artwork.png"),
    )
    .map_err(|e| e.to_string())?;
    let mut a = App::new(null_mut(), 2.0, true)?;
    a.media = MediaState {
        title: "A Little Light".into(),
        artist: "Luma Studio - demo track".into(),
        available: true,
        duration: 185000,
        position: 42000,
        playing: false,
        ..Default::default()
    };
    a.overview.calendar.upsert(agenda::Event::from_local(
        "Create something good",
        now.date_naive(),
        chrono::NaiveTime::from_hms_opt(15, 0, 0),
    )?)?;
    let monitor = system_monitor::Worker::start(0)?;
    let _ = monitor.tx.send(system_monitor::Command::Visible(true));
    let weather_worker = weather::Worker::start(0, root.clone())?;
    weather_worker.search("Bandung");
    let mut cities = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(25);
    while Instant::now() < deadline {
        match weather_worker.rx.recv_timeout(Duration::from_millis(100)) {
            Ok(weather::Event::Search { results, .. }) => {
                cities = results;
                break;
            }
            _ => {}
        }
    }
    let selected = cities.iter().find(|c| c.country_code == "ID").cloned();
    if let Some(city) = &selected {
        weather_worker.select(city.clone());
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            if let Ok(weather::Event::Snapshot(snapshot)) =
                weather_worker.rx.recv_timeout(Duration::from_millis(100))
            {
                a.overview.weather = snapshot;
                if a.overview.weather.forecast.is_some() {
                    break;
                }
            }
        }
    }
    a.overview.worker = None;
    let log = fs::File::create(out.join("native-encoder.log")).map_err(|e| e.to_string())?;
    let mut encoder = Command::new("ffmpeg.exe")
        .args([
            "-hide_banner",
            "-loglevel",
            "warning",
            "-f",
            "rawvideo",
            "-pixel_format",
            "bgra",
            "-video_size",
            "1280x600",
            "-framerate",
            "60",
            "-i",
            "pipe:0",
            "-an",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "16",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            "-y",
        ])
        .arg(out.join("Luma-native-master-60fps.mp4"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log))
        .creation_flags(0x08000000)
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut stream = encoder.stdin.take().unwrap();
    let mut frame = vec![0u8; WIDTH * HEIGHT * 4];
    let mut shape_at = 0.0f32;
    let mut slide_at = 0.0f32;
    let mut hover_at = 0.0f32;
    let mut eye_at: Option<f32> = None;
    let mut pointer = (420.0f32, 205.0f32);
    let mut target = pointer;
    let mut click_at = -1.0f32;
    let mut scheduled: Vec<(usize, &str, f32, f32)> = vec![
        (60, "eyes", 420., 205.),
        (318, "hover", 320., 15.),
        (420, "music", 320., 128.),
        (600, "focus", 460., 74.),
        (660, "focus-start", 464., 70.),
        (840, "water", 454., 77.),
        (960, "drink", 453., 110.),
        (1020, "water-settings", 448., 145.),
        (1200, "water-close", 420., 142.),
        (1260, "shelf", 460., 74.),
        (1440, "tasks", 460., 74.),
        (1500, "task-add", 168., 104.),
        (1560, "task-type", 376., 52.),
        (1740, "task-save", 420., 104.),
        (1800, "clipboard", 460., 74.),
        (1890, "pin", 436., 82.),
        (2040, "capture", 460., 74.),
        (2160, "record-indicator", 240., 94.),
        (2220, "record-close", 420., 205.),
        (2280, "record-open", 320., 15.),
        (2340, "record-stop", 408., 117.),
        (2400, "system", 460., 74.),
        (2640, "daily", 575., 75.),
        (2760, "agenda-add", 349., 230.),
        (2820, "agenda-type", 230., 101.),
        (2940, "agenda-save", 518., 236.),
        (3000, "city", 152., 44.),
        (3120, "city-results", 250., 132.),
        (3180, "city-select", 250., 132.),
        (3240, "settings", 552., 258.),
        (3420, "features", 209., 57.),
        (3600, "context", 320., 57.),
        (3720, "clip-settings", 430., 57.),
        (3840, "appearance", 540., 57.),
        (3960, "lilac", 462., 138.),
        (4080, "rose", 534., 138.),
        (4200, "sky", 390., 138.),
        (4320, "hex", 488., 213.),
        (4440, "save-theme", 552., 259.),
        (4560, "close-settings", 464., 259.),
        (4620, "eyes", 420., 205.),
        (4860, "launcher", 320., 15.),
        (4920, "launcher-type", 300., 33.),
        (5100, "launcher-close", 420., 205.),
        (5160, "usb", 420., 205.),
        (5340, "usb-close", 420., 205.),
        (5400, "eyes", 420., 205.),
    ];
    let swipe_names = [
        "focus",
        "water",
        "shelf",
        "tasks",
        "clipboard",
        "capture",
        "system",
        "daily",
    ];
    let ready: Vec<_> = scheduled
        .iter_mut()
        .filter_map(|(frame, event, x, y)| {
            if swipe_names.contains(event) {
                *x = 205.0;
                *y = 80.0;
                Some((*frame - 30, "swipe-ready", 450.0, 80.0))
            } else {
                None
            }
        })
        .collect();
    scheduled.extend(ready);
    scheduled.sort_by_key(|e| e.0);
    scheduled.reverse();
    for index in 0..FPS * SECONDS {
        let t = index as f32 / FPS as f32;
        while scheduled.last().is_some_and(|s| s.0 == index) {
            let (_, event, x, y) = scheduled.pop().unwrap();
            target = (x, y);
            click_at = t;
            let old_shape = a.open_anim.map(|m| m.start);
            let old_slide = a.transition.as_ref().map(|m| m.start);
            match event {
                "eyes" => {
                    a.hover = false;
                    eye_at = Some(t);
                    a.eyes.due = Instant::now() + Duration::from_secs(3600);
                }
                "hover" => {
                    eye_at = None;
                    a.hover = true;
                    a.open();
                }
                "music" => {
                    a.media.playing = true;
                    a.set_button_hover(Some(Action::MediaPlay));
                }
                "focus" => {
                    a.set_button_hover(None);
                    a.navigate(1, 1);
                }
                "focus-start" => {
                    a.focus.toggle();
                    a.set_button_hover(Some(Action::FocusToggle));
                }
                "water" => {
                    a.set_button_hover(None);
                    a.navigate(2, 1);
                }
                "drink" => {
                    a.state.drink();
                    a.set_button_hover(Some(Action::Drink));
                }
                "water-settings" => {
                    a.set_button_hover(None);
                    water::open(&mut a);
                }
                "water-close" => water::close(&mut a),
                "shelf" => a.navigate(3, 1),
                "tasks" => a.navigate(4, 1),
                "task-add" => todo::begin(&mut a, None),
                "task-type" => {
                    if let Some(e) = &mut a.todo_editor {
                        e.fields[0] = todo::TextField::new("Launch a little brighter");
                    }
                }
                "task-save" => todo::save(&mut a),
                "clipboard" => a.navigate(5, 1),
                "pin" => {
                    if let Some(e) = a.clipboard.index.entries.get_mut(1) {
                        e.pinned = true;
                    }
                }
                "capture" => a.navigate(6, 1),
                "record-indicator" => a.capture.preview_recording(0),
                "record-close" => {
                    a.hover = false;
                    a.collapse();
                }
                "record-open" => {
                    a.hover = true;
                    a.open();
                }
                "record-stop" => a.capture.shutdown(),
                "system" => a.navigate(7, 1),
                "daily" => a.navigate(8, 1),
                "agenda-add" => overview::add(&mut a),
                "agenda-type" => {
                    if let Some(e) = &mut a.overview.editor {
                        e.fields[0] = todo::TextField::new("Share something you made");
                        e.fields[1] = todo::TextField::new("16:30");
                    }
                }
                "agenda-save" => overview::save(&mut a),
                "city" => {
                    overview::city(&mut a);
                    if let Some(e) = &mut a.overview.query {
                        e.fields[0] = todo::TextField::new("Bandung");
                    }
                }
                "city-results" => {
                    a.overview.results = cities.iter().take(4).cloned().collect();
                    a.overview.search_status.clear();
                }
                "city-select" => overview::cancel(&mut a),
                "settings" => settings::open(&mut a),
                "features" => settings::tab(&mut a, 1),
                "context" => settings::tab(&mut a, 2),
                "clip-settings" => settings::tab(&mut a, 3),
                "appearance" => settings::tab(&mut a, 4),
                "lilac" => settings::color(&mut a, 2),
                "rose" => settings::color(&mut a, 3),
                "sky" => settings::color(&mut a, 1),
                "hex" => {
                    settings::hex_focus(&mut a);
                    for c in "F0AE78".encode_utf16() {
                        settings::character(&mut a, c);
                    }
                }
                "save-theme" => settings::save(&mut a),
                "close-settings" => {
                    settings::close(&mut a);
                    a.hover = false;
                }
                "launcher" => {
                    eye_at = None;
                    a.launcher_worker = Some(launcher::Worker::start(
                        0,
                        vec![root.join("files")],
                        vec![],
                        false,
                    ));
                    launcher::open(&mut a);
                }
                "launcher-type" => {
                    for c in ">settings".encode_utf16() {
                        launcher::character(&mut a, c);
                    }
                }
                "launcher-close" => launcher::close(&mut a, false),
                "usb" => {
                    eye_at = None;
                    a.show_peek("USB drive connected", "Luma Demo Drive (E:)", MINT, false);
                }
                "usb-close" => a.dismiss_peek(),
                _ => {}
            }
            if a.open_anim.map(|m| m.start) != old_shape && a.open_anim.is_some() {
                shape_at = t;
            }
            if a.transition.as_ref().map(|m| m.start) != old_slide && a.transition.is_some() {
                slide_at = t;
            }
            hover_at = t;
        }
        let now = Instant::now();
        if let Some(m) = &mut a.open_anim {
            m.start = now - Duration::from_secs_f32((t - shape_at).max(0.0));
        }
        if let Some(m) = &mut a.transition {
            m.start = now - Duration::from_secs_f32((t - slide_at).max(0.0));
        }
        if let Some(start) = eye_at {
            a.eyes.start = Some(now - Duration::from_secs_f32((t - start + 0.2).max(0.0)));
        }
        for (_, _, _, start) in &mut a.hover_buttons {
            *start = now - Duration::from_secs_f32((t - hover_at).max(0.0));
        }
        a.visualizer_started = now - Duration::from_secs_f32(t);
        a.media.sampled = now;
        a.media.position = 42000 + (t * 1000.0) as u64;
        if let Some(s) = &mut a.settings {
            s.preview_start = now - Duration::from_secs_f32((t - 64.0).max(0.0));
        }
        if (36.0..39.0).contains(&t) {
            a.capture.preview_recording((t - 36.0) as u64);
        }
        while let Ok(s) = monitor.rx.try_recv() {
            a.monitor = s;
        }
        if a.launcher.is_some() {
            launcher::poll(&mut a);
        }
        if a.peek.is_some() {
            a.peek.as_mut().unwrap().until = now + Duration::from_secs(30);
        }
        if (26.0..28.6).contains(&t) {
            if let Some(e) = &mut a.todo_editor {
                let text: String = "Launch a little brighter"
                    .chars()
                    .take(((t - 26.0) * 12.0) as usize)
                    .collect();
                e.fields[0] = todo::TextField::new(&text);
            }
        }
        a.animation_tick();
        pointer = target;
        if let Some((frame, _, x, y)) = scheduled.last() {
            let time = *frame as f32 / FPS as f32;
            if time - t <= 0.3 {
                let u = (1.0 - (time - t) / 0.3).clamp(0.0, 1.0);
                let u = u * u * (3.0 - 2.0 * u);
                pointer = (
                    target.0 + (*x - target.0) * u,
                    target.1 + (*y - target.1) * u,
                );
            }
        }
        let r = a.renderer.as_mut().unwrap();
        r.ox = 0.0;
        r.oy = 0.0;
        r.theme_enabled = false;
        if (5.0..76.6).contains(&t) || (81.0..85.5).contains(&t) {
            let (x, y) = pointer;
            r.triangle([(x, y), (x + 2., y + 15.), (x + 11., y + 10.)], 0xffffffff);
            r.line(x, y, x + 2., y + 15., 0xff17212e, 0.8);
            r.line(x, y, x + 11., y + 10., 0xff17212e, 0.8);
            if (click_at..click_at + 0.3).contains(&t) {
                let progress = (t - click_at) / 0.3;
                r.ring(
                    x + 3.,
                    y + 5.,
                    7. + progress * 9.,
                    1.,
                    ((130. * (1. - progress)) as u32) << 24 | 0xffffff,
                    1.,
                    false,
                );
            }
        }
        r.present(null_mut(), 0);
        let pixels = std::slice::from_raw_parts(r.pixels, WIDTH * HEIGHT * 4);
        for (dst, src) in frame.chunks_exact_mut(4).zip(pixels.chunks_exact(4)) {
            let a = 255 - src[3] as u32;
            for (i, bg) in [38u32, 29, 22].iter().enumerate() {
                dst[i] = (src[i] as u32 + bg * a / 255).min(255) as u8;
            }
            dst[3] = 255;
        }
        stream.write_all(&frame).map_err(|e| e.to_string())?;
        if [
            360, 780, 1140, 1590, 1950, 2220, 2520, 2730, 2880, 3090, 3900, 4020, 4140, 4380, 4500,
            4710, 5010, 5280, 5520,
        ]
        .contains(&index)
        {
            r.save_png(&out.join(format!("frame-{index:04}.png")))?;
        }
        if index % 300 == 0 {
            println!("Rendered {:>2}/{} seconds", index / FPS, SECONDS);
        }
    }
    drop(stream);
    if !encoder.wait().map_err(|e| e.to_string())?.success() {
        return Err("Native video encoder failed".into());
    }
    fs::write(out.join("capture-notes.txt"),"60fps offline capture of Luma's production native renderer. Example media/tasks/files/clipboard/agenda. Weather queried from Open-Meteo; system readings from native Windows counters. Recording indicator and USB event are staged UI demonstrations. No desktop pixels, user clipboard, microphone input or personal profile were recorded. The cursor is choreographed.\n").map_err(|e|e.to_string())?;
    println!("EXPORT {}", out.display());
    Ok(())
}
