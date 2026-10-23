//! Context detection reads device/session state and download metadata, never microphone samples.
use crate::*;
use std::{
    collections::BTreeMap,
    sync::mpsc::{self, Receiver, Sender},
    thread,
};
use windows::{
    core::Interface,
    Win32::{
        Media::Audio::{Endpoints::IAudioEndpointVolume, *},
        System::Com::*,
    },
};
use windows_sys::Win32::Storage::FileSystem::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Microphone {
    pub id: String,
    pub app: String,
    pub muted: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Download {
    pub name: String,
    pub bytes: u64,
    pub count: usize,
    pub stalled: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub microphone: Option<Microphone>,
    pub download: Option<Download>,
    pub finished: Option<String>,
    pub error: String,
}
#[derive(Default)]
pub struct MicrophoneNotice {
    session: Option<(String, String)>,
    pub until: Option<Instant>,
}
impl MicrophoneNotice {
    pub fn show(&mut self, mic: Option<&Microphone>, hover: bool, now: Instant) -> bool {
        let session = mic.map(|m| (m.id.clone(), m.app.clone()));
        if session != self.session {
            self.until = session.as_ref().map(|_| now + Duration::from_secs(4));
            self.session = session;
        }
        self.session.is_some() && (hover || self.until.is_some_and(|until| now < until))
    }
    pub fn dismiss(&mut self) {
        self.until = None;
    }
}
pub enum Command {
    Enable(bool),
    Features([bool; 2]),
    Mute(String, bool),
    Stop,
}
pub struct Worker {
    pub tx: Sender<Command>,
    pub rx: Receiver<Snapshot>,
    join: Option<thread::JoinHandle<()>>,
}
impl Worker {
    // Diagnostic command transport: exercises UI wiring without touching a real microphone.
    pub fn fixture() -> (Self, Receiver<Command>, Sender<Snapshot>) {
        let (tx, commands) = mpsc::channel();
        let (events, rx) = mpsc::channel();
        (Self { tx, rx, join: None }, commands, events)
    }
    pub fn start(hwnd: isize, enabled: bool, folder: PathBuf, audio: bool) -> Self {
        let (tx, commands) = mpsc::channel();
        let (events, rx) = mpsc::channel();
        let join = thread::spawn(move || unsafe {
            let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let mut downloads = Downloads::new(folder);
            let mut snapshot = Snapshot::default();
            let mut previous = Snapshot::default();
            let mut enabled = enabled;
            let mut features = [true; 2];
            let mut ticks = 0u32;
            loop {
                match commands.recv_timeout(Duration::from_secs(1)) {
                    Ok(Command::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Ok(Command::Enable(on)) => {
                        enabled = on;
                        if !on {
                            snapshot = Snapshot::default();
                        }
                        downloads.reset();
                    }
                    Ok(Command::Features(on)) => {
                        if features[0] != on[0] {
                            snapshot.microphone = None;
                            snapshot.error.clear();
                        }
                        if features[1] != on[1] {
                            snapshot.download = None;
                            snapshot.finished = None;
                            downloads.reset();
                        }
                        features = on;
                    }
                    Ok(Command::Mute(id, muted)) => {
                        if enabled && features[0] && audio {
                            snapshot.error = match set_mute(&id, muted) {
                                Ok(()) => String::new(),
                                Err(e) => format!("Could not change microphone: {e}"),
                            };
                            snapshot.microphone = microphone().ok().flatten();
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
                if enabled {
                    if features[0] && audio && com && ticks % 2 == 0 {
                        snapshot.microphone = microphone().ok().flatten();
                    }
                    if features[1] {
                        let (download, finished) = downloads.poll();
                        snapshot.download = download;
                        snapshot.finished = finished;
                    }
                }
                ticks = ticks.wrapping_add(1);
                if snapshot != previous {
                    previous = snapshot.clone();
                    if events.send(snapshot.clone()).is_err() {
                        break;
                    }
                    PostMessageW(hwnd as HWND, WM_CONTEXT_READY, 0, 0);
                }
            }
            if com {
                CoUninitialize();
            }
        });
        Self {
            tx,
            rx,
            join: Some(join),
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.tx.send(Command::Stop);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

pub fn downloads_folder() -> PathBuf {
    // Only tests may override the system Downloads folder.
    if std::env::var_os("LUMA_SYNTHETIC_INPUT").is_some() {
        return Store::new().root.join("downloads");
    }
    unsafe {
        let mut path = null_mut();
        if SHGetKnownFolderPath(&FOLDERID_Downloads, 0, null_mut(), &mut path) >= 0
            && !path.is_null()
        {
            let mut n = 0;
            while *path.add(n) != 0 {
                n += 1;
            }
            let value = PathBuf::from(String::from_utf16_lossy(std::slice::from_raw_parts(
                path, n,
            )));
            CoTaskMemFree(Some(path.cast()));
            return value;
        }
    }
    PathBuf::new()
}
unsafe fn device_id(device: &IMMDevice) -> windows::core::Result<String> {
    let id = device.GetId()?;
    let text = id.to_string();
    CoTaskMemFree(Some(id.0.cast()));
    Ok(text?)
}
unsafe fn microphone() -> windows::core::Result<Option<Microphone>> {
    let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let devices = enumerator.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
    for i in 0..devices.GetCount()? {
        let device = devices.Item(i)?;
        let Ok(manager) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
            continue;
        };
        let Ok(sessions) = manager.GetSessionEnumerator() else {
            continue;
        };
        for j in 0..sessions.GetCount()? {
            let session = sessions.GetSession(j)?;
            if session.GetState()? != AudioSessionStateActive {
                continue;
            }
            let session: IAudioSessionControl2 = session.cast()?;
            let pid = session.GetProcessId()?;
            if pid == 0 || pid == GetCurrentProcessId() {
                continue;
            }
            let Ok(volume) = device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) else {
                continue;
            };
            let path = foreground::process_image(pid).unwrap_or_default();
            let app = path
                .rsplit(['\\', '/'])
                .next()
                .unwrap_or("")
                .trim_end_matches(".exe")
                .to_owned();
            return Ok(Some(Microphone {
                id: device_id(&device)?,
                app,
                muted: volume.GetMute()?.as_bool(),
            }));
        }
    }
    Ok(None)
}
unsafe fn set_mute(id: &str, muted: bool) -> windows::core::Result<()> {
    // Revalidate a currently active input session before changing its device-level mute.
    let active = microphone()?;
    if !active.is_some_and(|mic| mic.id == id) {
        return Err(windows::core::Error::from_hresult(windows::core::HRESULT(
            0x80070490u32 as i32,
        )));
    }
    let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let device = enumerator.GetDevice(&windows::core::HSTRING::from(id))?;
    let volume: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
    volume.SetMute(muted, null())
}
fn temporary(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    [".crdownload", ".part", ".download"]
        .iter()
        .any(|ext| name.ends_with(ext))
}
fn destination(name: &str) -> String {
    for suffix in [".crdownload", ".part", ".download"] {
        if name.to_ascii_lowercase().ends_with(suffix) {
            return name[..name.len() - suffix.len()].to_owned();
        }
    }
    name.to_owned()
}
#[derive(Clone)]
struct File {
    bytes: u64,
    modified: Option<std::time::SystemTime>,
    active: bool,
    last_change: Instant,
}
struct Downloads {
    folder: PathBuf,
    watch: HANDLE,
    files: BTreeMap<String, File>,
    initialized: bool,
}
impl Downloads {
    unsafe fn new(folder: PathBuf) -> Self {
        let watch = if folder.is_absolute() {
            FindFirstChangeNotificationW(
                wide(&folder).as_ptr(),
                0,
                FILE_NOTIFY_CHANGE_FILE_NAME
                    | FILE_NOTIFY_CHANGE_SIZE
                    | FILE_NOTIFY_CHANGE_LAST_WRITE,
            )
        } else {
            INVALID_HANDLE_VALUE
        };
        Self {
            folder,
            watch,
            files: BTreeMap::new(),
            initialized: false,
        }
    }
    fn reset(&mut self) {
        self.initialized = false;
        self.files.clear();
    }
    fn scan(&self) -> Option<BTreeMap<String, (u64, Option<std::time::SystemTime>)>> {
        let dir = std::fs::read_dir(&self.folder).ok()?;
        let mut files = BTreeMap::new();
        for entry in dir.flatten().take(4096) {
            let name = entry.file_name().to_string_lossy().to_string();
            if !temporary(&name) {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_file() {
                files.insert(name, (meta.len(), meta.modified().ok()));
            }
            if files.len() >= 64 {
                break;
            }
        }
        Some(files)
    }
    fn poll(&mut self) -> (Option<Download>, Option<String>) {
        let signaled = unsafe {
            self.watch != INVALID_HANDLE_VALUE
                && WaitForSingleObject(self.watch, 0) == WAIT_OBJECT_0
        };
        if signaled {
            unsafe {
                FindNextChangeNotification(self.watch);
            }
        }
        let active = self
            .files
            .values()
            .any(|f| f.active && f.last_change.elapsed() < Duration::from_secs(1800));
        if !self.initialized || signaled || active || self.watch == INVALID_HANDLE_VALUE {
            if let Some(files) = self.scan() {
                let now = Instant::now();
                let mut next = BTreeMap::new();
                let mut finished = None;
                for (name, (bytes, modified)) in files {
                    let old = self.files.get(&name);
                    let changed = old.is_none_or(|f| f.bytes != bytes || f.modified != modified);
                    next.insert(
                        name,
                        File {
                            bytes,
                            modified,
                            active: self.initialized && (changed || old.is_some_and(|f| f.active)),
                            last_change: if changed {
                                now
                            } else {
                                old.map(|f| f.last_change).unwrap_or(now)
                            },
                        },
                    );
                }
                if self.initialized {
                    for (name, file) in &self.files {
                        if file.active && !next.contains_key(name) {
                            let dest = destination(name);
                            if self
                                .folder
                                .join(&dest)
                                .metadata()
                                .is_ok_and(|m| m.is_file() && m.len() >= file.bytes && m.len() > 0)
                            {
                                finished = Some(dest);
                            }
                        }
                    }
                }
                self.files = next;
                self.initialized = true;
                return (self.summary(), finished);
            }
        }
        (self.summary(), None)
    }
    fn summary(&self) -> Option<Download> {
        let active: Vec<_> = self
            .files
            .iter()
            .filter(|(_, f)| f.active && f.last_change.elapsed() < Duration::from_secs(1800))
            .collect();
        let (name, _) = active.first()?;
        Some(Download {
            name: destination(name),
            bytes: active
                .iter()
                .fold(0u64, |total, (_, f)| total.saturating_add(f.bytes)),
            count: active.len(),
            stalled: active
                .iter()
                .all(|(_, f)| f.last_change.elapsed() > Duration::from_secs(12)),
        })
    }
}
impl Drop for Downloads {
    fn drop(&mut self) {
        if self.watch != INVALID_HANDLE_VALUE {
            unsafe {
                FindCloseChangeNotification(self.watch);
            }
        }
    }
}
pub fn bytes(value: u64) -> String {
    if value >= 1024 * 1024 {
        format!("{:.1} MB", value as f64 / 1048576.0)
    } else {
        format!("{} KB", value / 1024)
    }
}
pub fn meeting_app(app: &str) -> bool {
    [
        "zoom",
        "teams",
        "ms-teams",
        "webex",
        "ciscocollabhost",
        "discord",
        "slack",
        "skype",
    ]
    .contains(&app.to_ascii_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn microphone_notice_does_not_renew_for_polling_or_mute_changes() {
        let mut notice = MicrophoneNotice::default();
        let now = Instant::now();
        let mut mic = Microphone {
            id: "input".into(),
            app: "Zoom".into(),
            muted: true,
        };
        assert!(notice.show(Some(&mic), false, now));
        let deadline = notice.until;
        for second in 1..4 {
            mic.muted = !mic.muted;
            assert!(notice.show(Some(&mic), false, now + Duration::from_secs(second)));
            assert_eq!(notice.until, deadline);
        }
        for second in [4, 8, 60, 3600] {
            assert!(!notice.show(Some(&mic), false, now + Duration::from_secs(second)));
        }
        assert!(notice.show(Some(&mic), true, now + Duration::from_secs(3601)));
        assert!(!notice.show(Some(&mic), false, now + Duration::from_secs(3602)));
    }
    #[test]
    fn microphone_leave_stays_dismissed_until_hover_or_a_new_session() {
        let mut notice = MicrophoneNotice::default();
        let now = Instant::now();
        let mic = Microphone {
            id: "input".into(),
            app: "Zoom".into(),
            muted: false,
        };
        assert!(notice.show(Some(&mic), false, now));
        notice.dismiss();
        assert!(!notice.show(Some(&mic), false, now + Duration::from_millis(100)));
        assert!(notice.show(Some(&mic), true, now + Duration::from_secs(1)));
        assert!(!notice.show(None, false, now + Duration::from_secs(2)));
        assert!(notice.show(Some(&mic), false, now + Duration::from_secs(3)));
    }
    #[test]
    fn temp_names_and_meeting_labels() {
        assert!(temporary("Test.CRDOWNLOAD"));
        assert!(temporary("a.part"));
        assert!(!temporary("report.pdf"));
        assert_eq!(destination("test.zip.part"), "test.zip");
        assert!(meeting_app("ms-teams"));
        assert!(!meeting_app("chrome"));
    }
    #[test]
    fn download_baseline_growth_completion_and_cancel() {
        let root = std::env::temp_dir().join(format!(
            "luma-context-{}-{}",
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap()
        ));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("old.part"), b"old").unwrap();
        let mut d = unsafe { Downloads::new(root.clone()) };
        assert!(d.poll().0.is_none());
        std::fs::write(root.join("test.zip.crdownload"), b"12345").unwrap();
        d.watch = {
            if d.watch != INVALID_HANDLE_VALUE {
                unsafe {
                    FindCloseChangeNotification(d.watch);
                }
            }
            INVALID_HANDLE_VALUE
        };
        let item = d.poll().0.unwrap();
        assert_eq!(item.bytes, 5);
        assert_eq!(item.count, 1);
        std::fs::write(root.join("test.zip.crdownload"), b"123456789").unwrap();
        assert_eq!(d.poll().0.unwrap().bytes, 9);
        std::fs::rename(root.join("test.zip.crdownload"), root.join("test.zip")).unwrap();
        let (active, done) = d.poll();
        assert!(active.is_none());
        assert_eq!(done.as_deref(), Some("test.zip"));
        std::fs::write(root.join("cancel.part"), b"123").unwrap();
        assert!(d.poll().0.is_some());
        std::fs::remove_file(root.join("cancel.part")).unwrap();
        assert!(d.poll().1.is_none());
        for name in ["old.part", "test.zip"] {
            std::fs::remove_file(root.join(name)).unwrap();
        }
        std::fs::remove_dir(root).unwrap();
    }
}

pub fn integration_check(root: &std::path::Path) -> Result<Vec<String>, String> {
    let folder = root.join("downloads");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    std::fs::write(folder.join("old.part"), b"old baseline").map_err(|e| e.to_string())?;
    let worker = Worker::start(0, true, folder.clone(), false);
    let wait = |test: &dyn Fn(&Snapshot) -> bool| -> Result<Snapshot, String> {
        let until = Instant::now() + Duration::from_secs(7);
        while Instant::now() < until {
            if let Ok(s) = worker.rx.recv_timeout(Duration::from_millis(250)) {
                if test(&s) {
                    return Ok(s);
                }
            }
        }
        Err("Context worker did not report the expected directory state".into())
    };
    thread::sleep(Duration::from_millis(1250));
    if worker.rx.try_recv().is_ok() {
        return Err("Pre-existing partial download produced an activity card".into());
    }
    std::fs::write(folder.join("fixture.zip.crdownload"), vec![1u8; 8192])
        .map_err(|e| e.to_string())?;
    wait(&|s| {
        s.download
            .as_ref()
            .is_some_and(|d| d.bytes == 8192 && d.name == "fixture.zip" && d.count == 1)
    })?;
    std::fs::write(folder.join("fixture.zip.crdownload"), vec![1u8; 16384])
        .map_err(|e| e.to_string())?;
    wait(&|s| s.download.as_ref().is_some_and(|d| d.bytes == 16384))?;
    std::fs::rename(
        folder.join("fixture.zip.crdownload"),
        folder.join("fixture.zip"),
    )
    .map_err(|e| e.to_string())?;
    wait(&|s| s.finished.as_deref() == Some("fixture.zip") && s.download.is_none())?;
    std::fs::write(folder.join("cancel.part"), b"cancel me").map_err(|e| e.to_string())?;
    wait(&|s| s.download.is_some())?;
    worker
        .tx
        .send(Command::Features([true, false]))
        .map_err(|e| e.to_string())?;
    wait(&|s| s.download.is_none() && s.finished.is_none())?;
    std::fs::write(folder.join("cancel.part"), vec![2u8; 4000]).map_err(|e| e.to_string())?;
    thread::sleep(Duration::from_millis(1200));
    if worker
        .rx
        .try_iter()
        .any(|s| s.download.is_some() || s.finished.is_some())
    {
        return Err("Disabled download feature still produced a card".into());
    }
    worker
        .tx
        .send(Command::Features([true, true]))
        .map_err(|e| e.to_string())?;
    // Let the re-enabled monitor establish its silent baseline before a new file arrives.
    thread::sleep(Duration::from_millis(1200));
    std::fs::write(folder.join("enabled.part"), b"new download").map_err(|e| e.to_string())?;
    wait(&|s| s.download.is_some())?;
    worker
        .tx
        .send(Command::Enable(false))
        .map_err(|e| e.to_string())?;
    wait(&|s| s.download.is_none() && s.finished.is_none())?;
    drop(worker);
    Ok(vec![
        "PASS existing partial files are silent at startup".into(),
        "PASS native directory event detects a new browser partial download".into(),
        "PASS growing partial file updates the downloaded byte count".into(),
        "PASS final rename reports completion without a fabricated percentage".into(),
        "PASS disabling activity detection clears the card and the worker exits cleanly".into(),
        "PASS independent download toggle stops monitoring and re-enables with a silent baseline"
            .into(),
    ])
}
