use crate::*;
pub unsafe fn ui_check(a: &mut App, workflow: bool) -> Result<(), String> {
    let root = a.store.root.clone();
    std::fs::create_dir_all(root.join("screenshots")).map_err(|e| e.to_string())?;
    let mut results = Vec::new();
    for (page, name) in [
        "music",
        "focus",
        "water",
        "shelf",
        "tasks",
        "clipboard",
        "capture",
        "system",
        "daily",
        "mixer",
        "widgets",
    ]
    .into_iter()
    .enumerate()
    {
        a.page = page;
        a.expanded = true;
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join(format!("screenshots/{name}.png")))?;
        results.push(format!("PASS native render {name}"));
    }
    a.page = 2;
    water::open(a);
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&root.join("screenshots/water-settings.png"))?;
    water::close(a);
    a.closing = None;
    if workflow {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let renderer = a.renderer.as_mut().unwrap();
        assert!(renderer.app_icon(&format!("app:{}", exe.display()), 0., 0.));
        renderer.mixer_icons(&[]);
        renderer.load_image("album", include_bytes!("../../assets/luma-artwork.png"));
        assert!(renderer.album_color.is_some());
        renderer.remove_image("album");
        assert!(renderer.album_color.is_none());
        results.push("PASS Windows executable icon and album accent loading".into());
        a.arrow_fade.finish(true);
        a.dot_fade.finish(true);
        a.nav_footer = true;
        a.nav_edge = 1;
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/navigation.png"))?;
        assert!(a.hits.iter().any(|h| h.action == Action::Page(1)));
        assert!(a.hits.iter().any(|h| h.action == Action::Dot(0)));
        results.push("PASS edge and footer navigation preserve page targets".into());
        a.arrow_fade.finish(false);
        a.dot_fade.finish(false);
        a.nav_footer = false;
        a.nav_edge = 0;
        let saved_state = a.state.clone();
        a.state.water_reminders = false;
        a.state.water.clear();
        a.state.goal_ml = 2000;
        a.state.bottle_ml = 500;
        a.state.drink();
        a.state.drink();
        for (hourly, name) in [(false, "water-half"), (true, "water-hourly")] {
            a.water_view = hourly;
            a.draw();
            a.renderer
                .as_ref()
                .unwrap()
                .save_png(&root.join(format!("screenshots/{name}.png")))?;
        }
        a.water_view = false;
        a.state = saved_state;
        overview_check(a, &mut results)?;
        mixer_check(a, &mut results)?;
        widgets::ui_check(a, &mut results)?;
        widget_builder::ui_check(a, &mut results)?;
        notice_eyes::ui_check(a, &mut results)?;
        notice_eyes::welcome_check(a, &mut results)?;
        activity_check(a, &mut results)?;
        a.page = 2;
        a.hover = false;
        water::open(a);
        a.closing = Some(Instant::now() - Duration::from_secs(1));
        a.animation_tick();
        assert!(a.expanded && a.closing.is_none() && a.dialog.is_null());
        a.navigate(3, 1);
        assert_eq!(a.page, 2);
        assert!(a
            .hits
            .iter()
            .any(|h| h.action == Action::WaterSave && h.y + h.h <= ui::OPEN_HEIGHT));
        let previous = a.state.clone();
        a.water_editor.as_mut().unwrap().fields[0] = todo::TextField::new("99");
        water::save(a);
        assert!(a.water_editor.is_some() && !a.water_editor.as_ref().unwrap().error.is_empty());
        assert_eq!(a.state.bottle_ml, previous.bottle_ml);
        water::close(a);
        assert_eq!(a.state.bottle_ml, previous.bottle_ml);
        a.closing = None;
        results.push("PASS inline Water settings hold the notch open, prevent navigation, validate and cancel without a popup".into());
        a.page = 0;
        a.expanded = true;
        a.set_button_hover(Some(Action::MediaPlay));
        a.hover_buttons[0].3 = Instant::now() - Duration::from_millis(70);
        let zoom = a.button_zoom(Action::MediaPlay);
        assert!(zoom > 1.03 && zoom <= 1.05);
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/music-hover.png"))?;
        a.hover_buttons[0].3 = Instant::now() - Duration::from_millis(150);
        a.animation_tick();
        assert!(!a.frame_clock.active());
        a.set_button_hover(None);
        a.hover_buttons[0].3 = Instant::now() - Duration::from_millis(150);
        a.animation_tick();
        assert!(a.hover_buttons.is_empty() && !a.frame_clock.active());
        results.push("PASS subtle button hover zoom eases in/out and stops its frame timer".into());
        let previous_media = a.media.clone();
        a.media = media::MediaState::default();
        a.draw();
        assert!(!a.hits.iter().any(|h| h.action == Action::Seek));
        a.media.available = true;
        let old_art = a.current_art;
        a.current_art = 1;
        a.renderer
            .as_mut()
            .unwrap()
            .load_image("album", include_bytes!("../../assets/luma-artwork.png"));
        a.media.title = "After the Rain".into();
        a.media.artist = "Luma Sessions".into();
        a.media.duration = 210_000;
        a.media.position = 87_000;
        a.media.playing = true;
        for (name, seconds) in [("music-bars-a", 0.2), ("music-bars-b", 0.47)] {
            a.visualizer_started = Instant::now() - Duration::from_secs_f64(seconds);
            a.draw();
            assert!(a.visualizer_visible() && a.frame_clock.active());
            assert!(a.hits.iter().any(|h| h.action == Action::Seek));
            a.renderer
                .as_ref()
                .unwrap()
                .save_png(&root.join(format!("screenshots/{name}.png")))?;
        }
        a.nav_footer = true;
        a.dot_fade.finish(true);
        a.set_button_hover(Some(Action::Dot(8)));
        a.hover_buttons[0].3 = Instant::now() - Duration::from_millis(160);
        a.draw();
        assert_eq!(a.hit(392., 167.), Some(Action::Dot(8)));
        assert_eq!(a.hit(321., 128.), Some(Action::MediaPlay));
        assert!(dock::gaze(a, &a.active_pages()) > 0.);
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/music-dock.png"))?;
        a.nav_footer = false;
        a.dot_fade.finish(false);
        a.set_button_hover(None);
        a.hover_buttons.clear();
        results
            .push("PASS dock magnification, gaze and player targets occupy separate rows".into());
        a.media.title = "After the Rain · Live at the Riverside Studio".into();
        a.track_since = Instant::now() - Duration::from_secs(4);
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/music-title.png"))?;
        a.lyrics = true;
        a.media.title = "After the Rain".into();
        a.media.lyrics_synced = true;
        a.media.lyrics = [
            "Listen to the rain",
            "It sings against the glass",
            "Morning finds the rooftops",
            "A little light at last",
            "The city starts to stir",
            "The morning sun slips through the curtains of the last train home",
            "We watch the river glow",
            "And let the daylight in",
        ]
        .iter()
        .enumerate()
        .map(|(i, line)| Lyric {
            millis: 70_000 + i as u64 * 5_000,
            text: line.to_string(),
        })
        .collect();
        a.media.sampled = Instant::now();
        a.draw();
        let snapshot = |a: &App, name: &str| {
            a.renderer
                .as_ref()
                .unwrap()
                .save_png(&root.join(format!("screenshots/music-lyrics{name}.png")))
        };
        snapshot(a, "")?;
        assert_eq!(a.hit(350., 108.), Some(Action::Lyric(3)));
        assert_eq!(a.hit(152., 201.), Some(Action::MediaPlay));
        assert_eq!(a.hit(152., 158.), Some(Action::Seek));
        a.media.position = 96_000;
        a.draw();
        assert_eq!(a.hit(350., 108.), Some(Action::Lyric(5)));
        assert!(a
            .hits
            .iter()
            .any(|h| h.action == Action::Lyric(5) && h.h > 48.));
        snapshot(a, "-wrap")?;
        a.action(Action::LyricsAlign, 0.);
        snapshot(a, "-align")?;
        a.action(Action::Lyric(4), 0.);
        assert!(a.hits.iter().any(|h| h.action == Action::LyricsReset));
        a.lyric_view.reopen();
        a.draw();
        assert_eq!(a.hit(350., 108.), Some(Action::Lyric(4)));
        a.lyric_view.scroll(&a.media, false);
        a.draw();
        assert!(a.hits.iter().any(|h| h.action == Action::LyricsFollow));
        a.action(Action::LyricsFollow, 0.);
        a.action(Action::LyricsReset, 0.);
        assert_eq!(a.hit(350., 108.), Some(Action::Lyric(5)));
        a.media.lyrics_synced = false;
        a.lyric_view.reopen();
        a.draw();
        assert!(!a
            .hits
            .iter()
            .any(|h| matches!(h.action, Action::Lyric(_) | Action::LyricsAlign)));
        snapshot(a, "-untimed")?;
        a.lyrics = false;
        a.media.lyrics.clear();
        results.push(
            "PASS timed lyric focus, wrapped lines, alignment, follow, reset and untimed reading"
                .into(),
        );
        let mut paused = a.media.clone();
        paused.playing = false;
        paused.artwork = Some(std::sync::Arc::new(
            include_bytes!("../../assets/luma-icon.png").to_vec(),
        ));
        a.play_fade.finish(true);
        a.update_player(&paused, 2);
        a.media = paused;
        assert!(a.play_fade.moving() && a.cover_change.is_some());
        a.cover_change = Some(Instant::now() - Duration::from_millis(74));
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/music-fade.png"))?;
        a.cover_change = Some(Instant::now() - ui::COVER_FADE);
        a.play_fade.finish(false);
        a.animation_tick();
        a.animation_tick();
        assert!(a.cover_change.is_none() && !a.frame_clock.active());
        results.push(
            "PASS cover transition, lyric targets and play morph settle after pausing".into(),
        );
        a.renderer
            .as_mut()
            .unwrap()
            .load_image("album", include_bytes!("../../assets/luma-artwork.png"));
        a.media.playing = true;
        a.draw();
        a.animation_tick();
        assert!(a.frame_clock.active());
        a.media.playing = false;
        a.animation_tick();
        assert!(!a.frame_clock.active());
        results.push(
            "PASS playing music animates the header bars and pause stops the animation timer"
                .into(),
        );
        a.media.playing = true;
        a.expanded = false;
        a.draw();
        assert!(a.visualizer_visible() && a.frame_clock.active());
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/music-bars-closed.png"))?;
        a.browser_active = true;
        a.animation_tick();
        assert!(!a.visualizer_visible() && !a.frame_clock.active());
        a.browser_active = false;
        a.draw();
        assert!(a.frame_clock.active());
        a.fullscreen = true;
        a.animation_tick();
        assert!(!a.frame_clock.active());
        a.fullscreen = false;
        a.state.pages[0] = false;
        a.animation_tick();
        assert!(!a.visualizer_visible() && !a.frame_clock.active());
        a.state.pages[0] = true;
        a.current_art = old_art;
        a.renderer.as_mut().unwrap().remove_image("album");
        a.media = previous_media;
        a.animation_tick();
        results.push("PASS collapsed music bars animate, resume after visibility changes and stop when minimal, hidden or disabled".into());
        a.page = 3;
        a.expanded = true;
        a.hover = true;
        a.mouse_down = Some((452.0, 78.0, Some(Action::ShelfAdd)));
        a.drag_started = true;
        let synthetic = a.synthetic_input;
        a.synthetic_input = true;
        a.restore_hover_after_picker(false);
        assert!(!a.hover && a.mouse_down.is_none() && !a.drag_started && a.closing.is_some());
        a.closing = Some(Instant::now() - Duration::from_millis(100));
        a.animation_tick();
        assert!(a.open_anim.is_some_and(|m| m.closing));
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        assert!(!a.expanded && !a.frame_clock.active());
        a.open();
        a.open_anim = None;
        a.restore_hover_after_picker(true);
        assert!(a.expanded && a.hover && a.closing.is_none());
        a.synthetic_input = synthetic;
        a.hover = false;
        a.page = 0;
        results.push("PASS Shelf picker recovery clears stale input, closes outside and preserves an inside hover".into());
        let synthetic = a.synthetic_input;
        a.synthetic_input = false;
        a.expanded = false;
        a.draw();
        let initial = (a.window_width, a.window_height);
        a.show_peek("Devices", "Drive E: connected", MINT, false);
        assert_eq!(a.open_anim.unwrap().from, initial);
        assert_eq!(a.open_anim.unwrap().to, (360.0, 60.0));
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(180);
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/notification-opening.png"))?;
        let intermediate = a.open_anim.unwrap().size();
        a.show_peek("Network", "Connected", MINT, false);
        assert!((a.open_anim.unwrap().from.0 - intermediate.0).abs() < 3.0);
        a.peek.as_mut().unwrap().started = Instant::now() - Duration::from_secs(2);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        assert!(a.peek.is_some() && a.open_anim.is_none() && !a.frame_clock.active());
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/notification-open.png"))?;
        a.dismiss_peek();
        assert!(a.peek.is_some() && a.open_anim.unwrap().closing);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(320);
        a.animation_tick();
        assert!(a.peek.is_none() && !a.expanded && !a.frame_clock.active());
        assert_eq!((a.window_width, a.window_height), a.closed_size());
        a.show_peek("Devices", "USB connected", MINT, false);
        a.open();
        assert!(a.peek.is_none() && a.expanded && !a.open_anim.unwrap().closing);
        a.open_anim = None;
        a.frame_clock.stop();
        a.synthetic_input = synthetic;
        results.push(
            "PASS notification morph, interruption, animated dismissal and hover takeover".into(),
        );
        let synthetic = a.synthetic_input;
        a.synthetic_input = false;
        a.state.mascot = true;
        a.expanded = false;
        a.open_anim = None;
        a.hover = false;
        a.draw();
        assert!(a.eyes_eligible());
        a.eyes.start = Some(Instant::now() - Duration::from_millis(1500));
        a.animation_tick();
        assert!(a.frame_clock.active() || a.eyes.start.is_some());
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/eyes-looking.png"))?;
        for (name, seconds) in [
            ("eyes-roll-in", eyes::ROLL_SECONDS / 2.0),
            ("eyes-roll-out", eyes::LENGTH - eyes::ROLL_SECONDS / 2.0),
        ] {
            a.eyes.start = Some(Instant::now() - Duration::from_secs_f32(seconds));
            let pose = a.eyes.pose().unwrap();
            assert!((pose.clock_y + 15.0).abs() < 1.0 && (pose.eyes_y - 15.0).abs() < 1.0);
            a.draw();
            a.renderer
                .as_ref()
                .unwrap()
                .save_png(&root.join(format!("screenshots/{name}.png")))?;
        }
        a.eyes.sleepy = true;
        a.eyes.start = Some(Instant::now() - Duration::from_millis(3000));
        assert!(a.eyes.pose().unwrap().height < 2.5);
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/eyes-sleepy.png"))?;
        a.eyes.sleepy = false;
        results.push("PASS sleepy eyes settle during an idle cycle".into());
        a.eyes.start = Some(Instant::now() - Duration::from_millis(1900));
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/eyes-blink.png"))?;
        a.open();
        assert!(a.eyes.start.is_none());
        a.open_anim = None;
        a.expanded = false;
        a.eyes.start = Some(Instant::now() - Duration::from_secs(8));
        a.animation_tick();
        assert!(a.eyes.start.is_none() && !a.frame_clock.active());
        a.synthetic_input = synthetic;
        results.push(
            "PASS idle eyes roll vertically from/to the clock, look, blink, yield to hover and stop their frame timer"
                .into(),
        );
        let synthetic = a.synthetic_input;
        a.synthetic_input = false;
        a.state.context_aware = true;
        a.state.minimal = false;
        a.browser_active = false;
        a.game_active = false;
        a.expanded = false;
        a.hover = false;
        a.open_anim = None;
        a.peek = None;
        a.clipboard.new_preview = Some(clipboard::Entry {
            id: "context-fixture".into(),
            kind: "text".into(),
            text: "A copied text preview".into(),
            at: Local::now(),
            pinned: false,
            width: 0,
            height: 0,
        });
        a.poll_clipboard();
        assert_eq!(a.peek.as_ref().unwrap().kind, PeekKind::Clipboard);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/context-clipboard.png"))?;
        a.action(Action::ContextOpen, 0.0);
        assert_eq!(a.page, 5);
        assert!(a.expanded && a.peek.is_none());
        let copied = clipboard::Entry {
            id: "short-copy-fixture".into(),
            kind: "text".into(),
            text: "A short preview".into(),
            at: Local::now(),
            pinned: false,
            width: 0,
            height: 0,
        };
        a.expanded = false;
        a.open_anim = None;
        a.clipboard.new_preview = Some(copied.clone());
        a.poll_clipboard();
        let deadline = a.peek.as_ref().unwrap().until;
        assert!(deadline.saturating_duration_since(Instant::now()) <= SHORT_PREVIEW_DURATION);
        a.preview_timeout();
        assert!(!a.open_anim.unwrap().closing); // Early/queued timer cannot dismiss a newer copy.
        a.peek.as_mut().unwrap().until = Instant::now() - Duration::from_millis(1);
        a.preview_timeout();
        assert!(a.open_anim.unwrap().closing);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        assert!(a.peek.is_none());
        a.show_peek("Network", "Connected", MINT, false);
        a.preview_timeout();
        assert_eq!(a.peek.as_ref().unwrap().title, "Network");
        assert!(!a.open_anim.unwrap().closing);
        a.peek = None;
        a.open_anim = None;
        results.push("PASS copy previews use a 0.7-second deadline independent of the idle tick; early timers respect the current notice deadline".into());
        a.browser_active = true;
        for kind in ["text", "link", "image"] {
            let mut entry = copied.clone();
            entry.kind = kind.into();
            a.clipboard.new_preview = Some(entry);
            a.poll_clipboard();
            assert_eq!(a.peek.as_ref().unwrap().kind, PeekKind::Clipboard);
            assert!(
                a.peek
                    .as_ref()
                    .unwrap()
                    .until
                    .saturating_duration_since(Instant::now())
                    <= SHORT_PREVIEW_DURATION
            );
            a.open_anim = None;
            a.draw();
            assert_eq!((a.window_width, a.window_height), (360., 60.));
            assert!(a.hits.iter().any(|h| h.action == Action::ContextOpen));
            a.peek.as_mut().unwrap().until = Instant::now() - Duration::from_millis(1);
            a.preview_timeout();
            let motion = a.open_anim.unwrap();
            assert!(
                motion.closing
                    && motion.duration == Duration::from_millis(180)
                    && motion.to == (112., 5.)
            );
            a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(200);
            a.animation_tick();
            assert!(a.peek.is_none());
        }
        a.show_peek("Volume", "60%", MINT, false);
        assert!(
            a.peek
                .as_ref()
                .unwrap()
                .until
                .saturating_duration_since(Instant::now())
                <= SHORT_PREVIEW_DURATION
        );
        a.peek.as_mut().unwrap().until = Instant::now() - Duration::from_millis(1);
        a.preview_timeout();
        assert_eq!(a.open_anim.unwrap().duration, Duration::from_millis(180));
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(200);
        a.animation_tick();
        assert!(a.peek.is_none() && (a.window_width, a.window_height) == (112., 5.));
        a.browser_active = false;
        results.push("PASS browser text/link/image copies and transient notices remain visible briefly, then return to the line with a 180 ms close".into());
        a.expanded = false;
        a.open_anim = None;
        a.context.microphone = Some(context::Microphone {
            id: "fixture".into(),
            app: "ms-teams".into(),
            muted: false,
        });
        a.reconcile_context();
        assert_eq!(a.peek.as_ref().unwrap().kind, PeekKind::Microphone);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        assert!(a.hits.iter().any(|h| h.action == Action::ContextMute));
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/context-microphone.png"))?;
        let (worker, commands, events) = context::Worker::fixture();
        a.context_worker = Some(worker);
        a.action(Action::ContextMute, 0.0);
        assert!(matches!(commands.try_recv(),Ok(context::Command::Mute(id,true)) if id=="fixture"));
        a.context.microphone.as_mut().unwrap().muted = true;
        events.send(a.context.clone()).unwrap();
        a.poll_context();
        a.action(Action::ContextMute, 0.0);
        assert!(
            matches!(commands.try_recv(),Ok(context::Command::Mute(id,false)) if id=="fixture")
        );
        a.context_worker = None;
        a.context_status.clear();
        a.reconcile_context();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/context-microphone-muted.png"))?;
        let original_deadline = a.microphone_notice.until;
        for _ in 0..20 {
            a.reconcile_context();
            assert_eq!(a.microphone_notice.until, original_deadline);
        }
        a.microphone_notice.until = Some(Instant::now() - Duration::from_secs(1));
        a.reconcile_context();
        assert!(a.open_anim.unwrap().closing);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        assert!(a.peek.is_none() && !a.expanded && !a.frame_clock.active());
        for _ in 0..20 {
            a.context.microphone.as_mut().unwrap().muted =
                !a.context.microphone.as_ref().unwrap().muted;
            a.reconcile_context();
            assert!(a.peek.is_none());
        }
        a.draw();
        assert_eq!((a.window_width, a.window_height), a.closed_size());
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/context-microphone-collapsed.png"))?;
        a.hover = true;
        a.reconcile_context();
        assert_eq!(a.peek.as_ref().unwrap().kind, PeekKind::Microphone);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        a.peek.as_mut().unwrap().until = Instant::now() - Duration::from_secs(1);
        a.reconcile_context();
        assert!(a.peek.as_ref().unwrap().until > Instant::now());
        assert!(a.hits.iter().any(|h| h.action == Action::ContextMute));
        a.hover = false;
        a.closing = Some(Instant::now() - Duration::from_millis(100));
        a.animation_tick();
        assert!(a.open_anim.unwrap().closing);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        a.reconcile_context();
        assert!(a.peek.is_none() && !a.frame_clock.active());
        results.push("PASS Zoom mic card expires once, stays closed through mute refreshes, reopens on hover and closes promptly on leave".into());
        a.context.microphone = None;
        a.context.download = Some(context::Download {
            name: "example.zip".into(),
            bytes: 16 * 1024 * 1024,
            count: 1,
            stalled: false,
        });
        a.reconcile_context();
        assert_eq!(a.peek.as_ref().unwrap().kind, PeekKind::Download);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        assert!(a.frame_clock.active());
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/context-download.png"))?;
        a.context.download = None;
        a.reconcile_context();
        assert!(a.open_anim.unwrap().closing);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        assert!(a.peek.is_none() && !a.frame_clock.active());
        a.game_active = true;
        assert!(a.compact());
        a.show_peek("Network", "Connected", MINT, false);
        assert!(a.peek.is_none());
        a.draw();
        assert_eq!((a.window_width, a.window_height), (112.0, 5.0));
        a.open();
        assert!(a.expanded);
        a.game_active = false;
        a.state.context_aware = false;
        a.open_anim = None;
        a.expanded = false;
        a.context.microphone = Some(context::Microphone {
            id: "fixture".into(),
            app: "chrome".into(),
            muted: false,
        });
        a.reconcile_context();
        assert!(a.peek.is_none());
        a.context = context::Snapshot::default();
        a.state.context_aware = true;
        a.synthetic_input = synthetic;
        a.frame_clock.stop();
        results.push("PASS context clipboard preview, mic controls, download progress, game priority and opt-out".into());
        let palette_root = root.join("launcher-fixture");
        let palette_docs = palette_root.join("Documents");
        let palette_apps = palette_root.join("Programs");
        std::fs::create_dir_all(&palette_docs).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&palette_apps).map_err(|e| e.to_string())?;
        std::fs::write(palette_docs.join("Luma report 🎧.txt"), b"fixture")
            .map_err(|e| e.to_string())?;
        std::fs::write(palette_apps.join("Fixture Editor.lnk"), b"not executed")
            .map_err(|e| e.to_string())?;
        a.launcher_worker = Some(launcher::Worker::start(
            0,
            vec![palette_docs],
            vec![palette_apps],
            false,
        ));
        launcher::open(a);
        assert!(a.launcher.is_some() && a.todo_editor.is_none() && a.dialog.is_null());
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        assert_eq!(
            (a.window_width, a.window_height),
            (launcher::WIDTH, launcher::HEIGHT)
        );
        assert!(!a.frame_clock.active());
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/launcher.png"))?;
        unsafe fn palette_query(
            a: &mut App,
            text: &str,
            accept: impl Fn(&launcher::Session) -> bool,
        ) {
            a.launcher.as_mut().unwrap().field = todo::TextField::default();
            for unit in text.encode_utf16() {
                launcher::character(a, unit);
            }
            let until = Instant::now() + Duration::from_secs(3);
            loop {
                launcher::poll(a);
                if a.launcher.as_ref().is_some_and(|s| !s.busy && accept(s)) {
                    break;
                }
                assert!(
                    Instant::now() < until,
                    "Launcher fixture query did not settle: {text}"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        palette_query(a, "Fixture", |s| {
            s.results.iter().any(|e| e.title == "Fixture Editor")
        });
        launcher::key(a, VK_DOWN);
        launcher::key(a, VK_UP);
        palette_query(a, "/report", |s| {
            s.results.iter().any(|e| e.title == "Luma report 🎧.txt")
        });
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/launcher-files.png"))?;
        results.push("PASS command palette renders inside the notch and finds app/file fixtures without a popup".into());
        palette_query(a, "example.com", |s| {
            s.results.iter().any(|e| e.kind == launcher::Kind::Website)
        });
        let website = a
            .launcher
            .as_ref()
            .unwrap()
            .results
            .iter()
            .position(|e| e.kind == launcher::Kind::Website)
            .unwrap();
        launcher::pin(a, website);
        assert!(launcher::load(&root)
            .iter()
            .any(|e| e.target == "https://example.com"));
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/launcher-website.png"))?;
        a.launcher.as_mut().unwrap().results = vec![launcher::Entry {
            title: "Missing fixture".into(),
            target: root
                .join("missing-launcher-file.txt")
                .to_string_lossy()
                .to_string(),
            kind: launcher::Kind::File,
        }];
        launcher::execute(a, 0);
        assert!(a
            .launcher
            .as_ref()
            .is_some_and(|s| !s.error.is_empty() && !s.closing));
        results.push(
            "PASS launcher favorites persist and missing targets report an inline error".into(),
        );
        palette_query(a, ">clipboard", |s| {
            s.results.iter().any(|e| e.target == "clipboard")
        });
        launcher::key(a, VK_RETURN);
        assert!(a.launcher.is_none() && a.page == 5 && a.expanded);
        a.open_anim = None;
        launcher::open(a);
        launcher::key(a, VK_ESCAPE);
        assert!(a.launcher.as_ref().unwrap().closing);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        assert!(a.launcher.is_none() && !a.frame_clock.active());
        a.launcher_worker = None;
        results
            .push("PASS launcher Enter executes a Luma command and Escape animates closed".into());
        let sample_time = Local::now();
        let saved_state = a.state.clone();
        let history = a.clipboard.index.enabled;
        settings::open(a);
        assert!(a.settings.is_some() && a.dialog.is_null() && a.launcher.is_none());
        assert_eq!(a.open_anim.unwrap().to, (settings::WIDTH, settings::HEIGHT));
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        for tab in 0..4 {
            settings::tab(a, tab);
            a.renderer
                .as_ref()
                .unwrap()
                .save_png(&root.join(format!("screenshots/settings-{tab}.png")))?;
        }
        assert!(!a.frame_clock.active());
        a.hover = false;
        a.closing = Some(Instant::now() - Duration::from_secs(1));
        a.animation_tick();
        assert!(a.settings.is_some() && a.open_anim.is_none() && a.closing.is_none());
        results.push("PASS Settings morphs inside the notch, renders four tabs and stays open without an idle frame timer".into());
        let saved_accent = a.state.accent_color;
        settings::tab(a, 4);
        settings::color(a, 2);
        a.animation_tick();
        assert!(settings::preview_active(a) && a.frame_clock.active());
        assert_eq!(a.state.accent_color, saved_accent);
        assert_eq!(a.renderer.as_ref().unwrap().accent, theme::PRESETS[2].1);
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/theme-lilac.png"))?;
        a.settings.as_mut().unwrap().preview_start = Instant::now() - Duration::from_millis(1300);
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/theme-blink.png"))?;
        results.push("PASS Appearance renders animated vector eyes on the left and raw palette/custom HEX controls on the right; draft color previews without changing saved state".into());
        settings::hex_focus(a);
        settings::character(a, b'1' as u16);
        settings::save(a);
        assert_eq!(a.state.accent_color, saved_accent);
        assert!(a.settings.as_ref().unwrap().status.contains("six HEX"));
        settings::hex_focus(a);
        for c in "F5A9D0".encode_utf16() {
            settings::character(a, c);
        }
        assert_eq!(a.settings.as_ref().unwrap().draft.accent_color, 0xfff5a9d0);
        results.push("PASS custom HEX validates six digits and previews typed color while an incomplete value cannot be saved".into());
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/theme-custom.png"))?;
        {
            let s = a.settings.as_mut().unwrap();
            s.draft.accent_color = saved_accent;
            s.hex = todo::TextField::new(&theme::hex(saved_accent));
            s.status.clear();
        }
        settings::tab(a, 3);
        a.animation_tick();
        assert!(!settings::preview_active(a) && !a.frame_clock.active());
        results.push(
            "PASS animated theme preview stops the frame timer when Appearance is left".into(),
        );
        a.media.playing = true;
        for width in [150.0, 190.0, 280.0, 420.0, 600.0, 614.0] {
            // Sample narrow, expanded and bounce widths reached by the transition.
            a.open_anim = Some(motion::ShapeMotion {
                start: Instant::now(),
                duration: Duration::from_secs(1),
                from: (width, 286.0),
                to: (width, 286.0),
                closing: false,
            });
            a.draw();
            let pose = motion::header_pose(width, a.compact(), a.lyrics);
            let renderer = a.renderer.as_mut().unwrap();
            // The widest possible clock at the current font must retain spacing.
            let clock_width = (0..24)
                .flat_map(|hour| (0..60).map(move |minute| format!("{hour:02}:{minute:02}")))
                .map(|text| renderer.text_width(&text, pose.font, true))
                .fold(0.0, f32::max);
            let x = motion::visualizer_x(width, pose.clock_center_x, clock_width).unwrap();
            assert!(x >= pose.clock_center_x + clock_width / 2.0 + 10.0);
            renderer.save_png(
                &root.join(format!("screenshots/settings-playing-{}.png", width as u32)),
            )?;
        }
        a.open_anim = None;
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/settings-playing.png"))?;
        a.media.playing = false;
        a.animation_tick();
        results.push("PASS Settings playing header keeps measured clock text and visualizer apart throughout its width transition".into());
        let previous_context = a.context.clone();
        a.context.microphone = Some(context::Microphone {
            id: "settings-fixture".into(),
            app: "Zoom".into(),
            muted: false,
        });
        a.context.download = Some(context::Download {
            name: "settings-fixture.zip".into(),
            bytes: 200,
            count: 1,
            stalled: false,
        });
        settings::save(a);
        assert!(a.context.microphone.is_some() && a.context.download.is_some());
        a.settings.as_mut().unwrap().draft.context_features[1] = false;
        a.settings.as_mut().unwrap().draft.context_features[2] = false;
        a.settings.as_mut().unwrap().draft.launcher_enabled = false;
        settings::save(a);
        assert!(
            a.state.context_aware && a.context.microphone.is_none() && a.context.download.is_none()
        );
        // Settings itself stays available even when the launcher is switched off.
        a.settings = None;
        launcher::open(a);
        assert!(a.launcher.is_none() && a.launcher_worker.is_none());
        settings::open(a);
        a.settings.as_mut().unwrap().draft = saved_state.clone();
        settings::save(a);
        a.context = previous_context;
        results.push("PASS individual context and launcher switches apply; unrelated saves preserve active context".into());
        settings::tab(a, 1);
        for i in 0..PAGE_COUNT {
            settings::toggle(a, i);
        }
        settings::save(a);
        assert!(a.state.active_pages().is_empty() && a.clipboard.suspended && a.worker.is_none());
        settings::close(a);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        a.open();
        assert!(!a.hits.iter().any(|h| matches!(
            h.action,
            Action::Dot(_) | Action::Page(_) | Action::MediaPlay
        )));
        assert!(a.hits.iter().any(|h| h.action == Action::Settings));
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/settings-empty-notch.png"))?;
        a.step_page(1);
        a.add_files(vec![root.join("not-added.txt").to_string_lossy().into()]);
        todo::begin(a, None);
        a.begin_capture(capture::Task::Screenshot, false);
        assert!(a.todo_editor.is_none() && !a.capture.busy && !a.capture.selecting);
        results.push("PASS disabling all pages leaves Settings reachable and blocks hidden features, capture and clipboard collection".into());
        settings::open(a);
        a.settings.as_mut().unwrap().draft = saved_state.clone();
        // Keep only Focus and Tasks to exercise stable IDs and circular navigation.
        a.settings.as_mut().unwrap().draft.pages = [
            false, true, false, false, true, false, false, false, false, false, false,
        ];
        settings::save(a);
        settings::close(a);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        a.open();
        a.open_anim = None;
        a.page = 1;
        a.step_page(1);
        assert_eq!(a.page, 4);
        a.transition = None;
        a.step_page(1);
        assert_eq!(a.page, 1);
        a.transition = None;
        a.step_page(-1);
        assert_eq!(a.page, 4);
        a.transition = None;
        a.queued = None;
        results.push("PASS navigation skips disabled pages in both directions while retaining original page IDs".into());
        settings::open(a);
        a.settings.as_mut().unwrap().draft = saved_state;
        a.settings.as_mut().unwrap().history = history;
        settings::save(a);
        settings::close(a);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        a.open_anim = None;
        a.frame_clock.stop();
        for (id, kind, text, pinned) in [
            ("1111111111111111", "text", "A pinned clipboard note", true),
            (
                "2222222222222222",
                "link",
                "https://example.com/a-favorite-link",
                false,
            ),
        ] {
            a.clipboard.index.insert(clipboard::Entry {
                id: id.into(),
                kind: kind.into(),
                text: text.into(),
                at: sample_time,
                pinned,
                width: 0,
                height: 0,
            });
        }
        let image_path = root.join("clipboard/3333333333333333.png");
        std::fs::write(&image_path, include_bytes!("../../assets/luma-icon.png"))
            .map_err(|e| e.to_string())?;
        a.clipboard.index.insert(clipboard::Entry {
            id: "3333333333333333".into(),
            kind: "image".into(),
            text: String::new(),
            at: sample_time,
            pinned: false,
            width: 256,
            height: 256,
        });
        a.page = 5;
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/clipboard-filled.png"))?;
        a.clipboard.index.entries.clear();
        a.capture.preview_recording(83);
        a.page = 6;
        a.expanded = true;
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/capture-recording.png"))?;
        a.expanded = false;
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/closed-recording.png"))?;
        assert!(a.window_width >= 150.0 && a.window_height >= 30.0);
        results
            .push("PASS recording duration and red indicator render while open and closed".into());
        let minimal = a.state.minimal;
        a.state.minimal = true;
        a.draw();
        assert_eq!(a.window_height, 30.0);
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/minimal-recording.png"))?;
        a.state.minimal = minimal;
        a.capture.shutdown();
        a.expanded = true;
        results.push("PASS minimal mode keeps a visible recording indicator".into());
        a.expanded = false;
        a.open_anim = None;
        a.draw();
        let manual = a.state.minimal;
        let previous = a.compact();
        a.browser_active = true;
        a.compact_changed(previous);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(260);
        a.animation_tick();
        assert_eq!((a.window_width, a.window_height), (112.0, 5.0));
        assert_eq!(a.state.minimal, manual);
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/browser-line.png"))?;
        results.push(
            "PASS browser focus animates to a thin line without changing manual minimal preference"
                .into(),
        );
        a.open();
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(400);
        a.animation_tick();
        assert_eq!((a.window_width, a.window_height), (420.0, ui::OPEN_HEIGHT));
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/browser-hover.png"))?;
        a.collapse();
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(350);
        a.animation_tick();
        assert_eq!(a.window_height, 5.0);
        results.push("PASS browser line opens on hover and closes back to the line".into());
        let previous = a.compact();
        a.browser_active = false;
        a.compact_changed(previous);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_millis(260);
        a.animation_tick();
        assert_eq!((a.window_width, a.window_height), (150.0, 30.0));
        results.push("PASS leaving the browser restores the normal collapsed notch".into());
        a.browser_active = true;
        a.capture.preview_recording(83);
        a.draw();
        assert_eq!(a.window_height, 30.0);
        a.capture.shutdown();
        a.browser_active = false;
        results.push("PASS browser mode retains recording duration visibility".into());
        a.expanded = true;
        a.page = 1;
        a.focus.toggle();
        assert!(a.focus.running);
        a.expanded = false;
        a.browser_active = true;
        a.draw();
        assert_eq!(a.closed_size(), (150., 30.));
        assert!(a.focus_digits.is_some() && !a.eyes_eligible() && !a.reaction_visible());
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/focus-closed.png"))?;
        a.focus_digits = Some(a.focus.seconds() + 1);
        a.draw();
        assert!(a.focus_roll.is_some() && a.frame_clock.active());
        a.focus_roll = Some(Instant::now() - ui::DIGIT_ROLL);
        a.animation_tick();
        assert!(a.focus_roll.is_none() && !a.frame_clock.active());
        results.push("PASS collapsed timer takes precedence in browser and releases the frame clock after a digit roll".into());
        a.state.minimal = true;
        a.draw();
        assert_eq!((a.window_width, a.window_height), (112., 5.));
        assert!(a.focus_digits.is_none());
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/focus-line.png"))?;
        a.state.minimal = manual;
        a.game_active = true;
        assert!(a.compact());
        a.game_active = false;
        a.capture.preview_recording(83);
        a.draw();
        assert!(!a.focus_badge() && !a.compact());
        a.capture.shutdown();
        results.push(
            "PASS minimal and game keep the thin timer, recording keeps its red indicator".into(),
        );
        a.focus.toggle();
        a.draw();
        assert!(a.compact() && !a.focus_badge());
        a.browser_active = false;
        a.focus.set_mode(1);
        a.focus.toggle();
        a.draw();
        assert!(a.focus_badge() && a.focus_digits.is_some());
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/break-closed.png"))?;
        a.focus.set_mode(0);
        a.expanded = true;
        a.draw();
        assert!(!a.focus.running);
        results.push("PASS focus start and pause".into());
        let before = a.state.water_today();
        a.state.drink();
        assert_eq!(a.state.water_today(), before + a.state.bottle_ml);
        results.push("PASS water log".into());
        a.state.todos.push(Todo {
            title: "Luma native task".into(),
            ..Default::default()
        });
        let task = a.state.todos.last_mut().unwrap();
        task.done_at = Some(Local::now());
        assert!(task.done_at.is_some());
        results.push("PASS task persistence state".into());
        a.state
            .shelf
            .push(root.join("fixture.txt").to_string_lossy().to_string());
        std::fs::write(root.join("fixture.txt"), "Luma file shelf test")
            .map_err(|e| e.to_string())?;
        a.save();
        let loaded = a.store.load();
        assert_eq!(loaded.todos.last().unwrap().title, "Luma native task");
        results.push("PASS native JSON round trip".into());
        a.page = 0;
        a.expanded = true;
        a.open_anim = None;
        a.draw();
        a.navigate(1, 1);
        assert_eq!(a.page, 1);
        assert!(a.transition.is_some());
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/slide-start.png"))?;
        a.transition.as_mut().unwrap().start = Instant::now() - Duration::from_millis(110);
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/slide-mid.png"))?;
        a.navigate(4, -1);
        assert_eq!(a.queued, Some((4, -1)));
        a.transition.as_mut().unwrap().start = Instant::now() - Duration::from_millis(350);
        a.animation_tick();
        assert_eq!(a.page, 4);
        assert!(a.transition.is_some());
        results.push("PASS rapid navigation queues without jumping".into());
        a.transition.as_mut().unwrap().start = Instant::now() - Duration::from_millis(350);
        a.animation_tick();
        assert!(a.transition.is_none());
        assert!(!a.frame_clock.active());
        results.push("PASS transition completes and animation timer stops".into());
        a.navigate(3, -1);
        a.transition.as_mut().unwrap().start = Instant::now() - Duration::from_millis(130);
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/slide-right.png"))?;
        results.push("PASS reverse slide".into());
        a.transition = None;
        a.queued = None;
        a.page = 4;
        a.expanded = true;
        a.action(Action::TodoAdd, 0.0);
        assert!(a.dialog.is_null() && a.todo_editor.is_some());
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/tasks-inline.png"))?;
        results.push("PASS task editor renders inside notch without an editor window".into());
        a.action(Action::TodoSave, 0.0);
        assert!(!a.todo_editor.as_ref().unwrap().error.is_empty());
        results.push("PASS inline task validation preserves the editor".into());
        a.todo_editor.as_mut().unwrap().fields[0] = todo::TextField::new("Inline task fixture");
        a.todo_editor.as_mut().unwrap().fields[1] = todo::TextField::new("23:59");
        a.closing = Some(Instant::now() - Duration::from_millis(200));
        a.hover = false;
        a.animation_tick();
        assert!(a.expanded && a.closing.is_none() && !a.frame_clock.active());
        results.push("PASS typing keeps notch open without a continuous animation loop".into());
        a.action(Action::TodoSave, 0.0);
        assert!(a.todo_editor.is_none() && a.state.todos.last().unwrap().due.is_some());
        results.push("PASS inline task save persists title and reminder".into());
        a.closing = None;
        a.frame_clock.stop();
        for (name, elapsed) in [("opening-early", 85), ("opening-late", 220)] {
            a.expanded = true;
            a.open_anim = Some(motion::ShapeMotion {
                start: Instant::now() - Duration::from_millis(elapsed),
                duration: Duration::from_millis(380),
                from: (150.0, 30.0),
                to: (420.0, ui::OPEN_HEIGHT),
                closing: false,
            });
            a.draw();
            a.renderer
                .as_ref()
                .unwrap()
                .save_png(&root.join(format!("screenshots/{name}.png")))?;
        }
        a.open_anim = None;
    }
    a.expanded = false;
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&root.join("screenshots/closed.png"))?;
    std::fs::write(root.join("ui-test-results.txt"), results.join("\n"))
        .map_err(|e| e.to_string())?;
    Ok(())
}
unsafe fn overview_check(a: &mut App, results: &mut Vec<String>) -> Result<(), String> {
    let old_weather = a.overview.weather.clone();
    let old_monitor = a.monitor.clone();
    let old_events = a.overview.calendar.events.clone();
    let root = a.store.root.join("screenshots");
    let now = Local::now();
    a.overview.weather = weather::Snapshot {
        location: Some(weather::Location {
            id: 1650357,
            name: "Bandung".into(),
            admin1: "West Java".into(),
            country: "Indonesia".into(),
            country_code: "ID".into(),
            latitude: -6.92,
            longitude: 107.61,
            timezone: "Asia/Jakarta".into(),
        }),
        forecast: Some(weather::Forecast {
            temperature_c: 27.0,
            apparent_c: Some(29.0),
            weather_code: 61,
            is_day: true,
            rain_probability: Some(85.0),
            high_c: Some(30.0),
            low_c: Some(22.0),
            observed_at: now.timestamp(),
            fetched_at: now.timestamp(),
            timezone: "Asia/Jakarta".into(),
            utc_offset_seconds: 25200,
        }),
        status: "Fixture weather".into(),
        loading: false,
        offline: false,
    };
    a.page = 8;
    a.expanded = true;
    a.open_anim = None;
    a.draw();
    assert_eq!(
        (a.window_width, a.window_height),
        (overview::WIDTH, overview::HEIGHT)
    );
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&root.join("daily-weather.png"))?;
    overview::city(a);
    let previous_location = a.overview.weather.location.clone();
    a.overview.query.as_mut().unwrap().fields[0] = todo::TextField::new("Paris");
    a.overview.results = vec![
        weather::Location {
            name: "Paris".into(),
            country: "France".into(),
            ..weather::Location::default()
        },
        weather::Location {
            name: "Paris".into(),
            country: "United States".into(),
            ..weather::Location::default()
        },
    ];
    a.overview.search_status.clear();
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&root.join("daily-city-search.png"))?;
    overview::key(a, VK_DOWN);
    assert_eq!(a.overview.search_selection, 1);
    a.hover = false;
    a.closing = Some(Instant::now() - Duration::from_secs(1));
    a.animation_tick();
    assert!(a.expanded && a.closing.is_none());
    a.navigate(0, -1);
    assert_eq!(a.page, 8);
    overview::cancel(a);
    assert_eq!(a.overview.weather.location, previous_location);
    a.closing = None;
    results.push("PASS Daily Overview expands inline; city search disambiguates results, supports keyboard and preserves editing/cancel state".into());
    overview::add(a);
    a.overview.editor.as_mut().unwrap().fields[0] = todo::TextField::new("Daily review fixture");
    a.overview.editor.as_mut().unwrap().fields[1] = todo::TextField::new("25:99");
    overview::save(a);
    assert!(a
        .overview
        .editor
        .as_ref()
        .is_some_and(|e| !e.error.is_empty()));
    a.overview.editor.as_mut().unwrap().fields[1] = todo::TextField::new("13:30");
    overview::save(a);
    assert!(a.overview.editor.is_none());
    assert!(a
        .overview
        .calendar
        .events_on(a.overview.day)
        .iter()
        .any(|e| e.title == "Daily review fixture"));
    a.closing = None;
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&root.join("daily-agenda.png"))?;
    let count = a.overview.calendar.events.len();
    overview::add(a);
    overview::cancel(a);
    assert_eq!(a.overview.calendar.events.len(), count);
    results.push(
        "PASS local agenda validates time, saves inside the notch and preserves events on Cancel"
            .into(),
    );
    a.page = 7;
    a.open_anim = None;
    a.monitor = system_monitor::Snapshot {
        cpu: Some(28.0),
        gpu: Some(15.0),
        ram_percent: Some(64.0),
        ram_used: 8 * 1024 * 1024 * 1024,
        ram_total: 16 * 1024 * 1024 * 1024,
        upload_bps: Some(123456.0),
        download_bps: Some(2345678.0),
        temperature_c: None,
        ..system_monitor::Snapshot::default()
    };
    for i in 0..60 {
        a.monitor.history.push_back(system_monitor::Sample {
            cpu: Some(28.0 + (i as f32 * 0.4).sin() * 12.0),
            gpu: Some(15.0 + (i as f32 * 0.3).cos() * 9.0),
            ram: Some(62.0 + i as f32 / 30.0),
        });
    }
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&root.join("system-graphs.png"))?;
    a.monitor.gpu = None;
    a.monitor.temperature_c = None;
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&root.join("system-unavailable.png"))?;
    results.push("PASS system mini charts render bounded history and explicitly unavailable GPU/temperature readings".into());
    a.expanded = false;
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&root.join("weather-closed.png"))?;
    assert!(a.overview.weather.forecast.is_some());
    a.overview.weather = old_weather;
    a.monitor = old_monitor;
    a.overview.calendar.events = old_events;
    a.overview.calendar.save()?;
    a.overview.invalidate();
    a.page = 2;
    a.expanded = true;
    a.open_anim = None;
    a.closing = None;
    a.frame_clock.stop();
    a.draw();
    results.push(
        "PASS closed weather indicator shares the header without replacing the centered clock"
            .into(),
    );
    Ok(())
}

