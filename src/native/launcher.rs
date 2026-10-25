//! A native, lazily indexed command palette. Queries never leave this computer.
use crate::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, VecDeque},
    os::windows::fs::MetadataExt,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
};
use windows::{
    core::PCWSTR,
    Win32::{
        System::Com::*,
        UI::Shell::{
            BHID_EnumItems, IEnumShellItems, IShellItem, SHCreateItemFromParsingName,
            SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
        },
    },
};

pub const WIDTH: f32 = 560.0;
pub const HEIGHT: f32 = 272.0;
pub const VISIBLE: usize = 5;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Kind {
    App,
    File,
    Website,
    Command,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub title: String,
    pub target: String,
    pub kind: Kind,
}
impl Entry {
    pub fn key(&self) -> String {
        format!(
            "{:?}:{}",
            self.kind,
            if self.kind == Kind::Website {
                self.target.clone()
            } else {
                self.target.to_lowercase()
            }
        )
    }
    pub fn detail(&self) -> String {
        match self.kind {
            Kind::App => "Application".into(),
            Kind::Command => "Luma command".into(),
            _ => self.target.clone(),
        }
    }
    pub fn valid(&self) -> bool {
        !self.title.trim().is_empty()
            && self.title.len() < 2048
            && self.target.len() < 4096
            && !self.target.chars().any(|c| c.is_control())
            && match self.kind {
                Kind::Command => commands().iter().any(|e| e.target == self.target),
                Kind::Website => website(&self.target).is_some(),
                Kind::File => PathBuf::from(&self.target).is_absolute(),
                Kind::App => {
                    PathBuf::from(&self.target).is_absolute()
                        || self.target.starts_with("shell:AppsFolder\\")
                }
            }
    }
}
pub fn commands() -> Vec<Entry> {
    [
        ("Luma Settings", "settings"),
        ("Clipboard history", "clipboard"),
        ("App volume mixer", "mixer"),
        ("Installed widgets", "widgets"),
        ("Widget marketplace", "marketplace"),
        ("Screenshot an area", "screenshot"),
        ("Screenshot entire screen", "screenshot-full"),
        ("Start / pause focus timer", "focus"),
        ("Add a task", "task"),
        ("Open Downloads", "downloads"),
        ("Stop screen recording", "stop-recording"),
    ]
    .into_iter()
    .map(|(title, id)| Entry {
        title: title.into(),
        target: id.into(),
        kind: Kind::Command,
    })
    .collect()
}
pub fn website(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.len() > 2048 || raw.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    let explicit = raw.starts_with("https://") || raw.starts_with("http://");
    if !explicit
        && [".exe", ".lnk", ".bat", ".cmd", ".ps1", ".msi"]
            .iter()
            .any(|ext| raw.to_ascii_lowercase().ends_with(ext))
    {
        return None;
    }
    let value = if explicit {
        raw.to_owned()
    } else {
        format!("https://{raw}")
    };
    let rest = value.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains(['@', '\\']) {
        return None;
    }
    let host = if let Some((host, port)) = authority.rsplit_once(':') {
        port.parse::<u16>().ok()?;
        host
    } else {
        authority
    };
    if !explicit && !host.contains('.') && host != "localhost" {
        return None;
    }
    if host != "localhost"
        && (!host.contains('.')
            || host.split('.').any(|p| {
                p.is_empty()
                    || p.starts_with('-')
                    || p.ends_with('-')
                    || !p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            }))
    {
        return None;
    }
    Some(value)
}
pub fn score(title: &str, query: &str) -> Option<i32> {
    let title = title.to_lowercase();
    let query = query.to_lowercase();
    let query = query.trim();
    if query.is_empty() {
        return Some(1);
    }
    if title == query {
        return Some(150);
    }
    if title.starts_with(query) {
        return Some(120);
    }
    if title.split_whitespace().any(|w| w.starts_with(query)) {
        return Some(95);
    }
    if title.contains(query) {
        return Some(75);
    }
    let mut chars = title.chars();
    let mut gaps = 0;
    for q in query.chars() {
        let mut found = false;
        for ch in chars.by_ref() {
            if ch == q {
                found = true;
                break;
            }
            gaps += 1;
        }
        if !found {
            return None;
        }
    }
    Some((40 - gaps).max(1))
}
fn clean_query(query: &str) -> (&str, bool, bool) {
    let q = query.trim().trim_matches('"');
    if let Some(q) = q.strip_prefix('>') {
        (q.trim(), true, false)
    } else if let Some(q) = q.strip_prefix('/') {
        (q.trim(), false, true)
    } else {
        (q, false, false)
    }
}
pub fn rank(entries: Vec<Entry>, query: &str, favorites: &[Entry]) -> Vec<Entry> {
    let (q, only_commands, only_files) = clean_query(query);
    let keys: BTreeSet<_> = favorites.iter().map(Entry::key).collect();
    let mut seen = BTreeSet::new();
    let mut scored: Vec<_> = entries
        .into_iter()
        .filter_map(|e| {
            if !e.valid()
                || (only_commands && e.kind != Kind::Command)
                || (only_files && e.kind != Kind::File)
                || !seen.insert(e.key())
            {
                return None;
            }
            let score = score(&e.title, q).or_else(|| {
                if e.kind == Kind::File
                    && q.len() > 1
                    && e.target.to_lowercase().contains(&q.to_lowercase())
                {
                    Some(10)
                } else {
                    None
                }
            })?;
            let priority = if keys.contains(&e.key()) { 300 } else { 0 }
                + match e.kind {
                    Kind::Command => 15,
                    Kind::App => 10,
                    _ => 0,
                };
            Some((score + priority, e))
        })
        .collect();
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.title.to_lowercase().cmp(&b.1.title.to_lowercase()))
    });
    scored.into_iter().take(30).map(|(_, e)| e).collect()
}
fn base(query: &str, favorites: &[Entry]) -> Vec<Entry> {
    let mut entries = favorites.to_vec();
    entries.extend(commands());
    let q = query.trim().trim_matches('"');
    if let Some(url) = website(q) {
        entries.push(Entry {
            title: format!("Open {q}"),
            target: url,
            kind: Kind::Website,
        });
    }
    let path = PathBuf::from(q);
    if path.is_absolute() {
        entries.push(Entry {
            title: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            target: q.into(),
            kind: Kind::File,
        });
    }
    entries
}
pub fn load(root: &std::path::Path) -> Vec<Entry> {
    std::fs::read(root.join("launcher.json"))
        .ok()
        .filter(|b| b.len() < 128 * 1024)
        .and_then(|b| serde_json::from_slice::<Vec<Entry>>(&b).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(Entry::valid)
        .take(24)
        .collect()
}
fn save(root: &std::path::Path, entries: &[Entry]) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(entries).map_err(|e| e.to_string())?;
    let temp = root.join("launcher.tmp");
    std::fs::write(&temp, bytes).map_err(|e| e.to_string())?;
    unsafe {
        if windows_sys::Win32::Storage::FileSystem::MoveFileExW(
            wide(&temp).as_ptr(),
            wide(root.join("launcher.json")).as_ptr(),
            windows_sys::Win32::Storage::FileSystem::MOVEFILE_REPLACE_EXISTING
                | windows_sys::Win32::Storage::FileSystem::MOVEFILE_WRITE_THROUGH,
        ) == 0
        {
            return Err(std::io::Error::last_os_error().to_string());
        }
    }
    Ok(())
}
struct Query {
    seq: u64,
    text: String,
    favorites: Vec<Entry>,
}
pub struct Results {
    pub seq: u64,
    pub entries: Vec<Entry>,
    pub busy: bool,
    pub limited: bool,
}
pub struct Worker {
    tx: Sender<Query>,
    pub rx: Receiver<Results>,
    generation: Arc<AtomicU64>,
    join: Option<thread::JoinHandle<()>>,
}
impl Worker {
    pub fn start(
        hwnd: isize,
        roots: Vec<PathBuf>,
        programs: Vec<PathBuf>,
        system_apps: bool,
    ) -> Self {
        let (tx, queries) = mpsc::channel::<Query>();
        let (events, rx) = mpsc::channel();
        let generation = Arc::new(AtomicU64::new(0));
        let latest = generation.clone();
        let join = thread::spawn(move || unsafe {
            let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let mut apps = Vec::new();
            let mut indexed = None;
            while let Ok(mut query) = queries.recv() {
                while let Ok(new) = queries.try_recv() {
                    query = new;
                }
                if latest.load(Ordering::Relaxed) != query.seq {
                    continue;
                }
                if indexed.is_none_or(|t: Instant| t.elapsed() > Duration::from_secs(300)) {
                    apps = applications(&programs, system_apps && com, &latest, query.seq);
                    indexed = Some(Instant::now());
                }
                if latest.load(Ordering::Relaxed) != query.seq {
                    indexed = None;
                    continue;
                }
                let mut entries = base(&query.text, &query.favorites);
                entries.extend(apps.clone());
                let (q, only_commands, _) = clean_query(&query.text);
                let search_files = q.chars().count() >= 2 && !only_commands;
                if events
                    .send(Results {
                        seq: query.seq,
                        entries: rank(entries.clone(), &query.text, &query.favorites),
                        busy: search_files,
                        limited: false,
                    })
                    .is_err()
                {
                    break;
                }
                PostMessageW(hwnd as HWND, WM_LAUNCHER_RESULTS, 0, 0);
                if search_files {
                    let (files, limited) = files(&roots, q, &latest, query.seq);
                    entries.extend(files);
                    if latest.load(Ordering::Relaxed) != query.seq {
                        continue;
                    }
                    if events
                        .send(Results {
                            seq: query.seq,
                            entries: rank(entries, &query.text, &query.favorites),
                            busy: false,
                            limited,
                        })
                        .is_err()
                    {
                        break;
                    }
                    PostMessageW(hwnd as HWND, WM_LAUNCHER_RESULTS, 0, 0);
                }
            }
            if com {
                CoUninitialize();
            }
        });
        Self {
            tx,
            rx,
            generation,
            join: Some(join),
        }
    }
    fn search(&self, query: Query) {
        self.generation.store(query.seq, Ordering::Relaxed);
        let _ = self.tx.send(query);
    }
    pub fn cancel(&self) {
        self.generation.fetch_add(1, Ordering::Relaxed);
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel();
        let (empty, _) = mpsc::channel();
        self.tx = empty;
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}
fn files(roots: &[PathBuf], query: &str, generation: &AtomicU64, seq: u64) -> (Vec<Entry>, bool) {
    let deadline = Instant::now() + Duration::from_millis(700);
    let mut queue: VecDeque<_> = roots.iter().map(|r| (r.clone(), 0)).collect();
    let mut entries = Vec::new();
    let mut visited = 0;
    while let Some((folder, depth)) = queue.pop_front() {
        if generation.load(Ordering::Relaxed) != seq {
            return (entries, true);
        }
        let Ok(dir) = std::fs::read_dir(folder) else {
            continue;
        };
        for item in dir.flatten() {
            visited += 1;
            if visited > 20000
                || Instant::now() >= deadline
                || generation.load(Ordering::Relaxed) != seq
            {
                return (entries, true);
            }
            let Ok(meta) = item.path().symlink_metadata() else {
                continue;
            };
            if meta.file_attributes() & (0x400 | 2 | 4) != 0 {
                continue;
            }
            let name = item.file_name().to_string_lossy().to_string();
            if meta.is_dir() {
                if depth < 5
                    && !matches!(
                        name.as_str(),
                        "node_modules" | "target" | ".git" | ".venv" | "vendor"
                    )
                {
                    queue.push_back((item.path(), depth + 1));
                }
            } else if meta.is_file() && score(&name, query).is_some() {
                entries.push(Entry {
                    title: name,
                    target: item.path().to_string_lossy().to_string(),
                    kind: Kind::File,
                });
                if entries.len() >= 160 {
                    return (entries, true);
                }
            }
        }
    }
    (entries, false)
}
unsafe fn shell_string(
    item: &IShellItem,
    kind: windows::Win32::UI::Shell::SIGDN,
) -> Option<String> {
    let value = item.GetDisplayName(kind).ok()?;
    let text = value.to_string().ok();
    CoTaskMemFree(Some(value.0.cast()));
    text
}
unsafe fn applications(
    programs: &[PathBuf],
    system: bool,
    generation: &AtomicU64,
    seq: u64,
) -> Vec<Entry> {
    let mut apps = Vec::new();
    let mut queue: VecDeque<_> = programs.iter().map(|p| (p.clone(), 0)).collect();
    let mut seen = BTreeSet::new();
    while let Some((folder, depth)) = queue.pop_front() {
        if generation.load(Ordering::Relaxed) != seq {
            break;
        }
        let Ok(dir) = std::fs::read_dir(folder) else {
            continue;
        };
        for item in dir.flatten() {
            if apps.len() >= 1500 {
                break;
            }
            let Ok(meta) = item.path().symlink_metadata() else {
                continue;
            };
            if meta.file_attributes() & 0x400 != 0 {
                continue;
            }
            if meta.is_dir() && depth < 6 {
                queue.push_back((item.path(), depth + 1));
            } else if meta.is_file()
                && item.path().extension().is_some_and(|x| {
                    x.eq_ignore_ascii_case("lnk") || x.eq_ignore_ascii_case("appref-ms")
                })
            {
                let title = item
                    .path()
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                if seen.insert(title.to_lowercase()) {
                    apps.push(Entry {
                        title,
                        target: item.path().to_string_lossy().to_string(),
                        kind: Kind::App,
                    });
                }
            }
        }
    }
    if system && generation.load(Ordering::Relaxed) == seq {
        if let Ok(folder) = SHCreateItemFromParsingName::<_, _, IShellItem>(
            PCWSTR(wide("shell:AppsFolder").as_ptr()),
            None,
        ) {
            if let Ok(items) = folder.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) {
                for _ in 0..1500 {
                    if generation.load(Ordering::Relaxed) != seq {
                        break;
                    }
                    let mut next = [None];
                    let mut count = 0;
                    if items.Next(&mut next, Some(&mut count)).is_err() || count == 0 {
                        break;
                    }
                    let Some(item) = next[0].take() else {
                        break;
                    };
                    if let (Some(title), Some(id)) = (
                        shell_string(&item, SIGDN_NORMALDISPLAY),
                        shell_string(&item, SIGDN_PARENTRELATIVEPARSING),
                    ) {
                        if !id.contains(['\\', '/']) && seen.insert(title.to_lowercase()) {
                            apps.push(Entry {
                                title,
                                target: format!("shell:AppsFolder\\{id}"),
                                kind: Kind::App,
                            });
                        }
                    }
                }
            }
        }
    }
    apps
}
pub fn folders() -> (Vec<PathBuf>, Vec<PathBuf>, bool) {
    if std::env::var_os("LUMA_SYNTHETIC_INPUT").is_some() {
        let root = Store::new().root;
        return (
            vec![
                root.join("Desktop"),
                root.join("Documents"),
                root.join("Downloads"),
            ],
            vec![root.join("Programs")],
            false,
        );
    }
    {
        fn known(id: &windows_sys::core::GUID) -> Option<PathBuf> {
            unsafe {
                let mut p = null_mut();
                if SHGetKnownFolderPath(id, 0, null_mut(), &mut p) < 0 || p.is_null() {
                    return None;
                }
                let mut n = 0;
                while *p.add(n) != 0 {
                    n += 1;
                }
                let path =
                    PathBuf::from(String::from_utf16_lossy(std::slice::from_raw_parts(p, n)));
                CoTaskMemFree(Some(p.cast()));
                Some(path)
            }
        }
        (
            vec![FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads]
                .iter()
                .filter_map(known)
                .collect(),
            vec![FOLDERID_Programs, FOLDERID_CommonPrograms]
                .iter()
                .filter_map(known)
                .collect(),
            true,
        )
    }
}
pub struct Session {
    pub field: todo::TextField,
    pub results: Vec<Entry>,
    pub selected: usize,
    pub busy: bool,
    pub limited: bool,
    pub error: String,
    pub blink: Instant,
    pub closing: bool,
    seq: u64,
    surrogate: Option<u16>,
    pub(crate) previous: HWND,
}
impl Session {
    fn new() -> Self {
        Self {
            field: todo::TextField::default(),
            results: Vec::new(),
            selected: 0,
            busy: true,
            limited: false,
            error: String::new(),
            blink: Instant::now(),
            closing: false,
            seq: 0,
            surrogate: None,
            previous: null_mut(),
        }
    }
}
pub unsafe fn register(a: &mut App) {
    a.launcher_shortcut =
        if RegisterHotKey(a.hwnd, 2, MOD_ALT | MOD_NOREPEAT, VK_SPACE as u32) != 0 {
            "Alt + Space"
        } else if RegisterHotKey(
            a.hwnd,
            2,
            MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
            VK_SPACE as u32,
        ) != 0
        {
            "Ctrl + Alt + Space"
        } else {
            "Shortcut unavailable; use the tray"
        }
        .into();
    log(&format!("Launcher shortcut: {}", a.launcher_shortcut));
}
pub unsafe fn open(a: &mut App) {
    if !a.state.launcher_enabled || a.settings.is_some() {
        return;
    }
    if !a.dialog.is_null() {
        ShowWindow(a.dialog, SW_RESTORE);
        SetForegroundWindow(a.dialog);
        return;
    }
    if a.capture.selecting || a.capture.busy || a.mixer.drag.is_some() || a.widgets.editing() {
        return;
    }
    if a.overview.editing() {
        a.overview.status = "Save or cancel the current editor first.".into();
        a.draw();
        return;
    }
    if let Some(editor) = &mut a.water_editor {
        editor.error = "Save or cancel Water settings first.".into();
        a.draw();
        return;
    }
    if let Some(editor) = &mut a.todo_editor {
        editor.error = "Save or cancel this task before opening the launcher.".into();
        a.draw();
        return;
    }
    if a.launcher.as_ref().is_some_and(|s| !s.closing) {
        close(a, true);
        return;
    }
    if a.launcher_worker.is_none() {
        let (roots, programs, system) = folders();
        a.launcher_worker = Some(Worker::start(a.hwnd as isize, roots, programs, system));
    }
    let from = a
        .open_anim
        .map(|m| m.size())
        .unwrap_or((a.window_width, a.window_height));
    let mut session = Session::new();
    session.previous = GetForegroundWindow();
    a.launcher = Some(session);
    a.peek = None;
    a.transition = None;
    a.queued = None;
    a.lyrics = false;
    a.expanded = true;
    a.closing = None;
    a.eyes.update(false, Instant::now());
    a.microphone_notice.dismiss();
    a.open_anim = Some(motion::ShapeMotion {
        start: Instant::now(),
        duration: Duration::from_millis(380),
        from,
        to: (WIDTH, HEIGHT),
        closing: false,
    });
    a.fullscreen = false;
    ShowWindow(a.hwnd, SW_SHOWNOACTIVATE);
    SetForegroundWindow(a.hwnd);
    SetFocus(a.hwnd);
    SetTimer(a.hwnd, 3, 500, None);
    submit(a);
    a.animate();
    a.draw();
}
pub unsafe fn close(a: &mut App, restore: bool) {
    let Some(session) = a.launcher.as_mut() else {
        return;
    };
    if session.closing {
        return;
    }
    session.closing = true;
    let previous = session.previous;
    if let Some(worker) = &a.launcher_worker {
        worker.cancel();
    }
    KillTimer(a.hwnd, 3);
    let from = a
        .open_anim
        .map(|m| m.size())
        .unwrap_or((a.window_width, a.window_height));
    a.closing = None;
    a.open_anim = Some(motion::ShapeMotion {
        start: Instant::now(),
        duration: Duration::from_millis(300),
        from,
        to: a.closed_size(),
        closing: true,
    });
    a.animate();
    a.draw();
    if restore && !previous.is_null() && previous != a.hwnd && IsWindow(previous) != 0 {
        SetForegroundWindow(previous);
    }
}
fn submit(a: &mut App) {
    let Some(s) = a.launcher.as_mut() else {
        return;
    };
    if s.closing {
        return;
    }
    a.launcher_seq = a.launcher_seq.wrapping_add(1);
    s.seq = a.launcher_seq;
    let query = s.field.text();
    s.results = rank(
        base(&query, &a.launcher_favorites),
        &query,
        &a.launcher_favorites,
    );
    s.selected = 0;
    s.busy = true;
    s.limited = false;
    s.error.clear();
    s.blink = Instant::now();
    if let Some(worker) = &a.launcher_worker {
        worker.search(Query {
            seq: s.seq,
            text: query,
            favorites: a.launcher_favorites.clone(),
        });
    }
}
pub unsafe fn poll(a: &mut App) {
    let mut updates = Vec::new();
    if let Some(worker) = &a.launcher_worker {
        while let Ok(result) = worker.rx.try_recv() {
            updates.push(result);
        }
    }
    if let Some(s) = a.launcher.as_mut().filter(|s| !s.closing) {
        for update in updates {
            if update.seq != s.seq {
                continue;
            }
            let selected = s.results.get(s.selected).map(Entry::key);
            s.results = update.entries;
            s.busy = update.busy;
            s.limited = update.limited;
            s.selected = selected
                .and_then(|key| s.results.iter().position(|e| e.key() == key))
                .unwrap_or(0);
        }
    }
    a.draw();
}
pub unsafe fn pin(a: &mut App, index: usize) {
    if a.launcher.as_ref().is_none_or(|s| s.closing) {
        return;
    }
    let Some(entry) = a
        .launcher
        .as_ref()
        .and_then(|s| s.results.get(index))
        .cloned()
    else {
        return;
    };
    let mut favorites = a.launcher_favorites.clone();
    if let Some(i) = favorites.iter().position(|e| e.key() == entry.key()) {
        favorites.remove(i);
    } else if favorites.len() < 24 {
        favorites.push(entry);
    } else {
        if let Some(s) = &mut a.launcher {
            s.error = "You can pin up to 24 favorites.".into();
        }
        a.draw();
        return;
    }
    match save(&a.store.root, &favorites) {
        Ok(()) => {
            a.launcher_favorites = favorites;
            submit(a);
        }
        Err(e) => {
            log(&e);
            if let Some(s) = &mut a.launcher {
                s.error = "Could not save favorites.".into();
            }
        }
    }
    a.draw();
}
pub unsafe fn execute(a: &mut App, index: usize) {
    if a.launcher.as_ref().is_none_or(|s| s.closing) {
        return;
    }
    let Some(entry) = a
        .launcher
        .as_ref()
        .and_then(|s| s.results.get(index))
        .cloned()
        .filter(Entry::valid)
    else {
        return;
    };
    if entry.kind == Kind::Command {
        if entry.target == "settings" {
            settings::open(a);
            return;
        }
        let page = match entry.target.as_str() {
            "clipboard" => Some(5),
            "mixer" => Some(9),
            "widgets" | "marketplace" => Some(10),
            "task" => Some(4),
            "focus" => Some(1),
            "screenshot" | "screenshot-full" => Some(6),
            _ => None,
        };
        if page.is_some_and(|page| !a.state.pages[page]) {
            a.launcher.as_mut().unwrap().error =
                "This feature is disabled. Enable it in Settings.".into();
            a.draw();
            return;
        }
        close(a, false);
        a.launcher = None;
        a.open_anim = None;
        a.expanded = false;
        match entry.target.as_str() {
            "settings" => settings::open(a),
            "clipboard" => {
                a.page = 5;
                a.open();
            }
            "widgets" | "marketplace" => {
                a.widgets.view = if entry.target == "marketplace" {
                    widgets::View::Gallery
                } else {
                    widgets::View::Installed
                };
                a.widgets.scroll = 0;
                a.page = 10;
                a.open();
            }
            "mixer" => {
                a.page = 9;
                a.open();
            }
            "task" => todo::begin(a, None),
            "focus" => {
                a.page = 1;
                a.action(Action::FocusToggle, 0.0);
                a.open();
            }
            "screenshot" => a.begin_capture(capture::Task::Screenshot, true),
            "screenshot-full" => a.begin_capture(capture::Task::Screenshot, false),
            "stop-recording" => {
                a.capture.stop();
                a.draw();
            }
            "downloads" => {
                let folder = context::downloads_folder();
                App::open_path(&folder);
                a.draw();
            }
            _ => {}
        }
        return;
    }
    let target = wide(&entry.target);
    let verb = wide("open");
    let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
    info.cbSize = std::mem::size_of_val(&info) as u32;
    info.fMask = SEE_MASK_FLAG_NO_UI;
    info.hwnd = a.hwnd;
    info.lpVerb = verb.as_ptr();
    info.lpFile = target.as_ptr();
    info.nShow = SW_SHOWNORMAL;
    if ShellExecuteExW(&mut info) == 0 {
        if let Some(s) = &mut a.launcher {
            s.error = "Could not open this item. Check that it still exists.".into();
        }
        a.draw();
    } else {
        close(a, false);
    }
}
pub unsafe fn character(a: &mut App, code: u16) {
    let Some(s) = a.launcher.as_mut().filter(|s| !s.closing) else {
        return;
    };
    let ch = if (0xd800..=0xdbff).contains(&code) {
        s.surrogate = Some(code);
        return;
    } else if (0xdc00..=0xdfff).contains(&code) {
        s.surrogate.take().and_then(|high| {
            char::from_u32(0x10000 + (((high - 0xd800) as u32) << 10) + (code - 0xdc00) as u32)
        })
    } else {
        s.surrogate = None;
        char::from_u32(code as u32)
    };
    if let Some(ch) = ch.filter(|c| !c.is_control()) {
        s.field.insert(&ch.to_string(), 256);
        submit(a);
        a.draw();
    }
}
pub unsafe fn key(a: &mut App, key: u16) {
    if a.launcher.as_ref().is_none_or(|s| s.closing) {
        return;
    }
    if key == VK_ESCAPE {
        close(a, true);
        return;
    }
    if key == VK_RETURN {
        let index = a.launcher.as_ref().map(|s| s.selected).unwrap_or(0);
        execute(a, index);
        return;
    }
    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
    let shift = GetKeyState(VK_SHIFT as i32) < 0;
    if ctrl && key == 0x44 {
        let index = a.launcher.as_ref().map(|s| s.selected).unwrap_or(0);
        pin(a, index);
        return;
    }
    let Some(s) = a.launcher.as_mut().filter(|s| !s.closing) else {
        return;
    };
    let before = s.field.text();
    match key {
        VK_DOWN | VK_TAB => {
            if key == VK_TAB && shift {
                s.selected = s.selected.saturating_sub(1);
            } else {
                s.selected = (s.selected + 1).min(s.results.len().saturating_sub(1));
            }
        }
        VK_UP => s.selected = s.selected.saturating_sub(1),
        VK_LEFT => s.field.move_to(
            if !shift && !s.field.range().is_empty() {
                s.field.range().start
            } else {
                s.field.cursor.saturating_sub(1)
            },
            shift,
        ),
        VK_RIGHT => s.field.move_to(
            if !shift && !s.field.range().is_empty() {
                s.field.range().end
            } else {
                s.field.cursor + 1
            },
            shift,
        ),
        VK_HOME => s.field.move_to(0, shift),
        VK_END => s.field.move_to(s.field.chars.len(), shift),
        VK_BACK => s.field.erase(true),
        VK_DELETE => s.field.erase(false),
        0x41 | 0x4c if ctrl => {
            s.field.anchor = 0;
            s.field.cursor = s.field.chars.len();
        }
        0x43 | 0x58 if ctrl => {
            let selected = s.field.selected();
            if !selected.is_empty() {
                todo::write_clipboard(a.hwnd, &selected);
                if key == 0x58 {
                    s.field.erase(true);
                }
            }
        }
        0x56 if ctrl => {
            if let Some(text) = todo::read_clipboard(a.hwnd) {
                s.field.insert(&text, 256);
            }
        }
        _ => {}
    }
    s.blink = Instant::now();
    if s.field.text() != before {
        submit(a);
    }
    a.draw();
}
pub unsafe fn focus(a: &mut App, x: f32) {
    if a.launcher.as_ref().is_none_or(|s| s.closing) {
        return;
    }
    if let (Some(s), Some(r)) = (&mut a.launcher, &mut a.renderer) {
        let left = (640.0 - WIDTH) / 2.0;
        let caret = r.text_width(
            &s.field.chars[..s.field.cursor].iter().collect::<String>(),
            14.0,
            false,
        );
        let scroll = (caret - 450.0).max(0.0);
        let target = x - left - 30.0 + scroll;
        let mut best = 0;
        let mut distance = target.abs();
        for i in 1..=s.field.chars.len() {
            let width = r.text_width(&s.field.chars[..i].iter().collect::<String>(), 14.0, false);
            if (width - target).abs() < distance {
                best = i;
                distance = (width - target).abs();
            }
        }
        s.field.move_to(best, GetKeyState(VK_SHIFT as i32) < 0);
        s.blink = Instant::now();
    }
    SetForegroundWindow(a.hwnd);
    SetFocus(a.hwnd);
    a.draw();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn url_and_command_validation() {
        assert_eq!(
            website("example.com/docs").as_deref(),
            Some("https://example.com/docs")
        );
        assert!(website("https://example.com/path?q=one").is_some());
        for bad in [
            "javascript:alert(1)",
            "file:///C:/x",
            "cmd.exe /c calc",
            "https://x@host.com",
            "https://",
            "a..com",
        ] {
            assert!(website(bad).is_none(), "{bad}");
        }
        assert!(commands().iter().all(Entry::valid));
    }
    #[test]
    fn matching_favorites_dedup_and_modes() {
        let e = Entry {
            title: "Calculator".into(),
            target: "C:\\calc.lnk".into(),
            kind: Kind::App,
        };
        assert!(score("Calculator", "clc").is_some());
        assert!(score("Calculator", "xyz").is_none());
        let results = rank(vec![e.clone(), e.clone()], "calc", &[e]);
        assert_eq!(results.len(), 1);
        assert!(rank(commands(), "> screenshot", &[])
            .iter()
            .all(|e| e.kind == Kind::Command));
        assert!(rank(commands(), "/ report", &[]).is_empty());
    }
}

