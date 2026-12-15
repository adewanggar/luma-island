//! The playback cursor, reading position and video intro correction are independent.
use super::*;

pub const SIZE: (f32, f32) = (520., 232.);
pub const SEEK: (f32, f32) = (24., 136.);
const TOP: f32 = 35.;
const BOTTOM: f32 = 181.;
const TEXT_X: f32 = 205.;
const WIDTH: f32 = 293.;
const FONT: f32 = 18.;
const MAX_HEIGHT: f32 = 106.;
const SLIDE: Duration = Duration::from_millis(260);
const READ: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct View {
    // Positive when the video has extra footage before the music.
    delay_ms: i64,
    browsing: Option<(usize, Instant)>,
    aligning: bool,
    slide: Option<(f32, usize, Instant)>,
    heights: std::collections::VecDeque<(String, f32)>,
}

impl View {
    fn current(&self, lines: &[Lyric], position: u64) -> Option<usize> {
        let clock = i128::from(position) - i128::from(self.delay_ms);
        lines
            .partition_point(|l| i128::from(l.millis) <= clock)
            .checked_sub(1)
    }
    fn cursor(&self, media: &MediaState) -> usize {
        self.browsing
            .map(|(i, _)| i)
            .unwrap_or_else(|| {
                if media.lyrics_synced {
                    self.current(&media.lyrics, media.position()).unwrap_or(0)
                } else {
                    0
                }
            })
            .min(media.lyrics.len().saturating_sub(1))
    }
    fn target(&mut self, media: &MediaState, active: Option<usize>, now: Instant) -> usize {
        if media.lyrics_synced
            && media.playing
            && !self.aligning
            && self
                .browsing
                .is_some_and(|(_, at)| now.saturating_duration_since(at) >= READ)
        {
            self.follow();
        }
        self.browsing
            .map(|(i, _)| i)
            .or(active)
            .unwrap_or(0)
            .min(media.lyrics.len().saturating_sub(1))
    }
    pub fn follow(&mut self) {
        self.browsing = None;
        self.aligning = false;
    }
    pub fn reopen(&mut self) {
        self.follow();
        self.slide = None;
    }
    pub fn scroll(&mut self, media: &MediaState, down: bool) {
        if media.lyrics.is_empty() {
            return;
        }
        let here = self.cursor(media);
        let to = if down {
            (here + 1).min(media.lyrics.len() - 1)
        } else {
            here.saturating_sub(1)
        };
        if to != here {
            self.browsing = Some((to, Instant::now()));
        }
    }
    pub fn toggle_align(&mut self, media: &MediaState) {
        if self.aligning || !media.lyrics_synced {
            self.follow();
        } else {
            self.aligning = true;
            self.browsing = Some((self.cursor(media), Instant::now()));
        }
    }
    pub fn select(&mut self, timestamp: u64, position: u64) -> Option<u64> {
        let align = self.aligning;
        self.follow();
        if align {
            self.delay_ms = (i128::from(position) - i128::from(timestamp))
                .clamp(i64::MIN as i128, i64::MAX as i128) as i64;
            None
        } else {
            Some(timestamp.saturating_add_signed(self.delay_ms))
        }
    }
    pub fn moving(&self) -> bool {
        self.slide
            .is_some_and(|(from, to, at)| from != to as f32 && at.elapsed() < SLIDE)
    }
    fn center(&mut self, target: usize, now: Instant) -> f32 {
        let Some((from, to, start)) = self.slide else {
            self.slide = Some((target as f32, target, now));
            return target as f32;
        };
        let t = motion::glide(now.duration_since(start).as_secs_f32() / SLIDE.as_secs_f32());
        let mut visible = from + (to as f32 - from) * t;
        if target != to {
            // A seek must not send the entire song scrolling past the viewer.
            if target.abs_diff(to) > 1 {
                visible = target as f32;
            }
            self.slide = Some((visible, target, now));
        }
        visible
    }
    unsafe fn height(&mut self, r: &mut Renderer, text: &str) -> f32 {
        if let Some((_, h)) = self.heights.iter().find(|(s, _)| s == text) {
            return *h;
        }
        let h = r.wrapped_height(text, WIDTH, MAX_HEIGHT, FONT);
        if self.heights.len() >= 12 {
            self.heights.pop_front();
        }
        self.heights.push_back((text.to_owned(), h));
        h
    }
}

