use crate::{pixels::*, *};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, Sender},
    Arc,
};
use windows::Win32::{Media::MediaFoundation::*, System::Com::*};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Task {
    Screenshot,
    Record,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Region {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}
impl Region {
    pub unsafe fn desktop() -> Self {
        Self {
            x: GetSystemMetrics(SM_XVIRTUALSCREEN),
            y: GetSystemMetrics(SM_YVIRTUALSCREEN),
            width: GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1) as u32,
            height: GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1) as u32,
        }
    }
    pub fn between(a: (i32, i32), b: (i32, i32)) -> Option<Self> {
        let width = a.0.abs_diff(b.0);
        let height = a.1.abs_diff(b.1);
        if width < 4 || height < 4 {
            return None;
        }
        Some(Self {
            x: a.0.min(b.0),
            y: a.1.min(b.1),
            width,
            height,
        })
    }
    pub fn recording_size(self) -> (u32, u32) {
        let factor = (1920.0 / self.width as f64)
            .min(1080.0 / self.height as f64)
            .min(1.0);
        (
            (((self.width as f64 * factor) as u32) / 2 * 2).max(2),
            (((self.height as f64 * factor) as u32) / 2 * 2).max(2),
        )
    }
}
pub struct Selection {
    pub task: Task,
    pub region: Option<Region>,
}
enum Event {
    Started,
    Saved(Task, PathBuf, Option<String>),
    Failed(String),
}
struct Recording {
    stop: Arc<AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
    started: Instant,
    pub stopping: bool,
}
pub struct Capture {
    pub busy: bool,
    pub selecting: bool,
    pub status: String,
    pub last_image: Option<PathBuf>,
    pub last_video: Option<PathBuf>,
    recording: Option<Recording>,
    screenshot_worker: Option<std::thread::JoinHandle<()>>,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    root: PathBuf,
}
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Saved {
    image: Option<PathBuf>,
    video: Option<PathBuf>,
}
impl Capture {
    pub fn new(root: PathBuf) -> Self {
        let (tx, rx) = mpsc::channel();
        let saved: Saved = std::fs::read(root.join("captures.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Self {
            busy: false,
            selecting: false,
            status: String::new(),
            last_image: saved.image,
            last_video: saved.video,
            recording: None,
            screenshot_worker: None,
            tx,
            rx,
            root,
        }
    }
    pub fn recording(&self) -> bool {
        self.recording.is_some()
    }
    pub fn stopping(&self) -> bool {
        self.recording.as_ref().is_some_and(|r| r.stopping)
    }
    pub fn seconds(&self) -> u64 {
        self.recording
            .as_ref()
            .map(|r| r.started.elapsed().as_secs())
            .unwrap_or(0)
    }
    pub fn preview_recording(&mut self, seconds: u64) {
        self.recording = Some(Recording {
            stop: Arc::new(AtomicBool::new(false)),
            worker: None,
            started: Instant::now() - Duration::from_secs(seconds),
            stopping: false,
        });
    }
    pub fn stop(&mut self) {
        if let Some(r) = &mut self.recording {
            r.stop.store(true, Ordering::Release);
            r.stopping = true;
            self.status = "Saving recording…".into();
        }
    }
    pub fn shutdown(&mut self) {
        if let Some(mut r) = self.recording.take() {
            r.stop.store(true, Ordering::Release);
            if let Some(worker) = r.worker.take() {
                let _ = worker.join();
            }
        }
        if let Some(worker) = self.screenshot_worker.take() {
            let _ = worker.join();
        }
    }
    pub fn start(&mut self, task: Task, region: Region, hwnd: isize) {
        if self.busy || self.recording() {
            return;
        }
        self.busy = true;
        self.selecting = false;
        self.status = if task == Task::Record {
            "Starting recording…"
        } else {
            "Saving screenshot…"
        }
        .into();
        let tx = self.tx.clone();
        let root = self.root.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let signal = stop.clone();
        let worker = std::thread::spawn(move || {
            let notify = |event| {
                let _ = tx.send(event);
                unsafe {
                    PostMessageW(hwnd as HWND, crate::WM_CAPTURE_READY, 0, 0);
                }
            };
            // Allow the selector/notch to disappear from the desktop composition.
            unsafe {
                DwmFlush();
            }
            std::thread::sleep(Duration::from_millis(75));
            let result = output_path(task, &root).and_then(|path| {
                let result = if task == Task::Screenshot {
                    unsafe {
                        let mut screen = Screen::new(region, region.width, region.height)?;
                        screen.grab(false)?;
                        screen.pixels().save_png(&path).map(|_| None)
                    }
                } else {
                    unsafe { record(&path, region, &signal, || notify(Event::Started)) }
                };
                if result.is_err() && task == Task::Screenshot {
                    std::fs::remove_file(&path).ok();
                }
                result.map(|warning| (path, warning))
            });
            match result {
                Ok((path, warning)) => notify(Event::Saved(task, path, warning)),
                Err(e) => notify(Event::Failed(e)),
            }
        });
        if task == Task::Record {
            self.recording = Some(Recording {
                stop,
                worker: Some(worker),
                started: Instant::now(),
                stopping: false,
            });
        } else {
            self.screenshot_worker = Some(worker);
        }
    }
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Ok(event) = self.rx.try_recv() {
            changed = true;
            match event {
                Event::Started => {
                    self.busy = false;
                    if let Some(r) = &mut self.recording {
                        r.started = Instant::now();
                    }
                    self.status = "Recording · screen only".into();
                }
                Event::Saved(task, path, warning) => {
                    self.busy = false;
                    self.shutdown();
                    if task == Task::Record {
                        self.last_video = Some(path);
                    } else {
                        self.last_image = Some(path);
                    }
                    self.status = if task == Task::Record {
                        if warning.is_some() {
                            "Recording interrupted · saved"
                        } else {
                            "Recording saved"
                        }
                    } else {
                        "Screenshot saved"
                    }
                    .into();
                    self.save();
                }
                Event::Failed(e) => {
                    self.busy = false;
                    self.shutdown();
                    self.status = e;
                    log(&self.status);
                }
            }
        }
        changed
    }
    fn save(&self) {
        let data = Saved {
            image: self.last_image.clone(),
            video: self.last_video.clone(),
        };
        if let Ok(bytes) = serde_json::to_vec(&data) {
            let _ = std::fs::write(self.root.join("captures.json"), bytes);
        }
    }
    pub fn folder(&self, task: Task) -> PathBuf {
        output_folder(task, &self.root)
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        self.shutdown();
    }
}
fn output_folder(task: Task, root: &std::path::Path) -> PathBuf {
    if std::env::var_os("LUMA_DATA").is_some() {
        return root.join("captures").join(if task == Task::Record {
            "Recordings"
        } else {
            "Screenshots"
        });
    }
    unsafe {
        use windows::Win32::UI::Shell::*;
        let id = if task == Task::Record {
            FOLDERID_Videos
        } else {
            FOLDERID_Pictures
        };
        if let Ok(path) = SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None) {
            let folder = PathBuf::from(path.to_string().unwrap_or_default()).join("Luma");
            CoTaskMemFree(Some(path.0 as _));
            return folder;
        }
    }
    root.join("captures")
}
fn output_path(task: Task, root: &std::path::Path) -> Result<PathBuf, String> {
    let folder = output_folder(task, root);
    std::fs::create_dir_all(&folder).map_err(|e| format!("Cannot create capture folder: {e}"))?;
    let name = Local::now().format("%Y-%m-%d_%H-%M-%S-%f");
    Ok(folder.join(format!(
        "Luma_{name}.{}",
        if task == Task::Record { "mp4" } else { "png" }
    )))
}
#[link(name = "dwmapi")]
extern "system" {
    fn DwmFlush() -> i32;
}
struct Screen {
    source: HDC,
    dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    region: Region,
    width: u32,
    height: u32,
}
impl Screen {
    unsafe fn new(region: Region, width: u32, height: u32) -> Result<Self, String> {
        byte_len(width, height)?;
        let source = GetDC(null_mut());
        if source.is_null() {
            return Err("Desktop capture is unavailable".into());
        }
        let dc = CreateCompatibleDC(source);
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width as i32;
        info.bmiHeader.biHeight = -(height as i32);
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut bits = null_mut();
        let dib = CreateDIBSection(source, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if dc.is_null() || dib.is_null() {
            if !dib.is_null() {
                DeleteObject(dib);
            }
            if !dc.is_null() {
                DeleteDC(dc);
            }
            ReleaseDC(null_mut(), source);
            return Err("Not enough memory for screen capture".into());
        }
        let old = SelectObject(dc, dib);
        Ok(Self {
            source,
            dc,
            dib,
            old,
            bits: bits.cast(),
            region,
            width,
            height,
        })
    }
    unsafe fn grab(&mut self, cursor: bool) -> Result<(), String> {
        let r = self.region;
        let result = if r.width == self.width && r.height == self.height {
            BitBlt(
                self.dc,
                0,
                0,
                self.width as i32,
                self.height as i32,
                self.source,
                r.x,
                r.y,
                SRCCOPY | CAPTUREBLT,
            )
        } else {
            SetStretchBltMode(self.dc, HALFTONE);
            SetBrushOrgEx(self.dc, 0, 0, null_mut());
            StretchBlt(
                self.dc,
                0,
                0,
                self.width as i32,
                self.height as i32,
                self.source,
                r.x,
                r.y,
                r.width as i32,
                r.height as i32,
                SRCCOPY | CAPTUREBLT,
            )
        };
        if result == 0 {
            return Err("Unable to capture this desktop".into());
        }
        if cursor {
            let mut info: CURSORINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<CURSORINFO>() as u32;
            if GetCursorInfo(&mut info) != 0 && info.flags == CURSOR_SHOWING {
                let mut icon: ICONINFO = std::mem::zeroed();
                if GetIconInfo(info.hCursor, &mut icon) != 0 {
                    let sx = self.width as f32 / r.width as f32;
                    let sy = self.height as f32 / r.height as f32;
                    DrawIconEx(
                        self.dc,
                        ((info.ptScreenPos.x - r.x - icon.xHotspot as i32) as f32 * sx) as i32,
                        ((info.ptScreenPos.y - r.y - icon.yHotspot as i32) as f32 * sy) as i32,
                        info.hCursor,
                        (GetSystemMetrics(SM_CXCURSOR) as f32 * sx) as i32,
                        (GetSystemMetrics(SM_CYCURSOR) as f32 * sy) as i32,
                        0,
                        null_mut(),
                        DI_NORMAL,
                    );
                    if !icon.hbmColor.is_null() {
                        DeleteObject(icon.hbmColor);
                    }
                    if !icon.hbmMask.is_null() {
                        DeleteObject(icon.hbmMask);
                    }
                }
            }
        }
        GdiFlush();
        Ok(())
    }
    unsafe fn pixels(&self) -> Pixels {
        let mut bgra =
            std::slice::from_raw_parts(self.bits, self.width as usize * self.height as usize * 4)
                .to_vec();
        for p in bgra.chunks_exact_mut(4) {
            p[3] = 255;
        }
        Pixels {
            width: self.width,
            height: self.height,
            bgra,
        }
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.dib);
            DeleteDC(self.dc);
            ReleaseDC(null_mut(), self.source);
        }
    }
}
struct Foundation;
impl Foundation {
    unsafe fn new() -> windows::core::Result<Self> {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        if let Err(e) = MFStartup(MF_VERSION, MFSTARTUP_FULL) {
            CoUninitialize();
            return Err(e);
        }
        Ok(Self)
    }
}
impl Drop for Foundation {
    fn drop(&mut self) {
        unsafe {
            let _ = MFShutdown();
            CoUninitialize();
        }
    }
}
unsafe fn writer(
    path: &std::path::Path,
    width: u32,
    height: u32,
) -> windows::core::Result<(IMFSinkWriter, u32)> {
    let mut attrs = None;
    MFCreateAttributes(&mut attrs, 2)?;
    let attrs = attrs.unwrap();
    attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
    let sink = MFCreateSinkWriterFromURL(windows::core::PCWSTR(wide(path).as_ptr()), None, &attrs)?;
    let output = MFCreateMediaType()?;
    output.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
    output.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)?;
    output.SetUINT32(
        &MF_MT_AVG_BITRATE,
        (width * height * 4).clamp(1_000_000, 8_000_000),
    )?;
    for media in [&output] {
        media.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        media.SetUINT64(&MF_MT_FRAME_SIZE, ((width as u64) << 32) | height as u64)?;
        media.SetUINT64(&MF_MT_FRAME_RATE, (30u64 << 32) | 1)?;
        media.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1u64 << 32) | 1)?;
    }
    let stream = sink.AddStream(&output)?;
    let input = MFCreateMediaType()?;
    output.CopyAllItems(&input)?;
    input.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
    input.SetUINT32(&MF_MT_DEFAULT_STRIDE, (-(width as i32 * 4)) as u32)?;
    sink.SetInputMediaType(stream, &input, None)?;
    sink.BeginWriting()?;
    Ok((sink, stream))
}
unsafe fn write_frame(
    sink: &IMFSinkWriter,
    stream: u32,
    pixels: *const u8,
    width: u32,
    height: u32,
    time: i64,
    duration: i64,
) -> windows::core::Result<()> {
    let len = width * height * 4;
    let buffer = MFCreateMemoryBuffer(len)?;
    let mut data = null_mut();
    buffer.Lock(&mut data, None, None)?;
    // MF RGB32 is bottom-up. GDI's capture DIB is top-down.
    let stride = width as usize * 4;
    for y in 0..height as usize {
        std::ptr::copy_nonoverlapping(
            pixels.add(y * stride),
            data.add((height as usize - 1 - y) * stride),
            stride,
        );
    }
    buffer.Unlock()?;
    buffer.SetCurrentLength(len)?;
    let sample = MFCreateSample()?;
    sample.AddBuffer(&buffer)?;
    sample.SetSampleTime(time)?;
    sample.SetSampleDuration(duration)?;
    sink.WriteSample(stream, &sample)
}
unsafe fn record(
    path: &std::path::Path,
    region: Region,
    stop: &AtomicBool,
    started: impl FnOnce(),
) -> Result<Option<String>, String> {
    let _foundation =
        Foundation::new().map_err(|e| format!("Media Foundation unavailable: {e}"))?;
    let (width, height) = region.recording_size();
    let mut screen = Screen::new(region, width, height)?;
    let (sink, stream) =
        writer(path, width, height).map_err(|e| format!("Cannot start MP4 encoder: {e}"))?;
    started();
    let clock = Instant::now();
    let step = Duration::from_nanos(1_000_000_000 / 30);
    let mut next = clock;
    let mut frames = 0;
    let result = (|| {
        loop {
            if frames > 0 && stop.load(Ordering::Acquire) {
                break;
            }
            let before = Instant::now();
            screen.grab(true)?;
            let time = clock.elapsed().as_nanos() / 100;
            write_frame(
                &sink,
                stream,
                screen.bits,
                width,
                height,
                time as i64,
                333_333,
            )
            .map_err(|e| format!("Recording failed: {e}"))?;
            frames += 1;
            next += step;
            if next < before {
                next = Instant::now() + step;
            }
            if let Some(delay) = next.checked_duration_since(Instant::now()) {
                std::thread::sleep(delay);
            }
        }
        Ok(())
    })();
    let finalized = sink
        .Finalize()
        .map_err(|e| format!("Cannot finalize MP4: {e}"));
    finalized?;
    // Keep the finalized part if the display changes or becomes unavailable.
    match result {
        Ok(()) => Ok(None),
        Err(error) if frames > 0 => Ok(Some(error)),
        Err(error) => Err(error),
    }
}

