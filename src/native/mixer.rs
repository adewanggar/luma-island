//! Per-application render-session volumes. COM objects never leave the worker thread.
use crate::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::mpsc::{self, Receiver, Sender, SyncSender},
    thread,
};
use windows::{
    core::{Interface, PWSTR},
    Win32::{Media::Audio::*, System::Com::*},
};
pub const WIDTH: f32 = 520.0;
pub const HEIGHT: f32 = 248.0;
pub const SLIDER_X: f32 = 212.0;
pub const SLIDER_W: f32 = 174.0;
const VISIBLE_ROWS: usize = 4;
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub volume: f32,
    pub muted: bool,
    pub mixed: bool,
    pub partly_muted: bool,
    pub active: bool,
    pub sessions: usize,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub rows: Vec<Row>,
    pub outputs: usize,
    pub status: String,
    pub ack: u64,
}
#[derive(Clone, Debug)]
pub enum Control {
    Volume(f32),
    Mute(bool),
}
#[derive(Clone, Debug)]
pub enum Command {
    Visible(bool),
    Change {
        seq: u64,
        id: String,
        control: Control,
    },
    Stop,
}
pub struct Worker {
    pub tx: Sender<Command>,
    pub rx: Receiver<Snapshot>,
    join: Option<thread::JoinHandle<()>>,
}
impl Worker {
    pub fn fixture() -> (Self, Receiver<Command>, SyncSender<Snapshot>) {
        let (tx, cmd) = mpsc::channel();
        let (out, rx) = mpsc::sync_channel(1);
        (Self { tx, rx, join: None }, cmd, out)
    }
    pub fn start(hwnd: isize) -> Result<Self, String> {
        let (tx, cmd) = mpsc::channel();
        let (out, rx) = mpsc::sync_channel(1);
        let join = thread::Builder::new()
            .name("Luma volume mixer".into())
            .stack_size(512 * 1024)
            .spawn(move || unsafe {
                let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
                if !initialized {
                    return;
                }
                run(hwnd, cmd, out);
                CoUninitialize();
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            tx,
            rx,
            join: Some(join),
        })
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
struct Member {
    instance: String,
    id: String,
    name: String,
    pid: u32,
    control: IAudioSessionControl2,
    simple: ISimpleAudioVolume,
    volume: f32,
    muted: bool,
    active: bool,
}
unsafe fn string(value: PWSTR) -> String {
    let text = value.to_string().unwrap_or_default();
    CoTaskMemFree(Some(value.0.cast()));
    text
}
fn label(path: &str) -> String {
    let stem = path
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
        .trim_end_matches(".exe");
    match stem.to_ascii_lowercase().as_str() {
        "chrome" => "Chrome".into(),
        "msedge" => "Microsoft Edge".into(),
        "spotify" => "Spotify".into(),
        "discord" => "Discord".into(),
        "firefox" => "Firefox".into(),
        "system" => "System sounds".into(),
        _ => stem.chars().take(80).collect(),
    }
}
unsafe fn enumerate() -> windows::core::Result<(Vec<Member>, usize)> {
    let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let devices = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
    let count = devices.GetCount()?.min(32);
    let mut members = vec![];
    let mut seen = BTreeSet::new();
    let mut paths = BTreeMap::new();
    for i in 0..count {
        let Ok(device) = devices.Item(i) else {
            continue;
        };
        let endpoint = device
            .GetId()
            .map(|p| string(p))
            .unwrap_or_else(|_| format!("endpoint-{i}"));
        let Ok(manager) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
            continue;
        };
        let Ok(sessions) = manager.GetSessionEnumerator() else {
            continue;
        };
        let Ok(number) = sessions.GetCount() else {
            continue;
        };
        for j in 0..number.min(512) {
            if members.len() >= 512 {
                break;
            }
            let Ok(base) = sessions.GetSession(j) else {
                continue;
            };
            let Ok(state) = base.GetState() else {
                continue;
            };
            if state == AudioSessionStateExpired {
                continue;
            }
            let Ok(control) = base.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(simple) = base.cast::<ISimpleAudioVolume>() else {
                continue;
            };
            let Ok(raw) = control.GetSessionInstanceIdentifier() else {
                continue;
            };
            let instance = string(raw);
            if instance.is_empty() || !seen.insert((endpoint.clone(), instance.clone())) {
                continue;
            }
            let Ok(volume) = simple.GetMasterVolume() else {
                continue;
            };
            if !volume.is_finite() {
                continue;
            }
            let Ok(muted) = simple.GetMute() else {
                continue;
            };
            let pid = control.GetProcessId().unwrap_or(0);
            let system = control.IsSystemSoundsSession().0 == 0;
            let path = paths
                .entry(pid)
                .or_insert_with(|| foreground::process_image(pid).unwrap_or_default());
            let (id, name) = if system {
                ("system-sounds".into(), "System sounds".into())
            } else if !path.is_empty() {
                (format!("app:{}", path.to_ascii_lowercase()), label(path))
            } else {
                let title = base.GetDisplayName().map(|p| string(p)).unwrap_or_default();
                (
                    format!("session:{instance}"),
                    if title.is_empty() || title.starts_with('@') {
                        format!("Application {pid}")
                    } else {
                        title.chars().take(80).collect()
                    },
                )
            };
            members.push(Member {
                instance,
                id,
                name,
                pid,
                control,
                simple,
                volume: volume.clamp(0., 1.),
                muted: muted.as_bool(),
                active: state == AudioSessionStateActive,
            });
        }
    }
    Ok((members, count as usize))
}
fn summarize<'a>(rows: impl Iterator<Item = (&'a str, &'a str, f32, bool, bool)>) -> Vec<Row> {
    let mut groups: BTreeMap<String, Vec<(&str, f32, bool, bool)>> = BTreeMap::new();
    for (id, name, volume, mute, active) in rows {
        groups
            .entry(id.into())
            .or_default()
            .push((name, volume, mute, active));
    }
    let mut out: Vec<_> = groups
        .into_iter()
        .take(128)
        .map(|(id, items)| {
            let max = items.iter().map(|r| r.1).fold(0.0_f32, f32::max);
            let min = items.iter().map(|r| r.1).fold(1.0_f32, f32::min);
            let muted = items.iter().all(|r| r.2);
            let some = items.iter().any(|r| r.2);
            Row {
                id,
                name: items[0].0.into(),
                volume: max,
                muted,
                mixed: max - min > 0.005,
                partly_muted: some && !muted,
                active: items.iter().any(|r| r.3),
                sessions: items.len(),
            }
        })
        .collect();
    out.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.id.cmp(&b.id))
    });
    out
}
fn snapshot(members: &[Member], outputs: usize, status: String, ack: u64) -> Snapshot {
    Snapshot {
        rows: summarize(
            members
                .iter()
                .map(|m| (m.id.as_str(), m.name.as_str(), m.volume, m.muted, m.active)),
        ),
        outputs,
        status,
        ack,
    }
}
unsafe fn change(members: &mut [Member], id: &str, control: &Control) -> Result<(), String> {
    if matches!(control,Control::Volume(v)if !v.is_finite()) {
        return Err("Invalid volume value".into());
    }
    let (mut targets, mut changed) = (0, 0);
    for member in members.iter_mut().filter(|m| m.id == id) {
        targets += 1;
        // Session identities are revalidated before each write; ended/replaced sessions are skipped.
        if member
            .control
            .GetState()
            .map_or(true, |s| s == AudioSessionStateExpired)
        {
            continue;
        }
        let Ok(raw) = member.control.GetSessionInstanceIdentifier() else {
            continue;
        };
        if string(raw) != member.instance {
            continue;
        }
        let result = match control {
            Control::Volume(v) => member.simple.SetMasterVolume(v.clamp(0., 1.), null()),
            Control::Mute(on) => member.simple.SetMute(*on, null()),
        };
        if result.is_ok() {
            changed += 1;
            member.volume = member.simple.GetMasterVolume().unwrap_or(member.volume);
            member.muted = member
                .simple
                .GetMute()
                .map(|b| b.as_bool())
                .unwrap_or(member.muted);
        }
    }
    if targets == 0 {
        Err("This app's audio session has ended.".into())
    } else if changed != targets {
        Err("Some sessions changed or are unavailable. Mixer will refresh.".into())
    } else {
        Ok(())
    }
}
unsafe fn run(hwnd: isize, commands: Receiver<Command>, out: SyncSender<Snapshot>) {
    let mut visible = false;
    let mut members = vec![];
    let mut outputs = 0;
    let mut ack = 0;
    let mut status = String::new();
    let mut scan = Instant::now();
    loop {
        let wait = if visible {
            Duration::from_millis(500)
        } else {
            Duration::from_secs(3600)
        };
        match commands.recv_timeout(wait) {
            Ok(Command::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Ok(Command::Visible(on)) => {
                visible = on;
                members.clear();
                scan = Instant::now();
            }
            Ok(Command::Change { seq, id, control }) => {
                ack = seq;
                if visible {
                    status = change(&mut members, &id, &control)
                        .err()
                        .unwrap_or_default();
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if !visible {
            continue;
        }
        if Instant::now() >= scan {
            match enumerate() {
                Ok((rows, n)) => {
                    members = rows;
                    outputs = n;
                    status = if n == 0 {
                        "Connect an audio output device.".into()
                    } else {
                        String::new()
                    };
                }
                Err(_) => {
                    members.clear();
                    status = "Windows audio is unavailable. Retrying…".into();
                }
            }
            scan = Instant::now() + Duration::from_secs(1);
        }
        if out
            .try_send(snapshot(&members, outputs, status.clone(), ack))
            .is_ok()
            && hwnd != 0
        {
            PostMessageW(hwnd as _, crate::WM_MIXER_READY, 0, 0);
        }
    }
}
struct Pending {
    seq: u64,
    level: Option<f32>,
    muted: Option<bool>,
}
#[derive(Default)]
pub struct Mixer {
    pub worker: Option<Worker>,
    pub snapshot: Snapshot,
    pub visible: bool,
    pub scroll: usize,
    pub drag: Option<String>,
    seq: u64,
    pending: BTreeMap<String, Pending>,
}
impl Mixer {
    pub fn rows(&self) -> Vec<Row> {
        let mut rows = self.snapshot.rows.clone();
        for row in &mut rows {
            if let Some(p) = self.pending.get(&row.id) {
                if let Some(v) = p.level {
                    row.volume = v;
                    row.mixed = false;
                }
                if let Some(v) = p.muted {
                    row.muted = v;
                    row.partly_muted = false;
                }
            }
        }
        rows
    }
    fn send(&mut self, id: String, control: Control) {
        let Some(worker) = &self.worker else {
            return;
        };
        self.seq = self.seq.wrapping_add(1);
        if worker
            .tx
            .send(Command::Change {
                seq: self.seq,
                id: id.clone(),
                control: control.clone(),
            })
            .is_err()
        {
            self.snapshot.status = "Audio worker stopped. Reopen the mixer.".into();
            return;
        }
        let p = self.pending.entry(id).or_insert(Pending {
            seq: self.seq,
            level: None,
            muted: None,
        });
        p.seq = self.seq;
        match control {
            Control::Volume(v) => p.level = Some(v),
            Control::Mute(v) => p.muted = Some(v),
        }
    }
    pub fn poll(&mut self) {
        if let Some(worker) = &self.worker {
            while let Ok(s) = worker.rx.try_recv() {
                self.pending.retain(|_, p| p.seq > s.ack);
                self.snapshot = s;
            }
        }
    }
    pub fn stop(&mut self) {
        self.drag = None;
        self.worker = None;
        self.visible = false;
        self.pending.clear();
        self.snapshot = Snapshot::default();
    }
}
pub fn fraction(x: f32, left: f32) -> f32 {
    if x.is_finite() {
        ((x - left - SLIDER_X) / SLIDER_W).clamp(0., 1.)
    } else {
        0.0
    }
}
pub unsafe fn begin(a: &mut App, index: usize, x: f32) {
    if let Some(row) = a.mixer.rows().get(index) {
        a.mixer.drag = Some(row.id.clone());
        drag(a, x);
    }
}
pub unsafe fn drag(a: &mut App, x: f32) {
    if let Some(id) = a.mixer.drag.clone() {
        a.closing = None;
        a.mixer
            .send(id, Control::Volume(fraction(x, (640. - WIDTH) / 2.)));
        a.draw();
    }
}
pub unsafe fn end(a: &mut App, x: f32) {
    drag(a, x);
    a.mixer.drag = None;
    if !a.hover {
        a.closing = Some(Instant::now());
        a.animate();
    }
}
pub unsafe fn mute(a: &mut App, index: usize) {
    if let Some(row) = a.mixer.rows().get(index) {
        a.mixer.send(row.id.clone(), Control::Mute(!row.muted));
        a.draw();
    }
}
pub unsafe fn scroll(a: &mut App, delta: i32) {
    let max = a.mixer.snapshot.rows.len().saturating_sub(VISIBLE_ROWS);
    a.mixer.scroll = if delta < 0 {
        (a.mixer.scroll + 1).min(max)
    } else {
        a.mixer.scroll.saturating_sub(1)
    };
    a.draw();
}
pub unsafe fn draw(a: &mut App, r: &mut Renderer) {
    let hits = a.hits.len();
    r.text("Per-app volume", 36., 34., 200., 10., false, DIM);
    let rows = a.mixer.rows();
    a.mixer.scroll = a.mixer.scroll.min(rows.len().saturating_sub(VISIBLE_ROWS));
    if rows.is_empty() {
        r.centered_text(
            if a.mixer.snapshot.status.is_empty() {
                "Play audio in an app to see it here."
            } else {
                &a.mixer.snapshot.status
            },
            WIDTH / 2.,
            91.,
            440.,
            13.,
            false,
            WHITE,
        );
        r.centered_text(
            "Spotify, browsers, Discord and games.",
            WIDTH / 2.,
            121.,
            440.,
            11.,
            false,
            DIM,
        );
    }
    r.mixer_icons(&rows);
    for (slot, (index, row)) in rows
        .iter()
        .enumerate()
        .skip(a.mixer.scroll)
        .take(VISIBLE_ROWS)
        .enumerate()
    {
        let y = 56. + slot as f32 * 40.;
        if !r.app_icon(&row.id, 36., y + 1.) {
            r.round_rect(36., y + 1., 24., 24., 7., 0xff24252a, None);
            let initial: String = row
                .name
                .chars()
                .take(1)
                .flat_map(char::to_uppercase)
                .collect();
            r.centered_text(&initial, 48., y + 5., 22., 11., true, MINT);
        }
        r.text(&row.name, 70., y, 132., 12., true, WHITE);
        let detail = if row.muted {
            "Muted".into()
        } else if row.partly_muted {
            "Some sessions muted".into()
        } else {
            format!(
                "{}{}",
                if row.active { "Playing" } else { "Idle" },
                if row.sessions > 1 {
                    format!(" · {} sessions", row.sessions)
                } else {
                    String::new()
                }
            )
        };
        r.text(&detail, 70., y + 16., 132., 10., false, DIM);
        let center = y + 15.;
        r.round_rect(SLIDER_X, center - 2., SLIDER_W, 4., 2., 0xff30343e, None);
        r.round_rect(
            SLIDER_X,
            center - 2.,
            SLIDER_W * row.volume,
            4.,
            2.,
            if row.muted { DIM } else { MINT },
            None,
        );
        r.ellipse(
            SLIDER_X + SLIDER_W * row.volume - 4.,
            center - 4.,
            8.,
            8.,
            WHITE,
        );
        r.text(
            &if row.mixed {
                "Mixed".into()
            } else {
                format!("{:.0}%", row.volume * 100.)
            },
            396.,
            y + 8.,
            43.,
            10.,
            false,
            if row.mixed { DIM } else { WHITE },
        );
        a.hits.push(Hit {
            x: r.ox + SLIDER_X - 6.,
            y: y + 1.,
            w: SLIDER_W + 12.,
            h: 29.,
            action: Action::MixerLevel(index),
        });
        ui::button(
            a,
            r,
            "",
            450.,
            y + 1.,
            28.,
            26.,
            0,
            Action::MixerMute(index),
        );
        let zoom = a.button_zoom(Action::MixerMute(index));
        let (cx, cy) = (464., y + 14.);
        let color = if row.muted { DIM } else { MINT };
        r.rect(cx - 6. * zoom, cy - 2. * zoom, 3. * zoom, 4. * zoom, color);
        r.triangle(
            [
                (cx - 3. * zoom, cy - 2. * zoom),
                (cx + 1. * zoom, cy - 6. * zoom),
                (cx + 1. * zoom, cy + 6. * zoom),
            ],
            color,
        );
        if row.muted {
            r.line(
                cx + 4. * zoom,
                cy - 2. * zoom,
                cx + 8. * zoom,
                cy + 2. * zoom,
                color,
                1.2,
            );
            r.line(
                cx + 4. * zoom,
                cy + 2. * zoom,
                cx + 8. * zoom,
                cy - 2. * zoom,
                color,
                1.2,
            );
        } else {
            r.line(
                cx + 5. * zoom,
                cy - 3. * zoom,
                cx + 7. * zoom,
                cy,
                color,
                1.2,
            );
            r.line(
                cx + 7. * zoom,
                cy,
                cx + 5. * zoom,
                cy + 3. * zoom,
                color,
                1.2,
            );
        }
        if slot < 3 {
            r.line(36., y + 36., 498., y + 36., 0xff22252b, 1.);
        }
    }
    let status = if !a.mixer.snapshot.status.is_empty() {
        a.mixer.snapshot.status.clone()
    } else {
        format!(
            "{} apps · {} output{}{}",
            rows.len(),
            a.mixer.snapshot.outputs,
            if a.mixer.snapshot.outputs == 1 {
                ""
            } else {
                "s"
            },
            if rows.len() > VISIBLE_ROWS {
                " · Scroll for more"
            } else {
                ""
            }
        )
    };
    r.text(&status, 36., 218., 418., 10., false, DIM);
    if a.transition.is_some() || a.open_anim.is_some() {
        a.hits.truncate(hits);
    }
}

struct Stream {
    client: IAudioClient,
    volume: ISimpleAudioVolume,
    instance: String,
}
impl Stream {
    unsafe fn new(device: &IMMDevice) -> windows::core::Result<Self> {
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
        let format = client.GetMixFormat()?;
        let guid = CoCreateGuid()?;
        let initialized = client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_NOPERSIST,
            1000000,
            0,
            format,
            Some(&guid),
        );
        CoTaskMemFree(Some(format.cast()));
        initialized?;
        let render: IAudioRenderClient = client.GetService()?;
        let count = client.GetBufferSize()?;
        let _ = render.GetBuffer(count)?;
        render.ReleaseBuffer(count, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)?;
        let volume = client.GetService::<ISimpleAudioVolume>()?;
        let control = client
            .GetService::<IAudioSessionControl>()?
            .cast::<IAudioSessionControl2>()?;
        let instance = string(control.GetSessionInstanceIdentifier()?);
        client.Start()?;
        Ok(Self {
            client,
            volume,
            instance,
        })
    }
}
impl Drop for Stream {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}
pub fn integration_check() -> Result<Vec<String>, String> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED)
            .ok()
            .map_err(|e| e.to_string())?;
        let result = (|| -> Result<Vec<String>, String> {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| e.to_string())?;
            let device = match enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) {
                Ok(d) => d,
                Err(_) => {
                    return Ok(vec![
                        "SKIP native mixer: no playback endpoint available".into()
                    ])
                }
            };
            let one = Stream::new(&device).map_err(|e| e.to_string())?;
            let two = Stream::new(&device).map_err(|e| e.to_string())?;
            let (mut members, _) = enumerate().map_err(|e| e.to_string())?;
            members.retain(|m| {
                m.pid == GetCurrentProcessId()
                    && (m.instance == one.instance || m.instance == two.instance)
            });
            if members.len() != 2 {
                return Err(format!(
                    "Owned audio session enumeration returned {} of 2 sessions",
                    members.len()
                ));
            }
            let id = members[0].id.clone();
            if members.iter().any(|m| m.id != id) {
                return Err("Owned sessions did not group by application".into());
            }
            change(&mut members, &id, &Control::Volume(0.37))?;
            for v in [&one.volume, &two.volume] {
                if (v.GetMasterVolume().map_err(|e| e.to_string())? - 0.37).abs() > 0.01 {
                    return Err("Owned session volume mismatch".into());
                }
            }
            change(&mut members, &id, &Control::Mute(true))?;
            if !one.volume.GetMute().map_err(|e| e.to_string())?.as_bool()
                || !two.volume.GetMute().map_err(|e| e.to_string())?.as_bool()
            {
                return Err("Owned mute mismatch".into());
            }
            one.volume
                .SetMasterVolume(0.62, null())
                .map_err(|e| e.to_string())?;
            let (fresh, _) = enumerate().map_err(|e| e.to_string())?;
            let owned: Vec<_> = fresh
                .into_iter()
                .filter(|m| {
                    m.pid == GetCurrentProcessId()
                        && (m.instance == one.instance || m.instance == two.instance)
                })
                .collect();
            let rows = snapshot(&owned, 1, String::new(), 0);
            if !rows.rows.first().is_some_and(|r| r.mixed) {
                return Err("External session-volume update was not detected".into());
            }
            Ok(vec!["PASS native output sessions enumerate and group two owned silent streams".into(),"PASS per-app level changes both owned sessions without changing endpoint master volume".into(),"PASS per-app mute applies to both owned sessions".into(),"PASS fresh enumeration detects external volume changes and mixed session values".into()])
        })();
        CoUninitialize();
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn group_sessions_by_application_and_report_mixed_values() {
        let rows = summarize(
            [
                ("chrome", "Chrome", 0.2, false, true),
                ("chrome", "Chrome", 0.8, true, false),
                ("spotify", "Spotify", 0.4, true, true),
            ]
            .into_iter(),
        );
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].sessions, 2);
        assert!(rows[0].mixed && rows[0].partly_muted && !rows[0].muted);
        assert_eq!(rows[0].volume, 0.8);
        assert!(rows[1].muted);
    }
    #[test]
    fn slider_values_are_bounded_for_dragging_outside_the_track() {
        assert_eq!(fraction(0., 60.), 0.);
        assert_eq!(fraction(10000., 60.), 1.);
        assert!((fraction(359., 60.) - 0.5).abs() < 0.001);
        assert_eq!(fraction(f32::NAN, 60.), 0.);
    }
}