unsafe fn player(a: &mut App, r: &mut Renderer, position: u64) {
    button(a, r, "", 13., 4., 85., 28., 0, Action::ToggleLyrics);
    let zoom = a.button_zoom(Action::ToggleLyrics);
    for dy in [-5., 5.] {
        r.line(23., 18., 23. + 5. * zoom, 18. + dy * zoom, MINT, 1.8);
    }
    r.text("Lyrics", 36., 7., 75., 14., true, WHITE);
    let color = r.album_color.unwrap_or(MINT);
    if r.album_color.is_some() {
        r.cover_glow(92., 74., color);
    }
    artwork(a, r, 55., 37., 74.);
    let width = r.title_width(&a.media.title, 14.);
    if width > 146. {
        track_title(a, r, 19., 114., 146., 14.);
    } else {
        r.centered_text(&a.media.title, 92., 114., 152., 14., true, WHITE);
    }
    let artist = if a.media.source_artist.is_empty() {
        &a.media.artist
    } else {
        &a.media.source_artist
    };
    r.centered_text(artist, 92., 135., 150., 11., false, DIM);
    let (x, w) = SEEK;
    if a.media.duration > 0 {
        let part = (position as f32 / a.media.duration as f32).clamp(0., 1.);
        r.round_rect(x, 157., w, 3., 1.5, 0xff292d35, None);
        if part > 0. {
            r.round_rect(x, 157., (w * part).max(3.), 3., 1.5, color, None);
        }
        r.ellipse(x + w * part - 2.5, 156., 5., 5., WHITE);
        a.hits.push(Hit {
            x: r.ox + x - 3.,
            y: 149.,
            w: w + 6.,
            h: 19.,
            action: Action::Seek,
        });
        r.text(
            &format_time(position / 1000),
            x - 1.,
            162.,
            62.,
            10.,
            false,
            DIM,
        );
        let total = format_time(a.media.duration / 1000);
        let end = x + w - r.text_width(&total, 10., false);
        r.text(&total, end - 1., 162., 60., 10., false, DIM);
    } else if a.media.available {
        r.centered_text(&format_time(position / 1000), 92., 159., w, 11., false, DIM);
    }
    transport_controls(a, r, 92., 201., color);
}

unsafe fn footer(a: &mut App, r: &mut Renderer, active: Option<usize>) {
    if !a.media.lyrics_synced {
        r.text(
            "Untimed lyrics  ·  Scroll to read",
            TEXT_X,
            192.,
            WIDTH,
            11.,
            false,
            DIM,
        );
        return;
    }
    if a.lyric_view.aligning {
        r.text(
            "Select the line you hear",
            TEXT_X,
            192.,
            202.,
            12.,
            true,
            MINT,
        );
        button(
            a,
            r,
            "Cancel",
            419.,
            187.,
            77.,
            27.,
            0xff24252a,
            Action::LyricsAlign,
        );
        return;
    }
    if a.lyric_view.browsing.is_some() {
        button(
            a,
            r,
            "Follow song",
            201.,
            187.,
            90.,
            27.,
            0xff245c4b,
            Action::LyricsFollow,
        );
    } else if a.lyric_view.delay_ms != 0 {
        let seconds = a.lyric_view.delay_ms as f64 / 1000.;
        button(
            a,
            r,
            &format!("Reset  {seconds:+.2} s"),
            201.,
            187.,
            116.,
            27.,
            0xff24252a,
            Action::LyricsReset,
        );
    } else {
        let label = if !a.media.playing {
            "Paused"
        } else if active.is_none() {
            "Intro"
        } else {
            "Following"
        };
        r.ellipse(
            TEXT_X + 1.,
            198.,
            5.,
            5.,
            if a.media.playing { MINT } else { DIM },
        );
        r.text(label, TEXT_X + 12., 192., 140., 11., false, DIM);
    }
    button(
        a,
        r,
        "Align lyrics",
        408.,
        187.,
        88.,
        27.,
        0xff24252a,
        Action::LyricsAlign,
    );
}