struct Selector {
    owner: HWND,
    task: Task,
    desktop: Region,
    anchor: Option<(i32, i32)>,
    point: (i32, i32),
    done: bool,
}
unsafe fn finish(hwnd: HWND, selected: bool) {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Selector;
    if ptr.is_null() {
        return;
    }
    let s = &mut *ptr;
    if s.done {
        return;
    }
    s.done = true;
    ReleaseCapture();
    let region = if selected {
        s.anchor.and_then(|a| {
            Region::between(
                (a.0 + s.desktop.x, a.1 + s.desktop.y),
                (s.point.0 + s.desktop.x, s.point.1 + s.desktop.y),
            )
        })
    } else {
        None
    };
    let result = Box::new(Selection {
        task: s.task,
        region,
    });
    let raw = Box::into_raw(result);
    if PostMessageW(s.owner, crate::WM_CAPTURE_SELECTION, 0, raw as isize) == 0 {
        drop(Box::from_raw(raw));
    }
    DestroyWindow(hwnd);
}
unsafe extern "system" fn select_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        let create = &*(l as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
        return DefWindowProcW(hwnd, msg, w, l);
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Selector;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    match msg {
        WM_LBUTTONDOWN => {
            (*ptr).anchor = Some((
                l as u16 as i16 as i32,
                ((l as u32 >> 16) as u16 as i16) as i32,
            ));
            SetCapture(hwnd);
            0
        }
        WM_MOUSEMOVE => {
            (*ptr).point = (
                l as u16 as i16 as i32,
                ((l as u32 >> 16) as u16 as i16) as i32,
            );
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_LBUTTONUP => {
            (*ptr).point = (
                l as u16 as i16 as i32,
                ((l as u32 >> 16) as u16 as i16) as i32,
            );
            finish(hwnd, true);
            0
        }
        WM_RBUTTONDOWN | WM_CLOSE => {
            finish(hwnd, false);
            0
        }
        WM_KEYDOWN if w as u16 == VK_ESCAPE => {
            finish(hwnd, false);
            0
        }
        WM_KILLFOCUS => {
            finish(hwnd, false);
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            let mut bounds: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut bounds);
            FillRect(dc, &bounds, GetStockObject(BLACK_BRUSH) as _);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, 0x00ffffff);
            let mut label = wide("Drag to select an area · Esc to cancel");
            let mut top = RECT {
                left: bounds.left,
                top: 24,
                right: bounds.right,
                bottom: 70,
            };
            DrawTextW(
                dc,
                label.as_mut_ptr(),
                -1,
                &mut top,
                DT_CENTER | DT_SINGLELINE | DT_VCENTER,
            );
            if let Some(a) = (*ptr).anchor {
                let b = (*ptr).point;
                let brush = CreateSolidBrush(0x00ffffff);
                let mut r = RECT {
                    left: a.0.min(b.0),
                    top: a.1.min(b.1),
                    right: a.0.max(b.0),
                    bottom: a.1.max(b.1),
                };
                FrameRect(dc, &r, brush);
                InflateRect(&mut r, -1, -1);
                FrameRect(dc, &r, brush);
                DeleteObject(brush);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            DefWindowProcW(hwnd, msg, w, l)
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
pub unsafe fn select(owner: HWND, task: Task) -> Result<(), String> {
    let class = wide("Luma.Native.CaptureSelection");
    let instance = GetModuleHandleW(null());
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(select_proc),
        hInstance: instance,
        hCursor: LoadCursorW(null_mut(), IDC_CROSS),
        lpszClassName: class.as_ptr(),
        ..std::mem::zeroed()
    };
    RegisterClassExW(&wc);
    let desktop = Region::desktop();
    let selector = Box::into_raw(Box::new(Selector {
        owner,
        task,
        desktop,
        anchor: None,
        point: (0, 0),
        done: false,
    }));
    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        class.as_ptr(),
        wide("Luma — select capture area").as_ptr(),
        WS_POPUP,
        desktop.x,
        desktop.y,
        desktop.width as i32,
        desktop.height as i32,
        owner,
        null_mut(),
        instance,
        selector as _,
    );
    if hwnd.is_null() {
        return Err("Cannot open area selector".into());
    }
    SetLayeredWindowAttributes(hwnd, 0, 110, LWA_ALPHA);
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
    SetFocus(hwnd);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_normalizes_reverse_drag_and_negative_monitor() {
        assert_eq!(
            Region::between((100, 80), (-100, -20)),
            Some(Region {
                x: -100,
                y: -20,
                width: 200,
                height: 100
            })
        );
        assert!(Region::between((1, 1), (2, 2)).is_none());
    }
    #[test]
    fn recording_dimensions_stay_even_and_bounded() {
        for (width, height) in [(1365, 767), (3840, 2160), (1000, 2000), (41, 9)] {
            let (w, h) = Region {
                x: 0,
                y: 0,
                width,
                height,
            }
            .recording_size();
            assert!(w <= 1920 && h <= 1080 && w % 2 == 0 && h % 2 == 0);
        }
    }
}

pub unsafe fn verify_video(
    path: &std::path::Path,
    expected: (u32, u32),
) -> Result<(usize, i64, [u8; 3], [u8; 3]), String> {
    let _foundation = Foundation::new().map_err(|e| e.to_string())?;
    let check = (|| -> windows::core::Result<(usize, i64, [u8; 3], [u8; 3])> {
        let mut attributes = None;
        MFCreateAttributes(&mut attributes, 1)?;
        let attributes = attributes.unwrap();
        attributes.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)?;
        let reader =
            MFCreateSourceReaderFromURL(windows::core::PCWSTR(wide(path).as_ptr()), &attributes)?;
        let stream = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
        let media = reader.GetNativeMediaType(stream, 0)?;
        let size = media.GetUINT64(&MF_MT_FRAME_SIZE)?;
        if ((size >> 32) as u32, size as u32) != expected {
            return Err(windows::core::Error::from_hresult(windows::core::HRESULT(
                0x8007000du32 as i32,
            )));
        }
        let input = MFCreateMediaType()?;
        input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        input.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
        reader.SetCurrentMediaType(stream, None, &input)?;
        let (mut count, mut final_time) = (0, 0);
        let (mut top, mut bottom) = ([0; 3], [0; 3]);
        loop {
            let (mut flags, mut time, mut sample) = (0, 0, None);
            reader.ReadSample(
                stream,
                0,
                None,
                Some(&mut flags),
                Some(&mut time),
                Some(&mut sample),
            )?;
            if let Some(sample) = sample {
                let buffer = sample.ConvertToContiguousBuffer()?;
                if buffer.GetCurrentLength()? < expected.0 * expected.1 * 4 {
                    return Err(windows::core::Error::from_hresult(windows::core::HRESULT(
                        0x8007000du32 as i32,
                    )));
                }
                if count == 0 {
                    let stride = reader
                        .GetCurrentMediaType(stream)?
                        .GetUINT32(&MF_MT_DEFAULT_STRIDE)
                        .unwrap_or((-(expected.0 as i32 * 4)) as u32)
                        as i32;
                    let mut data = null_mut();
                    let mut len = 0;
                    buffer.Lock(&mut data, None, Some(&mut len))?;
                    let row = (expected.1 as usize - 1) * stride.unsigned_abs() as usize;
                    if row + 2 < len as usize {
                        let (t, b) = if stride < 0 { (row, 0) } else { (0, row) };
                        top = [*data.add(t + 2), *data.add(t + 1), *data.add(t)];
                        bottom = [*data.add(b + 2), *data.add(b + 1), *data.add(b)];
                    }
                    buffer.Unlock()?;
                }
                count += 1;
                final_time = time;
            }
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                break;
            }
            if count > 600 {
                return Err(windows::core::Error::from_hresult(windows::core::HRESULT(
                    0x8007000du32 as i32,
                )));
            }
        }
        Ok((count, final_time, top, bottom))
    })();
    check.map_err(|e| format!("MP4 decode verification failed: {e}"))
}
pub unsafe fn integration_check(root: &std::path::Path) -> Result<Vec<String>, String> {
    let root = root.join("capture-check");
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let mut results = Vec::new();
    let mut pattern = Pixels {
        width: 320,
        height: 180,
        bgra: vec![0; 320 * 180 * 4],
    };
    for (y, row) in pattern.bgra.chunks_exact_mut(320 * 4).enumerate() {
        for p in row.chunks_exact_mut(4) {
            p.copy_from_slice(if y < 90 {
                &[0, 0, 255, 255]
            } else {
                &[255, 0, 0, 255]
            });
        }
    }
    let png = root.join("pattern.png");
    pattern.save_png(&png)?;
    let decoded = Pixels::decode(&std::fs::read(&png).map_err(|e| e.to_string())?)?;
    assert_eq!(decoded.bgra, pattern.bgra);
    results.push("PASS PNG encoding preserves dimensions, colors and orientation".into());
    {
        let _foundation = Foundation::new().map_err(|e| e.to_string())?;
        let path = root.join("pattern.mp4");
        let (sink, stream) = writer(&path, 320, 180).map_err(|e| e.to_string())?;
        for i in 0..15 {
            write_frame(
                &sink,
                stream,
                pattern.bgra.as_ptr(),
                320,
                180,
                i * 333_333,
                333_333,
            )
            .map_err(|e| e.to_string())?;
        }
        sink.Finalize().map_err(|e| e.to_string())?;
    }
    let (count, time, top, bottom) = verify_video(&root.join("pattern.mp4"), (320, 180))?;
    assert_eq!(count, 15);
    if !(top[0] > 200 && top[2] < 40 && bottom[2] > 200 && bottom[0] < 40) {
        return Err(format!(
            "MP4 orientation/color mismatch: top={top:?} bottom={bottom:?}"
        ));
    }
    assert!((4_000_000..5_000_000).contains(&time));
    results.push("PASS native H.264 MP4 encodes, finalizes and decodes all 15 frames".into());
    let mut controller = Capture::new(root.clone());
    let desktop = Region::desktop();
    let area = Region {
        x: desktop.x + 40,
        y: desktop.y + 40,
        width: 320,
        height: 180,
    };
    controller.start(Task::Screenshot, area, 0);
    let deadline = Instant::now() + Duration::from_secs(8);
    while controller.busy && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(30));
        controller.poll();
    }
    let image = controller
        .last_image
        .clone()
        .ok_or_else(|| format!("Area screenshot failed: {}", controller.status))?;
    let decoded = Pixels::decode(&std::fs::read(image).map_err(|e| e.to_string())?)?;
    assert_eq!((decoded.width, decoded.height), (320, 180));
    results.push("PASS asynchronous screen-area capture creates a readable PNG".into());
    controller.start(Task::Record, area, 0);
    let deadline = Instant::now() + Duration::from_secs(10);
    while controller.busy && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(30));
        controller.poll();
    }
    if !controller.recording() || controller.busy {
        return Err(format!(
            "Screen recording did not start: {}",
            controller.status
        ));
    }
    std::thread::sleep(Duration::from_millis(550));
    controller.stop();
    let deadline = Instant::now() + Duration::from_secs(15);
    while controller.recording() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(30));
        controller.poll();
    }
    let path = controller
        .last_video
        .clone()
        .ok_or_else(|| format!("Recording failed: {}", controller.status))?;
    let (count, _, _, _) = verify_video(&path, (320, 180))?;
    assert!(count >= 5);
    results.push("PASS live screen recording stops, saves and decodes successfully".into());
    Ok(results)
}
