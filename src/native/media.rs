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
        (self.position
            + if self.playing {
                self.sampled.elapsed().as_millis() as u64
            } else {
                0
            })
        .min(self.duration)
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
fn timeline(session: &GlobalSystemMediaTransportControlsSession, state: &mut MediaState) {
    if let Ok(t) = session.GetTimelineProperties() {
        state.duration = (t.EndTime().unwrap_or_default().Duration
            - t.StartTime().unwrap_or_default().Duration)
            .max(0) as u64
            / 10000;
        state.position = t.Position().unwrap_or_default().Duration.max(0) as u64 / 10000;
        state.sampled = Instant::now();
    }
    state.playing = session
        .GetPlaybackInfo()
        .and_then(|p| p.PlaybackStatus())
        .ok()
        == Some(GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing);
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
    timeline(session, state);
    Ok(())
}
fn request_lyrics(
    worker: &mut Option<lyrics::Worker>,
    trigger: &Sender<Command>,
    state: &mut MediaState,
    key: &str,
) {
    if !state.available {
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
    let mut want_lyrics = false;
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
            if let Some(s) = selected {
                binding = Some(bind(s, &trigger)?);
            }
            last_key.clear();
        }
        let Some(bound) = &binding else {
            if let Some(worker) = &lyric_worker {
                worker.cancel();
            }
            last_key.clear();
            state = MediaState::default();
            notify(&out, &state, hwnd);
            continue;
        };
        state.available = true;
        let s = &bound.session;
        let mut track_changed = false;
        if changed || matches!(command, Command::Properties | Command::Lyrics) {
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
                let _ = s
                    .TryChangePlaybackPositionAsync((ms.min(state.duration) * 10000) as i64)
                    .and_then(|x| x.get());
            }
            Command::Lyrics => {
                want_lyrics = true;
                request_lyrics(&mut lyric_worker, &trigger, &mut state, &last_key);
            }
            Command::Properties => {
                if track_changed && want_lyrics {
                    request_lyrics(&mut lyric_worker, &trigger, &mut state, &last_key);
                }
            }
            _ => {}
        }
        timeline(s, &mut state);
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
