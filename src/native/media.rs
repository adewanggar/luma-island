use crate::{lyrics, model::Lyric};
use std::{
    sync::{
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use windows::{
    core::*, Foundation::TypedEventHandler, Media::Control::*, Storage::Streams::DataReader,
};

#[derive(Clone)]
pub struct MediaState {
    pub title: String,
    pub artist: String,
    pub source_artist: String,
    pub duration: u64,
    pub position: u64,
    pub playing: bool,
    pub playback_rate: f64,
    pub available: bool,
    pub sampled: Instant,
    pub artwork: Option<Arc<Vec<u8>>>,
    pub lyrics: Vec<Lyric>,
    pub lyrics_synced: bool,
    pub lyric_status: String,
}
impl Default for MediaState {
    fn default() -> Self {
        Self {
            title: "No media playing".into(),
            artist: "Your music, a little closer.".into(),
            source_artist: String::new(),
            duration: 0,
            position: 0,
            playing: false,
            playback_rate: 1.0,
            available: false,
            sampled: Instant::now(),
            artwork: None,
            lyrics: Vec::new(),
            lyrics_synced: false,
            lyric_status: "Open lyrics to search".into(),
        }
    }
}
impl MediaState {
    pub fn position(&self) -> u64 {
        self.position_at(Instant::now())
    }
    fn position_at(&self, now: Instant) -> u64 {
        let elapsed = if self.playing {
            now.saturating_duration_since(self.sampled).as_secs_f64() * self.playback_rate
        } else {
            0.0
        };
        self.bounded(
            self.position
                .saturating_add((elapsed * 1000.0).round() as u64),
        )
    }
    fn bounded(&self, position: u64) -> u64 {
        // Browsers can supply the duration later, or leave it unknown entirely.
        if self.duration == 0 {
            position
        } else {
            position.min(self.duration)
        }
    }
}
pub enum Command {
    Refresh,
    Properties,
    Toggle,
    Previous,
    Next,
    Seek(u64),
    Lyrics,
    LyricsReady(lyrics::Reply),
    Stop,
}
pub struct MediaWorker {
    pub tx: Sender<Command>,
    pub rx: Receiver<MediaState>,
    join: Option<thread::JoinHandle<()>>,
}
impl MediaWorker {
    pub fn start(hwnd: isize) -> Self {
        let (tx, commands) = mpsc::channel();
        let (out, rx) = mpsc::channel();
        let trigger = tx.clone();
        let join = thread::spawn(move || {
            let _ = unsafe {
                windows::Win32::System::Com::CoInitializeEx(
                    None,
                    windows::Win32::System::Com::COINIT_MULTITHREADED,
                )
            };
            if let Err(e) = run(commands, trigger, out, hwnd) {
                crate::log(&format!("Media service: {e}"));
            }
            unsafe {
                windows::Win32::System::Com::CoUninitialize();
            }
        });
        Self {
            tx,
            rx,
            join: Some(join),
        }
    }
}
impl Drop for MediaWorker {
    fn drop(&mut self) {
        let _ = self.tx.send(Command::Stop);
        self.join.take();
    }
}
struct Binding {
    session: GlobalSystemMediaTransportControlsSession,
    clock: PlaybackClock,
    properties: i64,
    playback: i64,
    timeline: i64,
}
impl Drop for Binding {
    fn drop(&mut self) {
        let _ = self.session.RemoveMediaPropertiesChanged(
            windows::Foundation::EventRegistrationToken {
                Value: self.properties,
            },
        );
        let _ =
            self.session
                .RemovePlaybackInfoChanged(windows::Foundation::EventRegistrationToken {
                    Value: self.playback,
                });
        let _ = self.session.RemoveTimelinePropertiesChanged(
            windows::Foundation::EventRegistrationToken {
                Value: self.timeline,
            },
        );
    }
}
fn bind(
    session: GlobalSystemMediaTransportControlsSession,
    tx: &Sender<Command>,
) -> Result<Binding> {
    let t = tx.clone();
    let properties = session
        .MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
            let _ = t.send(Command::Properties);
            Ok(())
        }))?
        .Value;
    let t = tx.clone();
    let playback = session
        .PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
            let _ = t.send(Command::Refresh);
            Ok(())
        }))?
        .Value;
    let t = tx.clone();
    let timeline = session
        .TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
            let _ = t.send(Command::Refresh);
            Ok(())
        }))?
        .Value;
    Ok(Binding {
        session,
        clock: PlaybackClock::default(),
        properties,
        playback,
        timeline,
    })
}
fn notify(out: &Sender<MediaState>, state: &MediaState, hwnd: isize) {
    if out.send(state.clone()).is_ok() {
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                hwnd as _,
                crate::WM_MEDIA,
                0,
                0,
            );
        }
    }
}
const TICKS_PER_MS: i64 = 10_000;
// WinRT DateTime counts 100 ns intervals since 1601-01-01 UTC.
const UNIX_EPOCH_MS: i64 = 11_644_473_600_000;

