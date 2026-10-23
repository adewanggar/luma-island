use crate::{pixels::*, *};
use serde::{Deserialize, Serialize};
use std::{
    hash::{Hash, Hasher},
    sync::mpsc::{self, Receiver, Sender},
};
use windows_sys::Win32::System::{DataExchange::*, Memory::*};
pub const MAX_ITEMS: usize = 100;
const MAX_PINS: usize = 25;
const MAX_TEXT_BYTES: usize = 256 * 1024;
const RETENTION: [u32; 5] = [1, 24, 168, 720, 0];
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "PascalCase")]
pub struct Entry {
    pub id: String,
    pub kind: String,
    pub text: String,
    pub at: chrono::DateTime<Local>,
    pub pinned: bool,
    pub width: u32,
    pub height: u32,
}
#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Index {
    pub enabled: bool,
    pub retention_hours: u32,
    pub entries: Vec<Entry>,
}
impl Default for Index {
    fn default() -> Self {
        Self {
            enabled: true,
            retention_hours: 168,
            entries: Vec::new(),
        }
    }
}
enum Command {
    Read(u32),
    Copy(Entry),
}
enum Event {
    Read(Entry),
    Copied,
    Error(String),
}
pub struct History {
    pub suspended: bool,
    pub index: Index,
    pub scroll: usize,
    pub status: String,
    pub preview_ids: [String; 3],
    pub new_preview: Option<Entry>,
    owner: isize,
    root: PathBuf,
    tx: Sender<Command>,
    rx: Receiver<Event>,
    last_prune: Instant,
}