pub unsafe fn draw(a: &mut App, r: &mut Renderer) {
    let origin = r.ox;
    r.ox += (a.window_width - SIZE.0) * 0.5;
    let position = a.media.position();
    player(a, r, position);
    if a.media.lyrics.is_empty() {
        let loading = a.media.lyric_status.starts_with("Loading");
        let status = if !a.media.available {
            "Play a song to see lyrics"
        } else {
            &a.media.lyric_status
        };
        r.centered_text(status, 348., 106., 302., 13., true, DIM);
        if !loading && a.media.available {
            a.hits.push(Hit {
                x: r.ox + 190.,
                y: TOP,
                w: 308.,
                h: BOTTOM - TOP,
                action: Action::LyricsRetry,
            });
        }
        r.ox = origin;
        return;
    }
    let now = Instant::now();
    let synced = a.media.lyrics_synced;
    let view = &mut a.lyric_view;
    let lines = &a.media.lyrics;
    let active = if synced {
        view.current(lines, position)
    } else {
        None
    };
    let target = view.target(&a.media, active, now);
    let center = view.center(target, now).clamp(0., (lines.len() - 1) as f32);
    let anchor = center.floor() as usize;
    let start = anchor.saturating_sub(3);
    let end = (anchor + 5).min(lines.len());
    // Measure only the rows near the viewport. Interpolating their midpoints also
    // handles a two-line verse sliding into a one-line chorus without a jump.
    let mut rows = [(0., 0., 0.); 8];
    let mut top = 0.;
    for i in start..end {
        let emphasis = (1. - (i as f32 - center).abs()).max(0.);
        let scale = if synced { 0.79 + 0.21 * emphasis } else { 0.85 };
        let h = view.height(r, &lines[i].text) * scale;
        rows[i - start] = (top + h * 0.5, h, scale);
        top += h + 9.;
    }
    let reference = |i: usize| {
        let (cy, h, _) = rows[i - start];
        if synced {
            cy
        } else {
            cy - h * 0.5
        }
    };
    let offset = reference(anchor) + (reference(anchor + 1) - reference(anchor)) * center.fract();
    let mid = if synced {
        (TOP + BOTTOM) * 0.5
    } else {
        TOP + 12.
    };
    let clip = r.save();
    r.clip(r.ox + 186., TOP, 320., BOTTOM - TOP);
    for i in start..end {
        let (cy, h, scale) = rows[i - start];
        let y = mid + cy - offset;
        let top = y - h * 0.5;
        let bottom = top + h;
        if bottom < TOP || top > BOTTOM {
            continue;
        }
        let hot = view.browsing.is_some() && a.hover_target == Some(Action::Lyric(i));
        let distance = (i as f32 - center).abs();
        let emphasis = (1. - distance).clamp(0., 1.);
        let alpha = if hot {
            255
        } else if !synced {
            218
        } else if view.aligning || view.browsing.is_some() {
            if Some(i) == active {
                255
            } else {
                192
            }
        } else if active.is_none() {
            150
        } else {
            (110. + 145. * emphasis + 34. * (2. - distance).clamp(0., 1.) * (1. - emphasis)) as u32
        };
        let ink = if hot && view.aligning { MINT } else { WHITE };
        r.wrapped_text(
            &lines[i].text,
            TEXT_X,
            top,
            WIDTH,
            MAX_HEIGHT,
            FONT,
            scale,
            (alpha << 24) | (ink & 0xffffff),
        );
        if synced {
            if Some(i) == active && !view.aligning {
                let marker = if view.browsing.is_none() { mid } else { y };
                r.round_rect(193., marker - 8., 3., 16., 1.5, MINT, None);
            }
            let hit_y = (top - 4.5).max(TOP);
            a.hits.push(Hit {
                x: r.ox + 189.,
                y: hit_y,
                w: 311.,
                h: (bottom + 4.5).min(BOTTOM) - hit_y,
                action: Action::Lyric(i),
            });
        }
    }
    // Fade just the two edges, preserving a high-contrast reading area.
    for j in 0..12 {
        let shade = ((12 - j) * 20) << 24;
        for y in [TOP + j as f32, BOTTOM - 1. - j as f32] {
            r.rect(186., y, 320., 1., shade);
        }
    }
    r.restore(clip);
    if a.lyric_view.moving() {
        a.animate();
    }
    footer(a, r, active);
    r.ox = origin;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song() -> MediaState {
        MediaState {
            lyrics_synced: true,
            lyrics: [1000, 4000, 7000, 10_000, 15_000]
                .into_iter()
                .map(|millis| Lyric {
                    millis,
                    text: String::new(),
                })
                .collect(),
            position: 7500,
            ..Default::default()
        }
    }

    #[test]
    fn cursor_handles_intro_exact_boundaries_seek_and_replay() {
        let view = View::default();
        let song = song();
        for (position, expected) in [
            (0, None),
            (999, None),
            (1000, Some(0)),
            (4000, Some(1)),
            (20_000, Some(4)),
            (6999, Some(1)),
            (0, None),
        ] {
            assert_eq!(view.current(&song.lyrics, position), expected);
        }
    }

    #[test]
    fn scroll_can_read_either_way_never_loses_the_song_and_expires() {
        let mut view = View::default();
        let mut song = song();
        view.scroll(&song, false);
        assert_eq!(view.cursor(&song), 1);
        for _ in 0..20 {
            view.scroll(&song, true);
        }
        assert_eq!(view.cursor(&song), 4);
        let later = Instant::now() + READ;
        assert_eq!(view.target(&song, Some(2), later), 4); // paused
        song.playing = true;
        assert_eq!(view.target(&song, Some(3), later), 3);
        assert!(view.browsing.is_none());
        song.lyrics_synced = false;
        view.scroll(&song, true);
        assert_eq!(view.target(&song, None, later), 1);
        assert!(view.browsing.is_some());
    }

    #[test]
    fn aligning_an_intro_does_not_seek_and_clicks_use_corrected_times() {
        let mut view = View::default();
        let song = song();
        view.toggle_align(&song);
        assert_eq!(view.select(4000, 9500), None);
        assert_eq!(view.current(&song.lyrics, 6499), None);
        assert_eq!(view.current(&song.lyrics, 9500), Some(1));
        view.reopen();
        assert_eq!(view.select(7000, 9500), Some(12500));
        view.toggle_align(&song);
        assert_eq!(view.select(7000, 2000), None);
        assert_eq!(view.current(&song.lyrics, 2001), Some(2));
        assert_eq!(view.select(1000, 2001), Some(0));
        assert_eq!(view.select(15000, 2001), Some(10000));
    }

    #[test]
    fn adjacent_lines_ease_reversibly_and_seeks_land_immediately() {
        let mut view = View::default();
        let now = Instant::now();
        assert_eq!(view.center(0, now), 0.);
        assert_eq!(view.center(1, now), 0.);
        let mid = now + SLIDE / 2;
        let half = view.center(1, mid);
        assert!((0.1..0.99).contains(&half));
        assert_eq!(view.center(0, mid), half);
        assert_eq!(view.center(0, mid + SLIDE), 0.);
        assert_eq!(view.center(4, mid + SLIDE), 4.);
    }
}