#[derive(Clone, Copy, PartialEq, Eq)]
struct TimelineSample {
    start_ticks: i64,
    duration: u64,
    position: u64,
    updated: i64,
}
impl TimelineSample {
    fn read(session: &GlobalSystemMediaTransportControlsSession) -> Result<Self> {
        let t = session.GetTimelineProperties()?;
        let start_ticks = t.StartTime()?.Duration;
        let relative =
            |ticks: i64| ticks.saturating_sub(start_ticks).max(0) as u64 / TICKS_PER_MS as u64;
        Ok(Self {
            start_ticks,
            duration: relative(t.EndTime()?.Duration),
            position: relative(t.Position()?.Duration),
            updated: t.LastUpdatedTime().unwrap_or_default().UniversalTime,
        })
    }
    fn age_ms(self, wall_ms: i64) -> u64 {
        let age = wall_ms.saturating_sub(self.updated / TICKS_PER_MS);
        // Discard absent, future or implausibly old wall times.
        if self.updated > 0 && (0..86_400_000).contains(&age) {
            age as u64
        } else {
            0
        }
    }
}

#[derive(Default)]
struct PlaybackClock {
    last: Option<TimelineSample>,
    prior_track: Option<TimelineSample>,
    pending_seek: Option<(Instant, u64)>,
}
impl PlaybackClock {
    fn new_track(&mut self, state: &mut MediaState, now: Instant, wall_ms: i64) {
        // YouTube may publish new metadata before replacing the old timeline.
        // A recent timeline can also be the new song arriving just before its title.
        self.prior_track = self.last.take().filter(|s| s.age_ms(wall_ms) > 1_000);
        self.pending_seek = None;
        state.duration = 0;
        state.position = 0;
        state.sampled = now;
        state.playing = false;
        state.playback_rate = 1.0;
    }
    fn observe(
        &mut self,
        state: &mut MediaState,
        sample: Option<TimelineSample>,
        playing: bool,
        rate: f64,
        now: Instant,
        wall_ms: i64,
    ) {
        let rate = if rate.is_finite() && rate > 0.0 {
            rate
        } else {
            state.playback_rate
        };
        // Preserve progress at the old speed before pausing, resuming or changing rate.
        if state.playing != playing || state.playback_rate != rate {
            state.position = state.position_at(now);
            state.sampled = now;
            state.playing = playing;
            state.playback_rate = rate;
        }
        let Some(sample) = sample else { return };
        if self.prior_track == Some(sample) {
            return;
        }
        self.prior_track = None;
        let last = self.last;
        // Browsers sometimes clear the whole timeline during a pause or buffering.
        // Status changes above still apply, but an empty packet is not a seek.
        if last.is_some() && sample.updated == 0 && sample.position == 0 && sample.duration == 0 {
            return;
        }
        if last.is_some_and(|old| {
            sample.updated > 0
                && sample.updated < old.updated
                && old.updated / TICKS_PER_MS <= wall_ms
        }) {
            return;
        }
        self.last = Some(sample);
        if sample.duration > 0 {
            state.duration = sample.duration;
        }
        // Opening Lyrics, artwork changes and browser heartbeats often replay
        // exactly the same position. Re-anchoring here would rewind the clock.
        if let Some(old) = last {
            if sample.position == old.position && sample.start_ticks == old.start_ticks {
                // A loop can publish the same near-zero anchor again at the end.
                let replay = playing
                    && sample.updated > old.updated
                    && sample.position < 500
                    && state.duration > 0
                    && state.position_at(now) == state.duration;
                if !replay {
                    return;
                }
            }
        }
        let mut position = sample.position;
        if playing && last.is_none_or(|old| old.updated != sample.updated) {
            let projected =
                position.saturating_add((sample.age_ms(wall_ms) as f64 * rate).round() as u64);
            if state.duration == 0 || projected <= state.duration {
                position = projected;
            }
        }
        if let Some((when, before)) = self.pending_seek {
            // A final heartbeat from the old playback position can arrive
            // before the browser confirms a lyric click. Keep unrelated seeks.
            if now.saturating_duration_since(when) < Duration::from_secs(1)
                && position.abs_diff(before) < 2_000
                && position.abs_diff(state.position_at(now)) > 1_000
            {
                return;
            }
            self.pending_seek = None;
        }
        state.position = state.bounded(position);
        state.sampled = now;
    }
    fn accept_seek(&mut self, state: &mut MediaState, position: u64, now: Instant) {
        self.pending_seek = Some((now, state.position_at(now)));
        state.position = state.bounded(position);
        state.sampled = now;
    }
    fn seek_ticks(&self, position: u64) -> i64 {
        let start = self.last.map_or(0, |s| s.start_ticks);
        start.saturating_add((position.min(i64::MAX as u64) as i64).saturating_mul(TICKS_PER_MS))
    }
    fn refresh(
        &mut self,
        session: &GlobalSystemMediaTransportControlsSession,
        state: &mut MediaState,
        track_changed: bool,
    ) {
        let info = session.GetPlaybackInfo().ok();
        let sample = TimelineSample::read(session).ok();
        let now = Instant::now();
        let wall_ms = chrono::Utc::now().timestamp_millis() + UNIX_EPOCH_MS;
        if track_changed {
            self.new_track(state, now, wall_ms);
        }
        let playing = info
            .as_ref()
            .and_then(|p| p.PlaybackStatus().ok())
            .map_or(state.playing, |s| {
                s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
            });
        let rate = info
            .and_then(|p| p.PlaybackRate().and_then(|r| r.Value()).ok())
            .unwrap_or(state.playback_rate);
        self.observe(state, sample, playing, rate, now, wall_ms);
    }
}
fn properties(
    session: &GlobalSystemMediaTransportControlsSession,
    state: &mut MediaState,
) -> Result<()> {
    let p = session.TryGetMediaPropertiesAsync()?.get()?;
    state.title = p.Title()?.to_string();
    if state.title.is_empty() {
        state.title = "No media playing".into();
    }
    state.artist = p.Artist()?.to_string();
    state.source_artist = state.artist.clone();
    let album = p.AlbumTitle()?.to_string();
    if !album.is_empty() {
        state.artist.push_str(" — ");
        state.artist.push_str(&album);
    }
    state.artwork = None;
    if let Ok(reference) = p.Thumbnail() {
        if let Ok(stream) = reference.OpenReadAsync().and_then(|x| x.get()) {
            let size = stream.Size()?;
            if size > 0 && size <= 4 * 1024 * 1024 {
                let reader = DataReader::CreateDataReader(&stream)?;
                reader.LoadAsync(size as u32)?.get()?;
                let mut bytes = vec![0; size as usize];
                reader.ReadBytes(&mut bytes)?;
                state.artwork = Some(Arc::new(bytes));
            }
        }
    }
    Ok(())
}
fn request_lyrics(
    worker: &mut Option<lyrics::Worker>,
    trigger: &Sender<Command>,
    state: &mut MediaState,
    key: &str,
) {
    if !state.available || state.title == "No media playing" {
        state.lyric_status = "Waiting for song information · retry".into();
        return;
    }
    if worker.is_none() {
        match lyrics::Worker::start(trigger.clone()) {
            Ok(created) => *worker = Some(created),
            Err(_) => {
                state.lyric_status = "Could not start lyric search · retry".into();
                return;
            }
        }
    }
    state.lyric_status = "Loading lyrics…".into();
    worker.as_ref().unwrap().request(
        key.to_owned(),
        lyrics::Track {
            title: state.title.clone(),
            artist: if state.source_artist.is_empty() {
                state.artist.split(" — ").next().unwrap_or("").into()
            } else {
                state.source_artist.clone()
            },
            duration: state.duration,
        },
    );
}
fn run(
    commands: Receiver<Command>,
    trigger: Sender<Command>,
    out: Sender<MediaState>,
    hwnd: isize,
) -> Result<()> {
    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.get()?;
    let t = trigger.clone();
    let token = manager.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
        let _ = t.send(Command::Properties);
        Ok(())
    }))?;
    let mut binding: Option<Binding> = None;
    let mut state = MediaState::default();
    let mut last_key = String::new();
    let mut lyric_worker: Option<lyrics::Worker> = None;
    let _ = trigger.send(Command::Properties);
    while let Ok(command) = commands.recv() {
        if matches!(command, Command::Stop) {
            break;
        }
        if let Command::LyricsReady(reply) = command {
            if reply.key == last_key && lyric_worker.as_ref().is_some_and(|w| w.current(&reply)) {
                match reply.result {
                    Ok(found) => {
                        state.lyrics = found.lines;
                        state.lyrics_synced = found.synced;
                        state.lyric_status = if found.synced {
                            String::new()
                        } else {
                            "Unsynced lyrics · scroll to read".into()
                        };
                    }
                    Err(error) => {
                        state.lyrics.clear();
                        state.lyrics_synced = false;
                        state.lyric_status = error.status().into();
                    }
                }
                notify(&out, &state, hwnd);
            }
            continue;
        }
        let selected = manager.GetCurrentSession().ok();
        let changed = match (&binding, &selected) {
            (Some(a), Some(b)) => a.session != *b,
            (None, None) => false,
            _ => true,
        };
        if changed {
            binding = None;
            state = MediaState::default();
            if let Some(s) = selected {
                binding = Some(bind(s, &trigger)?);
            }
            last_key.clear();
        }
        let Some(bound) = &mut binding else {
            if let Some(worker) = &lyric_worker {
                worker.cancel();
            }
            last_key.clear();
            state = MediaState::default();
            if matches!(command, Command::Lyrics) {
                state.lyric_status = "Waiting for song information · retry".into();
            }
            notify(&out, &state, hwnd);
            continue;
        };
        state.available = true;
        let s = &bound.session;
        let mut track_changed = false;
        if last_key.is_empty() || matches!(command, Command::Properties) {
            let mut fresh = state.clone();
            if properties(s, &mut fresh).is_err() {
                state.lyric_status = "Waiting for song information · retry".into();
                notify(&out, &state, hwnd);
                continue;
            }
            state = fresh;
            let key = format!("{}|{}", state.title, state.source_artist);
            track_changed = key != last_key;
            last_key = key;
            if track_changed {
                if let Some(worker) = &lyric_worker {
                    worker.cancel();
                }
                state.lyrics.clear();
                state.lyrics_synced = false;
                state.lyric_status = "Open lyrics to search".into();
            }
        }
        match command {
            Command::Toggle => {
                let _ = s.TryTogglePlayPauseAsync().and_then(|x| x.get());
            }
            Command::Previous => {
                let _ = s.TrySkipPreviousAsync().and_then(|x| x.get());
            }
            Command::Next => {
                let _ = s.TrySkipNextAsync().and_then(|x| x.get());
            }
            Command::Seek(ms) => {
                let position = state.bounded(ms);
                if s.TryChangePlaybackPositionAsync(bound.clock.seek_ticks(position))
                    .and_then(|x| x.get())
                    .unwrap_or(false)
                {
                    bound
                        .clock
                        .accept_seek(&mut state, position, Instant::now());
                }
            }
            _ => {}
        }
        bound.clock.refresh(s, &mut state, track_changed);
        if matches!(command, Command::Lyrics) {
            request_lyrics(&mut lyric_worker, &trigger, &mut state, &last_key);
        }
        notify(&out, &state, hwnd);
    }
    let _ = manager.RemoveCurrentSessionChanged(token);
    Ok(())
}