// The diagnostic preserves existing HGLOBAL formats and never prints their contents.
// If it cannot preserve every existing format, it leaves the clipboard untouched.
pub unsafe fn integration_check(root: &std::path::Path) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let hwnd = CreateWindowExW(
        0,
        wide("STATIC").as_ptr(),
        wide("Luma clipboard fixture").as_ptr(),
        WS_POPUP,
        0,
        0,
        1,
        1,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    if hwnd.is_null() {
        return Err("Cannot create clipboard fixture owner".into());
    }
    let result = (|| {
        let guard = Open::new(hwnd)?;
        let mut saved = Vec::new();
        let mut format = EnumClipboardFormats(0);
        let mut total = 0usize;
        while format != 0 {
            if [2, 3, 9, 14].contains(&format) || saved.len() > 128 {
                return Ok(vec![
                    "SKIP native clipboard test: existing format cannot be preserved safely".into(),
                ]);
            }
            let Some(data) = bytes(format, MAX_IMAGE_BYTES) else {
                return Ok(vec![
                    "SKIP native clipboard test: existing format cannot be preserved safely".into(),
                ]);
            };
            total += data.len();
            if total > MAX_IMAGE_BYTES {
                return Ok(vec![
                    "SKIP native clipboard test: existing clipboard is too large to preserve"
                        .into(),
                ]);
            }
            saved.push((format, data));
            format = EnumClipboardFormats(format);
        }
        drop(guard);
        struct Restore {
            hwnd: HWND,
            data: Vec<(u32, Vec<u8>)>,
        }
        impl Drop for Restore {
            fn drop(&mut self) {
                unsafe {
                    if GetClipboardOwner() == self.hwnd {
                        if let Ok(_guard) = Open::new(self.hwnd) {
                            if EmptyClipboard() != 0 {
                                for (format, data) in &self.data {
                                    let _ = set(*format, data);
                                }
                            }
                        }
                    }
                }
            }
        }
        let _restore = Restore { hwnd, data: saved };
        let mut results = Vec::new();
        let entry = Entry {
            id: "1111111111111111".into(),
            kind: "text".into(),
            text: "Luma clipboard 🎧\nUnicode text".into(),
            at: Local::now(),
            pinned: false,
            width: 0,
            height: 0,
        };
        copy(hwnd, &entry, root)?;
        let got =
            read(hwnd, GetClipboardSequenceNumber(), root)?.ok_or("Text clipboard was empty")?;
        if got.text != entry.text {
            return Err("Unicode clipboard round trip failed".into());
        }
        results.push("PASS native Unicode text clipboard capture and replay".into());
        let mut entry = entry;
        entry.kind = "link".into();
        entry.text = "https://example.com/luma?test=1".into();
        copy(hwnd, &entry, root)?;
        let got =
            read(hwnd, GetClipboardSequenceNumber(), root)?.ok_or("Link clipboard was empty")?;
        assert_eq!(got.kind, "link");
        assert_eq!(got.text, entry.text);
        results.push("PASS clipboard links retain the exact URL".into());
        let mut pixels = Pixels {
            width: 2,
            height: 2,
            bgra: vec![
                10, 30, 70, 255, 50, 90, 20, 255, 0, 255, 10, 255, 99, 40, 60, 255,
            ],
        };
        pixels.save_png(&root.join("2222222222222222.png"))?;
        entry.id = "2222222222222222".into();
        entry.kind = "image".into();
        copy(hwnd, &entry, root)?;
        let got =
            read(hwnd, GetClipboardSequenceNumber(), root)?.ok_or("Image clipboard was empty")?;
        assert_eq!(got.kind, "image");
        assert_eq!((got.width, got.height), (2, 2));
        let image = Pixels::decode(
            &std::fs::read(root.join(format!("{}.png", got.id))).map_err(|e| e.to_string())?,
        )?;
        assert_eq!(image.bgra, pixels.bgra);
        results.push("PASS PNG / DIBV5 clipboard image capture and replay".into());
        {
            let _guard = Open::new(hwnd)?;
            set(
                RegisterClipboardFormatW(
                    wide("ExcludeClipboardContentFromMonitorProcessing").as_ptr(),
                ),
                &[1],
            )?;
        }
        assert!(read(hwnd, GetClipboardSequenceNumber(), root)?.is_none());
        results.push("PASS clipboard monitor exclusion format is respected".into());
        entry.kind = "text".into();
        copy(hwnd, &entry, root)?;
        {
            let _guard = Open::new(hwnd)?;
            set(
                RegisterClipboardFormatW(wide("CanIncludeInClipboardHistory").as_ptr()),
                &[0, 0, 0, 0],
            )?;
        }
        assert!(read(hwnd, GetClipboardSequenceNumber(), root)?.is_none());
        results.push("PASS clipboard history opt-out is respected".into());
        if AddClipboardFormatListener(hwnd) == 0 {
            return Err("Clipboard listener registration failed".into());
        }
        RemoveClipboardFormatListener(hwnd);
        results.push("PASS native clipboard change listener registration".into());
        Ok(results)
    })();
    DestroyWindow(hwnd);
    result
}
fn valid_id(id: &str) -> bool {
    id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit())
}
fn identity(kind: &str, bytes: &[u8]) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    kind.hash(&mut h);
    bytes.hash(&mut h);
    format!("{:016x}", h.finish())
}
impl Index {
    pub fn trim(&mut self, now: chrono::DateTime<Local>) {
        self.entries.retain(|e| {
            valid_id(&e.id)
                && (e.pinned
                    || self.retention_hours == 0
                    || now.signed_duration_since(e.at).num_seconds()
                        < self.retention_hours as i64 * 3600)
        });
        self.entries
            .sort_by(|a, b| b.pinned.cmp(&a.pinned).then_with(|| b.at.cmp(&a.at)));
        self.entries.truncate(MAX_ITEMS);
    }
    pub fn insert(&mut self, mut entry: Entry) {
        if let Some(old) = self.entries.iter().find(|e| e.id == entry.id) {
            entry.pinned = old.pinned;
        }
        self.entries.retain(|e| e.id != entry.id);
        self.entries.push(entry);
        self.trim(Local::now());
    }
}
impl History {
    pub fn new(root: PathBuf, hwnd: isize) -> Self {
        let root = root.join("clipboard");
        std::fs::create_dir_all(&root).ok();
        let index = std::fs::read(root.join("history.json"))
            .ok()
            .filter(|b| b.len() < 32 * 1024 * 1024)
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let (tx, commands) = mpsc::channel();
        let (events, rx) = mpsc::channel();
        let worker_root = root.clone();
        std::thread::spawn(move || {
            for command in commands {
                let result = match command {
                    Command::Read(sequence) => unsafe {
                        read(hwnd as HWND, sequence, &worker_root).map(|e| e.map(Event::Read))
                    },
                    Command::Copy(entry) => unsafe {
                        copy(hwnd as HWND, &entry, &worker_root).map(|_| Some(Event::Copied))
                    },
                };
                let event = match result {
                    Ok(Some(e)) => e,
                    Ok(None) => continue,
                    Err(e) => Event::Error(e),
                };
                if events.send(event).is_err() {
                    break;
                }
                unsafe {
                    PostMessageW(hwnd as HWND, crate::WM_CLIPBOARD_READY, 0, 0);
                }
            }
        });
        let mut history = Self {
            suspended: false,
            index,
            scroll: 0,
            status: String::new(),
            preview_ids: Default::default(),
            new_preview: None,
            owner: hwnd,
            root,
            tx,
            rx,
            last_prune: Instant::now(),
        };
        history.prune();
        history
    }
    pub fn changed(&self) {
        if self.index.enabled && !self.suspended {
            unsafe {
                if GetClipboardOwner() == self.owner as HWND {
                    return;
                }
                let _ = self.tx.send(Command::Read(GetClipboardSequenceNumber()));
            }
        }
    }
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Ok(event) = self.rx.try_recv() {
            changed = true;
            match event {
                Event::Read(entry) => {
                    if self.index.enabled && !self.suspended {
                        self.new_preview = Some(entry.clone());
                        self.index.insert(entry);
                        self.status.clear();
                        self.save();
                    }
                }
                Event::Copied => self.status = "Copied to clipboard".into(),
                Event::Error(e) => self.status = e,
            }
        }
        if self.last_prune.elapsed() > Duration::from_secs(60) {
            let n = self.index.entries.len();
            self.prune();
            changed |= n != self.index.entries.len();
        }
        self.scroll = self.scroll.min(self.index.entries.len().saturating_sub(3));
        changed
    }
    pub fn copy(&mut self, i: usize) {
        if let Some(e) = self.index.entries.get(i) {
            self.status = "Copying…".into();
            let _ = self.tx.send(Command::Copy(e.clone()));
        }
    }
    pub fn pin(&mut self, i: usize) {
        let count = self.index.entries.iter().filter(|e| e.pinned).count();
        if let Some(e) = self.index.entries.get_mut(i) {
            if !e.pinned && count >= MAX_PINS {
                self.status = "Maximum 25 pinned items".into();
                return;
            }
            e.pinned = !e.pinned;
        }
        self.index.trim(Local::now());
        self.save();
    }
    pub fn delete(&mut self, i: usize) {
        if i < self.index.entries.len() {
            self.index.entries.remove(i);
            self.save();
            self.cleanup();
        }
    }
    pub fn clear(&mut self) {
        self.index.entries.retain(|e| e.pinned);
        self.scroll = 0;
        self.status = "Unpinned history cleared".into();
        self.save();
        self.cleanup();
    }
    pub fn configure(&mut self, enabled: bool, retention: u32) -> bool {
        self.index.enabled = enabled;
        self.index.retention_hours = if RETENTION.contains(&retention) {
            retention
        } else {
            168
        };
        self.prune();
        self.save()
    }
    pub fn retention(&mut self) {
        let i = RETENTION
            .iter()
            .position(|n| *n == self.index.retention_hours)
            .unwrap_or(2);
        self.index.retention_hours = RETENTION[(i + 1) % RETENTION.len()];
        self.prune();
    }
    pub fn toggle(&mut self) {
        self.index.enabled = !self.index.enabled;
        self.status = if self.index.enabled {
            "History enabled"
        } else {
            "History paused"
        }
        .into();
        self.save();
    }
    pub fn retention_label(&self) -> &'static str {
        match self.index.retention_hours {
            1 => "Auto: 1h",
            24 => "Auto: 1d",
            168 => "Auto: 7d",
            720 => "Auto: 30d",
            _ => "Auto: off",
        }
    }
    pub fn image(&self, id: &str) -> Option<Vec<u8>> {
        if !valid_id(id) {
            return None;
        }
        let path = self.root.join(format!("{id}.png"));
        let len = std::fs::metadata(&path).ok()?.len();
        if len > MAX_IMAGE_BYTES as u64 {
            return None;
        }
        std::fs::read(path).ok()
    }
    fn save(&mut self) -> bool {
        let result = (|| -> Result<(), String> {
            if let Ok(bytes) = serde_json::to_vec(&self.index) {
                let temp = self.root.join("history.tmp");
                std::fs::write(&temp, bytes).map_err(|e| e.to_string())?;
                unsafe {
                    if windows_sys::Win32::Storage::FileSystem::MoveFileExW(
                        wide(temp).as_ptr(),
                        wide(self.root.join("history.json")).as_ptr(),
                        windows_sys::Win32::Storage::FileSystem::MOVEFILE_REPLACE_EXISTING
                            | windows_sys::Win32::Storage::FileSystem::MOVEFILE_WRITE_THROUGH,
                    ) == 0
                    {
                        return Err(std::io::Error::last_os_error().to_string());
                    }
                }
            }
            Ok(())
        })();
        if let Err(e) = result {
            self.status = format!("Cannot save history: {e}");
            false
        } else {
            true
        }
    }
    fn prune(&mut self) {
        self.index.trim(Local::now());
        if self.save() {
            self.cleanup();
        }
        self.last_prune = Instant::now();
    }
    fn cleanup(&self) {
        if let Ok(files) = std::fs::read_dir(&self.root) {
            for f in files.flatten() {
                let p = f.path();
                if p.extension().is_some_and(|s| s == "png") {
                    let id = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                    if valid_id(id) && !self.index.entries.iter().any(|e| e.id == id) {
                        // The worker can have just encoded an image awaiting delivery to the UI.
                        if f.metadata()
                            .ok()
                            .and_then(|m| m.modified().ok())
                            .and_then(|t| t.elapsed().ok())
                            .is_some_and(|age| age > Duration::from_secs(120))
                        {
                            std::fs::remove_file(p).ok();
                        }
                    }
                }
            }
        }
    }
}
struct Open;
impl Open {
    unsafe fn new(hwnd: HWND) -> Result<Self, String> {
        for _ in 0..12 {
            if OpenClipboard(hwnd) != 0 {
                return Ok(Self);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Err("Clipboard is busy; try again".into())
    }
}
impl Drop for Open {
    fn drop(&mut self) {
        unsafe {
            CloseClipboard();
        }
    }
}
unsafe fn bytes(format: u32, limit: usize) -> Option<Vec<u8>> {
    let handle = GetClipboardData(format);
    if handle.is_null() {
        return None;
    }
    let len = GlobalSize(handle as _);
    if len == 0 || len > limit {
        return None;
    }
    let ptr = GlobalLock(handle as _);
    if ptr.is_null() {
        return None;
    }
    let b = std::slice::from_raw_parts(ptr as *const u8, len).to_vec();
    GlobalUnlock(handle as _);
    Some(b)
}
unsafe fn excluded() -> bool {
    let exclude =
        RegisterClipboardFormatW(wide("ExcludeClipboardContentFromMonitorProcessing").as_ptr());
    if IsClipboardFormatAvailable(exclude) != 0 {
        return true;
    }
    let allow = RegisterClipboardFormatW(wide("CanIncludeInClipboardHistory").as_ptr());
    bytes(allow, 4).is_some_and(|b| b.len() == 4 && b == [0, 0, 0, 0])
}
unsafe fn read(hwnd: HWND, sequence: u32, root: &std::path::Path) -> Result<Option<Entry>, String> {
    if sequence != GetClipboardSequenceNumber() {
        return Ok(None);
    }
    let guard = Open::new(hwnd)?;
    if excluded() {
        return Ok(None);
    }
    let png = RegisterClipboardFormatW(wide("PNG").as_ptr());
    let image = bytes(png, MAX_IMAGE_BYTES).map(|b| (b, false)).or_else(|| {
        bytes(17, MAX_IMAGE_BYTES)
            .or_else(|| bytes(8, MAX_IMAGE_BYTES))
            .map(|b| (b, true))
    });
    let text = if image.is_none() {
        bytes(13, MAX_TEXT_BYTES)
    } else {
        None
    };
    drop(guard);
    let now = Local::now();
    if let Some((data, dib)) = image {
        let data = if dib { dib_as_bmp(&data)? } else { data };
        let mut pixels = Pixels::decode(&data)?;
        let id = identity(
            &format!("image-{}x{}", pixels.width, pixels.height),
            &pixels.bgra,
        );
        let path = root.join(format!("{id}.png"));
        pixels.save_png(&path)?;
        return Ok(Some(Entry {
            id,
            kind: "image".into(),
            text: String::new(),
            at: now,
            pinned: false,
            width: pixels.width,
            height: pixels.height,
        }));
    }
    if let Some(text) = text {
        let units: Vec<u16> = text
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|n| *n != 0)
            .collect();
        let text = String::from_utf16_lossy(&units);
        if text.trim().is_empty() {
            return Ok(None);
        }
        let kind = if text.trim().starts_with("https://") || text.trim().starts_with("http://") {
            "link"
        } else {
            "text"
        };
        return Ok(Some(Entry {
            id: identity(kind, text.as_bytes()),
            kind: kind.into(),
            text,
            at: now,
            pinned: false,
            width: 0,
            height: 0,
        }));
    }
    Ok(None)
}
unsafe fn set(format: u32, bytes: &[u8]) -> Result<(), String> {
    let handle = GlobalAlloc(GMEM_MOVEABLE, bytes.len());
    if handle.is_null() {
        return Err("Not enough memory for clipboard".into());
    }
    let ptr = GlobalLock(handle);
    if ptr.is_null() {
        GlobalFree(handle);
        return Err("Cannot access clipboard memory".into());
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len());
    GlobalUnlock(handle);
    if SetClipboardData(format, handle as _).is_null() {
        GlobalFree(handle);
        return Err("Cannot write clipboard".into());
    }
    Ok(())
}
unsafe fn copy(hwnd: HWND, entry: &Entry, root: &std::path::Path) -> Result<(), String> {
    let content = if entry.kind == "image" {
        if !valid_id(&entry.id) {
            return Err("Invalid clipboard item".into());
        }
        let data =
            std::fs::read(root.join(format!("{}.png", entry.id))).map_err(|e| e.to_string())?;
        let pixels = Pixels::decode(&data)?;
        Some((data, pixels.dib()))
    } else {
        None
    };
    let _guard = Open::new(hwnd)?;
    if EmptyClipboard() == 0 {
        return Err("Cannot replace clipboard".into());
    }
    if let Some((png, dib)) = content {
        set(17, &dib)?;
        set(RegisterClipboardFormatW(wide("PNG").as_ptr()), &png)?;
    } else {
        let data: Vec<u8> = entry
            .text
            .encode_utf16()
            .chain(Some(0))
            .flat_map(u16::to_le_bytes)
            .collect();
        set(13, &data)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(n: usize, pinned: bool, age: i64) -> Entry {
        Entry {
            id: format!("{n:016x}"),
            kind: "text".into(),
            text: format!("text {n}"),
            at: Local::now() - chrono::Duration::hours(age),
            pinned,
            width: 0,
            height: 0,
        }
    }
    #[test]
    fn retention_keeps_pins_and_bounds_history() {
        let mut i = Index::default();
        i.entries = vec![item(0, true, 1000), item(1, false, 200), item(2, false, 1)];
        i.trim(Local::now());
        assert_eq!(i.entries.len(), 2);
        assert!(i.entries[0].pinned);
        for n in 3..160 {
            i.insert(item(n, false, 0));
        }
        assert_eq!(i.entries.len(), MAX_ITEMS);
        assert!(i.entries[0].pinned);
    }
    #[test]
    fn duplicate_copy_keeps_pin() {
        let mut i = Index::default();
        i.insert(item(2, true, 0));
        i.insert(item(2, false, 0));
        assert_eq!(i.entries.len(), 1);
        assert!(i.entries[0].pinned);
    }
    #[test]
    fn no_retention_preserves_old_items() {
        let mut i = Index::default();
        i.retention_hours = 0;
        i.insert(item(1, false, 9000));
        assert_eq!(i.entries.len(), 1);
    }
}