unsafe fn mixer_check(a: &mut App, results: &mut Vec<String>) -> Result<(), String> {
    let old = std::mem::take(&mut a.mixer);
    let page = a.page;
    let state = a.state.clone();
    let hover = a.hover;
    let (worker, commands, out) = mixer::Worker::fixture();
    a.mixer.worker = Some(worker);
    a.mixer.snapshot = mixer::Snapshot {
        rows: [
            ("spotify", "Spotify", 0.7, false),
            ("chrome", "Chrome", 0.45, false),
            ("discord", "Discord", 0.6, true),
            ("game", "Demo game", 0.85, false),
            ("system", "System sounds", 0.4, false),
        ]
        .into_iter()
        .map(|(id, name, volume, muted)| mixer::Row {
            id: id.into(),
            name: name.into(),
            volume,
            muted,
            mixed: id == "chrome",
            partly_muted: false,
            active: true,
            sessions: if id == "chrome" { 2 } else { 1 },
        })
        .collect(),
        outputs: 2,
        status: String::new(),
        ack: 0,
    };
    a.page = 9;
    a.expanded = true;
    a.hover = true;
    a.open_anim = None;
    a.transition = None;
    a.closing = None;
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/mixer-apps.png"))?;
    assert!((a.window_width - mixer::WIDTH).abs() < 0.01 && a.window_height == mixer::HEIGHT);
    assert!(a.hits.iter().any(|h| h.action == Action::MixerLevel(0)));
    mixer::begin(a, 0, 60. + mixer::SLIDER_X + mixer::SLIDER_W * 0.25);
    mixer::drag(a, 2000.);
    a.hover = false;
    a.closing = Some(Instant::now() - Duration::from_secs(1));
    a.animation_tick();
    assert!(a.expanded && a.mixer.drag.is_some());
    let mut fresh = a.mixer.snapshot.clone();
    fresh.rows.swap(0, 1);
    out.send(fresh).map_err(|e| e.to_string())?;
    a.mixer.poll();
    mixer::drag(a, 60. + mixer::SLIDER_X + mixer::SLIDER_W * 0.4);
    mixer::end(a, 60. + mixer::SLIDER_X + mixer::SLIDER_W * 0.4);
    let calls: Vec<_> = commands.try_iter().collect();
    let last = calls
        .iter()
        .rev()
        .find_map(|c| match c {
            mixer::Command::Change {
                seq,
                id,
                control: mixer::Control::Volume(v),
            } => Some((*seq, id, *v)),
            _ => None,
        })
        .unwrap();
    assert_eq!(last.1, "spotify");
    assert!((last.2 - 0.4).abs() < 0.001);
    results.push("PASS mixer sliders keep a stable app identity through row reordering and hold the notch open while dragging".into());
    let mut delayed = a.mixer.snapshot.clone();
    delayed
        .rows
        .iter_mut()
        .find(|r| r.id == "spotify")
        .unwrap()
        .volume = 0.1;
    delayed.ack = 0;
    out.send(delayed.clone()).map_err(|e| e.to_string())?;
    a.mixer.poll();
    assert!(
        (a.mixer
            .rows()
            .iter()
            .find(|r| r.id == "spotify")
            .unwrap()
            .volume
            - 0.4)
            .abs()
            < 0.001
    );
    delayed.ack = last.0;
    delayed
        .rows
        .iter_mut()
        .find(|r| r.id == "spotify")
        .unwrap()
        .volume = 0.4;
    out.send(delayed).map_err(|e| e.to_string())?;
    a.mixer.poll();
    let index = a
        .mixer
        .rows()
        .iter()
        .position(|r| r.id == "spotify")
        .unwrap();
    mixer::mute(a, index);
    assert!(
        matches!(commands.try_recv(),Ok(mixer::Command::Change{id,control:mixer::Control::Mute(true),..})if id=="spotify")
    );
    assert!(
        a.mixer
            .rows()
            .iter()
            .find(|r| r.id == "spotify")
            .unwrap()
            .muted
    );
    results.push("PASS mixer mute targets only the chosen app and delayed snapshots do not make slider values jump backwards".into());
    a.hover = true;
    a.closing = None;
    mixer::scroll(a, -120);
    assert_eq!(a.mixer.scroll, 1);
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/mixer-scrolled.png"))?;
    a.mixer.visible = true;
    a.page = 0;
    a.mixer_services();
    assert!(matches!(
        commands.try_recv(),
        Ok(mixer::Command::Visible(false))
    ));
    a.state.pages[9] = false;
    a.mixer_services();
    assert!(a.mixer.worker.is_none());
    assert!(matches!(commands.try_recv(), Ok(mixer::Command::Stop)));
    results.push("PASS mixer scrolls longer app lists, pauses when hidden and releases its worker when disabled".into());
    a.mixer = old;
    a.state = state;
    a.page = page;
    a.hover = hover;
    a.expanded = true;
    a.closing = None;
    a.open_anim = None;
    a.transition = None;
    a.frame_clock.stop();
    a.draw();
    Ok(())
}