pub fn fixture(root: &std::path::Path, seconds: u64) -> Result<()> {
    use windows::{
        Media::{Core::MediaSource, MediaPlaybackType, Playback::MediaPlayer},
        Storage::StorageFile,
    };
    std::fs::create_dir_all(root).ok();
    let path = root.join("silent.wav");
    let rate = 8000u32;
    let bytes = rate * 120 * 2;
    let mut wave = Vec::with_capacity(bytes as usize + 44);
    wave.extend(b"RIFF");
    wave.extend((36 + bytes).to_le_bytes());
    wave.extend(b"WAVEfmt ");
    wave.extend(16u32.to_le_bytes());
    wave.extend(1u16.to_le_bytes());
    wave.extend(1u16.to_le_bytes());
    wave.extend(rate.to_le_bytes());
    wave.extend((rate * 2).to_le_bytes());
    wave.extend(2u16.to_le_bytes());
    wave.extend(16u16.to_le_bytes());
    wave.extend(b"data");
    wave.extend(bytes.to_le_bytes());
    wave.resize(bytes as usize + 44, 0);
    std::fs::write(&path, wave).unwrap();
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.to_string_lossy().as_ref()))?
        .get()?;
    let player = MediaPlayer::new()?;
    player.SetVolume(0.0)?;
    player.SetSource(&MediaSource::CreateFromStorageFile(&file)?)?;
    let c = player.SystemMediaTransportControls()?;
    player.CommandManager()?.SetIsEnabled(false)?;
    c.SetIsEnabled(true)?;
    c.SetIsPlayEnabled(true)?;
    c.SetIsPauseEnabled(true)?;
    let control_player = player.clone();
    let button_token =
        c.ButtonPressed(&TypedEventHandler::new(
            move |_,
                  args: &Option<
                windows::Media::SystemMediaTransportControlsButtonPressedEventArgs,
            >| {
                if let Some(args) = args {
                    match args.Button()? {
                        windows::Media::SystemMediaTransportControlsButton::Play => {
                            control_player.Play()?
                        }
                        windows::Media::SystemMediaTransportControlsButton::Pause => {
                            control_player.Pause()?
                        }
                        _ => {}
                    }
                }
                Ok(())
            },
        ))?;
    let seek_player = player.clone();
    let seek_token = c.PlaybackPositionChangeRequested(&TypedEventHandler::new(
        move |_, args: &Option<windows::Media::PlaybackPositionChangeRequestedEventArgs>| {
            if let Some(args) = args {
                seek_player
                    .PlaybackSession()?
                    .SetPosition(args.RequestedPlaybackPosition()?)?;
            }
            Ok(())
        },
    ))?;
    let timeline = windows::Media::SystemMediaTransportControlsTimelineProperties::new()?;
    timeline.SetStartTime(windows::Foundation::TimeSpan { Duration: 0 })?;
    timeline.SetMinSeekTime(windows::Foundation::TimeSpan { Duration: 0 })?;
    timeline.SetEndTime(windows::Foundation::TimeSpan {
        Duration: 120 * 10_000_000,
    })?;
    timeline.SetMaxSeekTime(windows::Foundation::TimeSpan {
        Duration: 120 * 10_000_000,
    })?;
    let d = c.DisplayUpdater()?;
    d.SetType(MediaPlaybackType::Music)?;
    d.MusicProperties()?
        .SetTitle(&HSTRING::from("Luma native memory test"))?;
    d.MusicProperties()?
        .SetArtist(&HSTRING::from("Silent local fixture"))?;
    d.Update()?;
    player.Play()?;
    let until = Instant::now() + Duration::from_secs(seconds);
    let mut announced = false;
    let mut last_timeline = Instant::now() - Duration::from_secs(1);
    while Instant::now() < until {
        unsafe {
            let mut msg: windows_sys::Win32::UI::WindowsAndMessaging::MSG = std::mem::zeroed();
            while windows_sys::Win32::UI::WindowsAndMessaging::PeekMessageW(
                &mut msg,
                std::ptr::null_mut(),
                0,
                0,
                windows_sys::Win32::UI::WindowsAndMessaging::PM_REMOVE,
            ) != 0
            {
                windows_sys::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
                windows_sys::Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
            }
        }
        if last_timeline.elapsed() >= Duration::from_millis(100) {
            timeline.SetPosition(player.PlaybackSession()?.Position()?)?;
            c.UpdateTimelineProperties(&timeline)?;
            c.SetPlaybackStatus(
                if player.PlaybackSession()?.PlaybackState()?
                    == windows::Media::Playback::MediaPlaybackState::Playing
                {
                    windows::Media::MediaPlaybackStatus::Playing
                } else {
                    windows::Media::MediaPlaybackStatus::Paused
                },
            )?;
            last_timeline = Instant::now();
        }
        if !announced
            && player.PlaybackSession()?.PlaybackState()?
                == windows::Media::Playback::MediaPlaybackState::Playing
        {
            d.MusicProperties()?
                .SetTitle(&HSTRING::from("Luma native memory test"))?;
            d.MusicProperties()?
                .SetArtist(&HSTRING::from("Silent local fixture"))?;
            d.Update()?;
            std::fs::write(root.join("ready.txt"), std::process::id().to_string()).ok();
            announced = true;
        }
        thread::sleep(Duration::from_millis(30));
    }
    player.Pause()?;
    c.RemoveButtonPressed(button_token)?;
    c.RemovePlaybackPositionChangeRequested(seek_token)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(position: u64, updated_ms: i64) -> TimelineSample {
        TimelineSample {
            start_ticks: 0,
            duration: 180_000,
            position,
            updated: (UNIX_EPOCH_MS + updated_ms) * TICKS_PER_MS,
        }
    }

    struct Player {
        clock: PlaybackClock,
        state: MediaState,
        start: Instant,
    }
    impl Player {
        fn new() -> Self {
            Self {
                clock: PlaybackClock::default(),
                state: MediaState::default(),
                start: Instant::now(),
            }
        }
        fn at(&self, ms: u64) -> Instant {
            self.start + Duration::from_millis(ms)
        }
        fn observe(&mut self, ms: u64, packet: Option<TimelineSample>, playing: bool, rate: f64) {
            let now = self.at(ms);
            self.clock.observe(
                &mut self.state,
                packet,
                playing,
                rate,
                now,
                UNIX_EPOCH_MS + ms as i64,
            );
        }
        fn position(&self, ms: u64) -> u64 {
            self.state.position_at(self.at(ms))
        }
    }

    #[test]
    fn opening_lyrics_on_sparse_youtube_timeline_keeps_the_live_position() {
        let mut p = Player::new();
        let packet = sample(12_000, 0);
        p.observe(8_000, Some(packet), true, 1.25);
        assert_eq!(p.position(8_000), 22_000);
        p.observe(9_000, Some(packet), true, 1.25);
        p.observe(10_000, Some(sample(12_000, 10_000)), true, 1.25);
        assert_eq!(p.position(12_000), 27_000);
    }

    #[test]
    fn a_fresh_zero_at_the_end_restarts_a_looping_track() {
        let mut p = Player::new();
        p.observe(0, Some(sample(0, 0)), true, 1.0);
        p.observe(180_100, Some(sample(0, 0)), true, 1.0);
        assert_eq!(p.position(180_100), 180_000);
        p.observe(180_200, Some(sample(0, 180_000)), true, 1.0);
        assert_eq!(p.position(180_300), 300);
    }

    #[test]
    fn a_browser_pause_with_empty_timeline_does_not_reset_the_lyrics() {
        let mut p = Player::new();
        let live = sample(13, 0);
        p.observe(6367, Some(live), true, 1.);
        p.observe(13370, Some(live), true, 1.);
        let empty = TimelineSample {
            start_ticks: 0,
            duration: 0,
            position: 0,
            updated: 0,
        };
        p.observe(14_000, Some(empty), false, 0.);
        assert_eq!(p.position(20_000), 14_013);
        p.observe(20_000, Some(live), true, 1.);
        assert_eq!(p.position(21_000), 15_013);
    }

    #[test]
    fn sparse_pause_resume_and_speed_changes_are_continuous() {
        let mut p = Player::new();
        let packet = Some(sample(5_000, 0));
        p.observe(0, packet, true, 1.0);
        p.observe(2_300, packet, false, 0.0);
        assert_eq!(p.position(15_000), 7_300);
        p.observe(15_000, packet, true, 1.5);
        p.observe(17_000, None, true, 0.5);
        p.observe(18_000, packet, true, f64::NAN);
        assert_eq!(p.position(19_000), 11_300);
    }

    #[test]
    fn unknown_duration_does_not_pin_playback_or_seeking_to_zero() {
        let mut p = Player::new();
        let mut packet = sample(0, 0);
        packet.start_ticks = 1_000 * TICKS_PER_MS;
        packet.duration = 0;
        packet.updated = 0;
        p.observe(0, Some(packet), true, 1.0);
        assert_eq!(p.position(3_000), 3_000);
        let now = p.at(3_000);
        p.clock.accept_seek(&mut p.state, 42_000, now);
        assert_eq!(p.clock.seek_ticks(p.state.position), 43_000 * TICKS_PER_MS);
        packet.duration = 50_000;
        p.observe(4_000, Some(packet), true, 1.0);
        assert_eq!(p.position(5_000), 44_000);
        assert_eq!(p.position(12_000), 50_000);
    }

    #[test]
    fn lyric_seek_resists_late_heartbeats_and_allows_external_seeks_in_both_directions() {
        let mut p = Player::new();
        p.observe(0, Some(sample(12_000, 0)), true, 1.0);
        let now = p.at(2_000);
        p.clock.accept_seek(&mut p.state, 82_000, now);
        p.observe(2_010, Some(sample(12_000, 0)), true, 1.0);
        p.observe(2_040, Some(sample(13_980, 1_980)), true, 1.0);
        assert_eq!(p.position(2_050), 82_050);
        p.observe(2_100, Some(sample(82_075, 2_075)), true, 1.0);
        p.observe(2_130, Some(sample(14_050, 2_050)), true, 1.0);
        assert_eq!(p.position(2_150), 82_150);
        p.observe(3_000, Some(sample(9_000, 3_000)), true, 1.0);
        assert_eq!(p.position(3_500), 9_500);
        p.observe(4_000, Some(sample(110_000, 4_000)), false, 1.0);
        assert_eq!(p.position(7_000), 110_000);
    }

    #[test]
    fn new_track_cannot_inherit_the_previous_sparse_anchor() {
        let mut p = Player::new();
        let old = Some(sample(80_000, 0));
        p.observe(0, old, true, 1.0);
        let now = p.at(5_000);
        p.clock.new_track(&mut p.state, now, UNIX_EPOCH_MS + 5_000);
        p.observe(5_000, old, true, 1.0);
        assert_eq!(p.state.duration, 0);
        assert_eq!(p.position(5_400), 400);
        p.observe(5_500, Some(sample(300, 5_500)), true, 1.0);
        assert_eq!(p.position(6_000), 800);
    }
}