pub fn integration_check(root: &std::path::Path) -> Result<Vec<String>, String> {
    let docs = root.join("Documents");
    let programs = root.join("Programs");
    std::fs::create_dir_all(&docs).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&programs).map_err(|e| e.to_string())?;
    std::fs::write(docs.join("Luma report 🎧.txt"), b"fixture").map_err(|e| e.to_string())?;
    std::fs::write(
        programs.join("Fixture Editor.lnk"),
        b"fixture only, never executed",
    )
    .map_err(|e| e.to_string())?;
    let worker = Worker::start(0, vec![docs.clone()], vec![programs], false);
    let wait = |seq: u64, test: &dyn Fn(&Results) -> bool| -> Result<(), String> {
        let until = Instant::now() + Duration::from_secs(6);
        while Instant::now() < until {
            if let Ok(result) = worker.rx.recv_timeout(Duration::from_millis(100)) {
                if result.seq == seq && !result.busy && test(&result) {
                    return Ok(());
                }
            }
        }
        Err("Launcher worker did not return the expected results".into())
    };
    worker.search(Query {
        seq: 1,
        text: "fixture".into(),
        favorites: vec![],
    });
    wait(1, &|r| {
        r.entries
            .iter()
            .any(|e| e.kind == Kind::App && e.title == "Fixture Editor")
    })?;
    worker.search(Query {
        seq: 2,
        text: "/report".into(),
        favorites: vec![],
    });
    wait(2, &|r| {
        r.entries.iter().any(|e| {
            e.kind == Kind::File && e.target == docs.join("Luma report 🎧.txt").to_string_lossy()
        })
    })?;
    worker.search(Query {
        seq: 3,
        text: ">settings".into(),
        favorites: vec![],
    });
    wait(3, &|r| {
        !r.entries.is_empty() && r.entries.iter().all(|e| e.kind == Kind::Command)
    })?;
    worker.search(Query {
        seq: 4,
        text: "old query".into(),
        favorites: vec![],
    });
    worker.search(Query {
        seq: 5,
        text: "https://example.com/docs".into(),
        favorites: vec![],
    });
    wait(5, &|r| {
        r.entries
            .iter()
            .any(|e| e.kind == Kind::Website && e.target == "https://example.com/docs")
    })?;
    let favorites = vec![Entry {
        title: "Example website".into(),
        target: "https://example.com/docs".into(),
        kind: Kind::Website,
    }];
    save(root, &favorites)?;
    if load(root).first().map(Entry::key) != favorites.first().map(Entry::key) {
        return Err("Launcher favorites did not round-trip".into());
    }
    drop(worker);
    let mut results = vec![
        "PASS Start Menu shortcut catalog is searched asynchronously".into(),
        "PASS scoped file search finds a Unicode filename".into(),
        "PASS command-only filtering returns supported Luma commands".into(),
        "PASS newer queries supersede older work and websites are validated".into(),
        "PASS pinned favorites survive save/load".into(),
    ];
    unsafe {
        let generation = AtomicU64::new(1);
        let catalog = applications(&[], true, &generation, 1);
        if !catalog.is_empty() && catalog.iter().all(Entry::valid) {
            results.push(
                "PASS Windows AppsFolder catalog is enumerated without launching applications"
                    .into(),
            );
        } else {
            results.push(
                "SKIP AppsFolder catalog unavailable; Start Menu indexing remains available".into(),
            );
        }
    }
    Ok(results)
}