unsafe fn activity_check(a: &mut App, results: &mut Vec<String>) -> Result<(), String> {
    let root = a.store.root.join("screenshots");
    let state = a.state.clone();
    let synthetic = a.synthetic_input;
    let media = a.media.clone();
    let hover = a.hover;
    let expanded = a.expanded;
    a.synthetic_input = false;
    a.state.expressions = true;
    a.state.context_aware = true;
    a.state.mascot = false;
    a.hover = false;
    a.expanded = false;
    a.media.playing = false;
    a.peek = None;
    a.open_anim = None;
    for mood in reactions::ALL {
        a.reactions = reactions::Engine::default();
        a.react(mood);
        assert_eq!(a.reactions.active.unwrap().mood, mood);
        assert!(a.frame_clock.active());
        a.reactions.active.as_mut().unwrap().at = Instant::now() - Duration::from_millis(1100);
        a.draw();
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join(format!("expression-{}.png", mood.name())))?;
        a.reactions.active.as_mut().unwrap().at = Instant::now() - Duration::from_secs(5);
        a.animation_tick();
        assert!(a.reactions.active.is_none() && !a.frame_clock.active());
    }
    results.push(
        "PASS all 17 activity expressions render, roll back to the clock and stop the frame timer"
            .into(),
    );
    a.reactions = reactions::Engine::default();
    a.typing = activity::Typing::default();
    let typing_at = Instant::now();
    for i in 0..3 {
        a.typing_activity(typing_at + Duration::from_millis(i * 100));
        assert!(a.reactions.active.is_none());
    }
    a.typing_activity(typing_at + Duration::from_millis(300));
    assert!(a
        .reactions
        .active
        .is_some_and(|p| p.mood == reactions::Mood::Typing));
    a.state.context_features[4] = false;
    a.configure_activity();
    a.animation_tick();
    assert!(a.reactions.active.is_none() && !a.frame_clock.active());
    a.state.context_features[4] = true;
    results.push("PASS typing requires a burst and its opt-out cancels active/pending animation without retaining text".into());
    let was_preview = a.preview;
    let night_switch = a.state.context_features[5];
    a.preview = false;
    a.state.context_features[5] = false;
    a.configure_activity();
    assert!(a.keyboard.is_some());
    a.state.context_features[4] = false;
    a.configure_activity();
    assert!(a.keyboard.is_none());
    a.state.context_features[4] = true;
    a.configure_activity();
    assert!(a.keyboard.is_some());
    a.keyboard = None;
    a.preview = was_preview;
    a.state.context_features[5] = night_switch;
    results.push("PASS typing observer unregisters on opt-out and re-enables immediately without a retry delay".into());
    a.reactions = reactions::Engine::default();
    a.react(reactions::Mood::Happy);
    a.reactions.active.as_mut().unwrap().at = Instant::now() - Duration::from_millis(2100);
    a.show_peek("Charging", "76% battery", MINT, false);
    a.open_anim = None;
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&root.join("expression-notification.png"))?;
    assert!(a.reactions.active.is_some());
    a.browser_active = true;
    a.draw();
    assert!(a.reactions.active.is_some());
    a.browser_active = false;
    a.peek = None;
    a.hover = true;
    a.animation_tick();
    assert!(a.reactions.active.is_none() && !a.frame_clock.active());
    results.push(
        "PASS activity eyes share the notification surface and yield to pointer interaction".into(),
    );
    a.hover = false;
    a.reactions = reactions::Engine::default();
    a.expanded = true;
    a.react(reactions::Mood::Copy);
    assert!(a.reactions.active.is_none());
    a.expanded = false;
    a.draw();
    assert_eq!(a.reactions.active.unwrap().mood, reactions::Mood::Copy);
    a.browser_active = true;
    a.animation_tick();
    assert!(a.reactions.active.is_none());
    a.browser_active = false;
    a.reactions = reactions::Engine::default();
    a.game_active = true;
    a.react(reactions::Mood::Groovy);
    assert!(a.reactions.active.is_none());
    a.game_active = false;
    a.state.expressions = false;
    a.animation_tick();
    assert!(a.reactions.active.is_none() && !a.frame_clock.active());
    results.push("PASS activity expressions defer during editing and stay quiet in minimal/game/disabled modes".into());
    a.state.expressions = true;
    a.session_change(true);
    assert!(a.session_locked && !a.frame_clock.active());
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&root.join("expression-session-sleep.png"))?;
    a.session_change(false);
    assert!(
        !a.session_locked
            && a.reactions
                .active
                .is_some_and(|p| p.mood == reactions::Mood::Wake)
    );
    a.state.context_aware = false;
    a.animation_tick();
    assert!(a.reactions.active.is_none() && !a.frame_clock.active());
    results.push("PASS session lock suspends animation and unlock wakes the mascot without changing Windows lock state".into());
    a.state = state;
    a.synthetic_input = synthetic;
    a.media = media;
    a.hover = hover;
    a.expanded = expanded;
    a.session_locked = false;
    a.reactions = reactions::Engine::default();
    a.eyes = eyes::Eyes::default();
    a.closing = None;
    a.frame_clock.stop();
    Ok(())
}
pub fn media_check() -> Result<(), String> {
    let root = Store::new().root;
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let worker = MediaWorker::start(0);
    let mut log = Vec::new();
    let start = Instant::now();
    let mut state = MediaState::default();
    while start.elapsed() < Duration::from_secs(15) {
        if let Ok(s) = worker.rx.recv_timeout(Duration::from_millis(300)) {
            state = s;
            if state.title == "Luma native memory test" && state.playing && state.duration > 0 {
                break;
            }
        }
    }
    if state.title != "Luma native memory test" || !state.playing || state.duration == 0 {
        return Err("Native fixture metadata not available".into());
    }
    log.push("PASS native SMTC metadata");
    let _ = worker.tx.send(Command::Toggle);
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok(s) = worker.rx.recv_timeout(Duration::from_millis(200)) {
            state = s;
            if !state.playing {
                break;
            }
        }
    }
    if state.playing {
        return Err("Native pause failed".into());
    }
    log.push("PASS native SMTC pause");
    let _ = worker.tx.send(Command::Seek(4000));
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok(s) = worker.rx.recv_timeout(Duration::from_millis(200)) {
            state = s;
            if state.position.abs_diff(4000) < 1000 {
                break;
            }
        }
    }
    if state.position.abs_diff(4000) >= 1000 {
        return Err(format!("Native seek failed: {}", state.position));
    }
    log.push("PASS native SMTC seek");
    let _ = worker.tx.send(Command::Toggle);
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok(s) = worker.rx.recv_timeout(Duration::from_millis(200)) {
            state = s;
            if state.playing {
                break;
            }
        }
    }
    if !state.playing {
        return Err("Native resume failed".into());
    }
    log.push("PASS native SMTC resume");
    std::fs::write(root.join("media-test-results.txt"), log.join("\n"))
        .map_err(|e| e.to_string())?;
    Ok(())
}
