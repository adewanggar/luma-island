//! Declarative widget packages: native rendering, explicit installation, no executable code.
use crate::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::Read,
    path::Path,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc,
    },
    thread,
};

pub const WIDTH: f32 = 560.;
pub const HEIGHT: f32 = 276.;
const MAX_PACKAGE: usize = 65_536;
const MAX_INSTALLED: usize = 24;
const ROWS: usize = 3;
/// Stable across reorder/restart/update; collisions are explicitly rejected at import/load.
pub fn page_id(id: &str) -> usize {
    let mut hash = 2166136261u32;
    for b in id.bytes() {
        hash = (hash ^ b as u32).wrapping_mul(16777619);
    }
    ((hash & 0x3fff_ffff) | 0x4000_0000) as usize
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Github,
    Website,
    Music,
    Productivity,
    Links,
    Custom,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub label: String,
    pub url: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub kind: Kind,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub links: Vec<Link>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<widget_layout::Layout>,
}
fn text(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.chars().count() <= max && !value.chars().any(char::is_control)
}
fn version(value: &str) -> Option<[u32; 3]> {
    let numbers: Vec<_> = value
        .split('.')
        .map(str::parse::<u32>)
        .collect::<Result<_, _>>()
        .ok()?;
    numbers.try_into().ok()
}
/// A deliberately narrow HTTPS URL grammar. No credentials, ports, local names or IP literals.
pub fn https(value: &str) -> Result<(String, String), String> {
    if value.len() > 1024
        || !value.is_ascii()
        || value.chars().any(|c| c.is_whitespace() || c.is_control())
        || value.contains(['\\', '#', '"', '<', '>', '`', '{', '}', '|', '^'])
    {
        return Err("Use a public HTTPS address (ASCII or percent-encoded).".into());
    }
    let rest = value
        .strip_prefix("https://")
        .ok_or("Use an https:// address.")?;
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    let host = rest[..end].to_ascii_lowercase();
    if host.len() > 253
        || !host.contains('.')
        || !host.bytes().any(|b| b.is_ascii_alphabetic())
        || host.ends_with(".local")
        || host.ends_with(".localhost")
        || host.ends_with(".internal")
        || host.split('.').any(|label| {
            label.is_empty()
                || label.len() > 63
                || label.starts_with('-')
                || label.ends_with('-')
                || !label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return Err("Use a public domain, without a port or sign-in details.".into());
    }
    let path = if end == rest.len() {
        "/".into()
    } else if rest.as_bytes()[end] == b'?' {
        format!("/{}", &rest[end..])
    } else {
        rest[end..].into()
    };
    Ok((host, path))
}
fn repo(value: &str) -> bool {
    let parts: Vec<_> = value.split('/').collect();
    parts.len() == 2
        && parts.iter().all(|v| {
            !v.is_empty()
                && v.len() <= 100
                && *v != "."
                && *v != ".."
                && v.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        })
}
impl Manifest {
    pub fn validate(&self) -> Result<(), String> {
        if ![1, 2].contains(&self.schema) {
            return Err("This widget needs a different Luma widget API version.".into());
        }
        if (self.schema == 1 && (self.layout.is_some() || self.kind == Kind::Custom))
            || (self.schema == 2 && self.layout.is_none())
        {
            return Err("Custom layouts require schema 2 and a layout object.".into());
        }
        if self.id.is_empty()
            || self.id.len() > 64
            || !self
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-".contains(&b))
            || self.id.starts_with('.')
            || self.id.ends_with('.')
            || self.id.contains("..")
        {
            return Err(
                "Widget ID must be a short lowercase name, such as community.links.".into(),
            );
        }
        if !text(&self.name, 40)
            || !text(&self.author, 60)
            || !text(&self.description, 160)
            || self.version.len() > 24
            || version(&self.version).is_none()
        {
            return Err("Invalid widget name, author, description or version.".into());
        }
        match self.kind {
            Kind::Github if !repo(&self.target) => {
                return Err(
                    "Repository must be owner/repository (public repositories only).".into(),
                )
            }
            Kind::Website => {
                https(&self.target)?;
            }
            Kind::Music | Kind::Productivity | Kind::Links | Kind::Custom
                if !self.target.is_empty() =>
            {
                return Err("This widget type does not accept a network target.".into())
            }
            _ => {}
        }
        if self.links.len() > 4
            || (self.kind == Kind::Links && self.links.is_empty())
            || (self.kind != Kind::Links && !self.links.is_empty())
        {
            return Err("A links widget needs 1–4 links; other types do not accept links.".into());
        }
        for link in &self.links {
            if !text(&link.label, 36) {
                return Err("Link labels must be 1–36 characters.".into());
            }
            https(&link.url)?;
        }
        if let Some(layout) = &self.layout {
            layout.validate(&self.kind)?;
        }
        Ok(())
    }
    pub fn permission(&self) -> String {
        match self.kind {
            Kind::Github => format!(
                "Public repository data · api.github.com/repos/{}",
                self.target
            ),
            Kind::Website => format!("HTTPS status check · {}", self.target),
            Kind::Music => {
                "Uses Luma's existing Windows music controls (Music must be enabled).".into()
            }
            Kind::Productivity => "Shows Luma's task totals and focus timer, locally.".into(),
            Kind::Links => format!(
                "{} HTTPS links · opened only when clicked",
                self.links.len()
            ),
            Kind::Custom => format!(
                "Custom page · {} native elements · local data and clicked links",
                self.layout.as_ref().map(|l| l.elements.len()).unwrap_or(0)
            ),
        }
    }
    fn key(&self) -> String {
        format!("{}:{:?}:{}", self.id, self.kind, self.target)
    }
    fn interval(&self) -> Duration {
        Duration::from_secs(if self.kind == Kind::Github { 300 } else { 60 })
    }
}
pub fn parse(bytes: &[u8]) -> Result<Manifest, String> {
    if bytes.len() > MAX_PACKAGE {
        return Err("Widget packages must be smaller than 64 KiB.".into());
    }
    let manifest: Manifest = serde_json::from_slice(bytes).map_err(|_| {
        "Invalid widget JSON or unsupported fields. Use widget API schema 1 or 2.".to_string()
    })?;
    manifest.validate()?;
    Ok(manifest)
}
pub fn read_package(path: &Path) -> Result<Manifest, String> {
    let mut data = Vec::new();
    std::fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take((MAX_PACKAGE + 1) as u64)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    parse(&data)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Installed {
    pub manifest: Manifest,
    pub enabled: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    pub installed: Vec<Installed>,
    pub selected: Option<String>,
}
impl Library {
    pub fn page_ids(&self) -> Vec<usize> {
        self.installed
            .iter()
            .filter(|w| w.enabled)
            .map(|w| page_id(&w.manifest.id))
            .collect()
    }
    pub fn page(&self, id: usize) -> Option<&Installed> {
        self.installed
            .iter()
            .find(|w| page_id(&w.manifest.id) == id)
    }
    pub fn load(root: &Path) -> (Self, String) {
        let path = root.join("widgets.json");
        if !path.exists() {
            return (Self::default(), String::new());
        }
        let result = (|| -> Result<Self, String> {
            let mut data = Vec::new();
            std::fs::File::open(path)
                .map_err(|e| e.to_string())?
                .take(2_000_001)
                .read_to_end(&mut data)
                .map_err(|e| e.to_string())?;
            if data.len() > 2_000_000 {
                return Err("Widget library is too large.".into());
            }
            let library: Self = serde_json::from_slice(&data)
                .map_err(|_| "Could not read widgets.json; original file kept.".to_string())?;
            let mut ids = std::collections::BTreeSet::new();
            let mut pages = std::collections::BTreeSet::new();
            if library.installed.len() > MAX_INSTALLED
                || library.installed.iter().any(|w| {
                    w.manifest.validate().is_err()
                        || !ids.insert(&w.manifest.id)
                        || !pages.insert(page_id(&w.manifest.id))
                })
            {
                return Err("Invalid widget library; original file kept.".into());
            }
            Ok(library)
        })();
        match result {
            Ok(library) => (library, String::new()),
            Err(error) => (Self::default(), error),
        }
    }
    pub fn save(&self, root: &Path) -> Result<(), String> {
        std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
        let tmp = root.join("widgets.json.tmp");
        std::fs::write(
            &tmp,
            serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        unsafe {
            if windows_sys::Win32::Storage::FileSystem::MoveFileExW(
                wide(tmp).as_ptr(),
                wide(root.join("widgets.json")).as_ptr(),
                windows_sys::Win32::Storage::FileSystem::MOVEFILE_REPLACE_EXISTING
                    | windows_sys::Win32::Storage::FileSystem::MOVEFILE_WRITE_THROUGH,
            ) == 0
            {
                return Err("Could not save widget changes.".into());
            }
        }
        Ok(())
    }
    pub fn install(&mut self, manifest: Manifest, configure: bool) -> Result<(), String> {
        manifest.validate()?;
        if self.installed.iter().any(|w| {
            w.manifest.id != manifest.id && page_id(&w.manifest.id) == page_id(&manifest.id)
        }) {
            return Err(
                "This widget ID conflicts with another page. Choose a different widget ID.".into(),
            );
        }
        if let Some(existing) = self
            .installed
            .iter_mut()
            .find(|w| w.manifest.id == manifest.id)
        {
            if !configure && version(&manifest.version) <= version(&existing.manifest.version) {
                return Err(
                    "This version is already installed. Import a newer version to update.".into(),
                );
            }
            existing.manifest = manifest;
        } else {
            if self.installed.len() >= MAX_INSTALLED {
                return Err("Up to 24 widgets can be installed. Remove one first.".into());
            }
            self.installed.push(Installed {
                manifest,
                enabled: true,
            });
        }
        Ok(())
    }
    fn reorder(&mut self, index: usize, delta: i32) {
        let next = index as i32 + delta;
        if index < self.installed.len() && next >= 0 && (next as usize) < self.installed.len() {
            self.installed.swap(index, next as usize);
        }
    }
}
pub fn catalog() -> Vec<Manifest> {
    vec![
        (
            "luma.github",
            "GitHub repository",
            "Stars, forks and open issues for a public repository.",
            Kind::Github,
            "rust-lang/rust",
        ),
        (
            "luma.website",
            "Website monitor",
            "HTTP status and response time for your website while this widget is open.",
            Kind::Website,
            "https://github.com",
        ),
        (
            "luma.music",
            "Music companion",
            "Spotify, YouTube and other Windows media sessions in your notch.",
            Kind::Music,
            "",
        ),
        (
            "luma.productivity",
            "Daily focus",
            "Your unfinished tasks and focus timer, together.",
            Kind::Productivity,
            "",
        ),
    ]
    .into_iter()
    .map(|(id, name, description, kind, target)| Manifest {
        schema: 1,
        id: id.into(),
        name: name.into(),
        version: "1.0.0".into(),
        author: "Luma".into(),
        description: description.into(),
        kind,
        target: target.into(),
        links: vec![],
        layout: None,
    })
    .collect()
}
pub struct Review {
    pub manifest: Manifest,
    pub target: todo::TextField,
    pub configure: bool,
    pub focused: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Installed,
    Gallery,
    Detail,
}
#[derive(Clone, Debug)]
pub struct Reading {
    pub title: String,
    pub detail: String,
    pub ok: bool,
    pub retry_seconds: u64,
}
struct Cached {
    reading: Reading,
    checked: Instant,
}
pub struct Widgets {
    pub library: Library,
    pub view: View,
    pub scroll: usize,
    pub status: String,
    pub review: Option<Review>,
    pub builder: Option<widget_builder::Session>,
    worker: Option<Worker>,
    active: Option<(String, u64)>,
    readings: BTreeMap<String, Cached>,
}
impl Widgets {
    pub fn new(root: &Path) -> Self {
        let (library, status) = Library::load(root);
        let view = View::Installed;
        Self {
            library,
            view,
            scroll: 0,
            status,
            review: None,
            builder: None,
            worker: None,
            active: None,
            readings: BTreeMap::new(),
        }
    }
    pub fn editing(&self) -> bool {
        self.review.is_some() || self.builder.is_some()
    }
    fn selected(&self) -> Option<&Manifest> {
        self.library
            .installed
            .iter()
            .find(|w| w.enabled && Some(&w.manifest.id) == self.library.selected.as_ref())
            .map(|w| &w.manifest)
    }
    pub fn displayed(&self, page: usize) -> Option<&Manifest> {
        if page == 10 {
            self.selected()
        } else {
            self.library
                .page(page)
                .filter(|w| w.enabled)
                .map(|w| &w.manifest)
        }
    }
    pub fn network_text(&self, manifest: &Manifest, detail: bool) -> String {
        self.readings
            .get(&manifest.key())
            .map(|c| {
                if detail {
                    c.reading.detail.clone()
                } else {
                    c.reading.title.clone()
                }
            })
            .unwrap_or_else(|| {
                if self
                    .active
                    .as_ref()
                    .is_some_and(|(id, _)| id == &manifest.key())
                {
                    "Checking…".into()
                } else {
                    "Not checked yet".into()
                }
            })
    }
    pub fn cancel_network(&mut self) {
        self.cancel_request();
    }
    fn commit(&mut self, library: Library, root: &Path) -> bool {
        match library.save(root) {
            Ok(()) => {
                self.library = library;
                self.status.clear();
                true
            }
            Err(e) => {
                self.status = e;
                false
            }
        }
    }
    fn cancel_request(&mut self) {
        if self.active.take().is_some() {
            if let Some(worker) = &self.worker {
                worker.cancel();
            }
        }
    }
    pub fn stop(&mut self) {
        self.cancel_request();
        self.worker = None;
    }
    fn poll(&mut self) -> bool {
        let mut changed = false;
        if let Some(worker) = &self.worker {
            while let Ok((key, epoch, reading)) = worker.rx.try_recv() {
                if self.active.as_ref() == Some(&(key.clone(), epoch)) {
                    self.readings.insert(
                        key,
                        Cached {
                            reading,
                            checked: Instant::now(),
                        },
                    );
                    self.active = None;
                    changed = true;
                }
            }
        }
        changed
    }
}
pub struct Worker {
    tx: mpsc::SyncSender<(Manifest, u64)>,
    rx: mpsc::Receiver<(String, u64, Reading)>,
    generation: Arc<AtomicU64>,
}
impl Worker {
    fn start(hwnd: isize) -> Result<Self, String> {
        let (tx, cmd) = mpsc::sync_channel::<(Manifest, u64)>(1);
        let (out, rx) = mpsc::sync_channel(2);
        let generation = Arc::new(AtomicU64::new(0));
        let token = generation.clone();
        thread::Builder::new()
            .name("Luma widgets".into())
            .stack_size(512 * 1024)
            .spawn(move || {
                while let Ok((manifest, epoch)) = cmd.recv() {
                    if token.load(Ordering::Relaxed) != epoch {
                        continue;
                    }
                    let reading = fetch(&manifest, &token, epoch);
                    if token.load(Ordering::Relaxed) == epoch {
                        let _ = out.try_send((manifest.key(), epoch, reading));
                        unsafe {
                            PostMessageW(hwnd as HWND, WM_WIDGETS_READY, 0, 0);
                        }
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { tx, rx, generation })
    }
    fn cancel(&self) {
        self.generation.fetch_add(1, Ordering::Relaxed);
    }
    fn request(&self, manifest: Manifest) -> Option<u64> {
        let epoch = self.generation.fetch_add(1, Ordering::Relaxed) + 1;
        self.tx.try_send((manifest, epoch)).ok().map(|_| epoch)
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel();
    }
}

pub unsafe fn services(a: &mut App) {
    if !a.state.pages[10] || a.session_locked {
        a.widgets.stop();
        return;
    }
    let visible = a.expanded
        && (a.page == 10 || a.widgets.library.page(a.page).is_some())
        && a.settings.is_none()
        && a.launcher.is_none()
        && !a.fullscreen
        && a.open_anim.is_none_or(|m| !m.closing)
        && (a.page != 10 || a.widgets.view == View::Detail)
        && !a.widgets.editing();
    if !visible {
        a.widgets.cancel_request();
        return;
    }
    let Some(manifest) = a
        .widgets
        .displayed(a.page)
        .cloned()
        .filter(|m| matches!(m.kind, Kind::Github | Kind::Website))
    else {
        a.widgets.cancel_request();
        return;
    };
    let key = manifest.key();
    if a.widgets.active.as_ref().is_some_and(|(id, _)| id != &key) {
        a.widgets.cancel_request();
    }
    if a.widgets.active.is_some() {
        return;
    }
    if a.widgets.readings.get(&key).is_some_and(|c| {
        c.checked.elapsed()
            < manifest
                .interval()
                .max(Duration::from_secs(c.reading.retry_seconds))
    }) {
        return;
    }
    if a.preview || a.synthetic_input {
        return;
    }
    if a.widgets.worker.is_none() {
        match Worker::start(a.hwnd as isize) {
            Ok(w) => a.widgets.worker = Some(w),
            Err(e) => {
                a.widgets.status = e;
                return;
            }
        }
    }
    if let Some(epoch) = a.widgets.worker.as_ref().and_then(|w| w.request(manifest)) {
        a.widgets.active = Some((key, epoch));
    }
}
pub unsafe fn poll(a: &mut App) {
    if a.widgets.poll() && a.expanded && (a.page == 10 || a.widgets.library.page(a.page).is_some())
    {
        a.draw();
    }
}

fn fetch(manifest: &Manifest, token: &AtomicU64, epoch: u64) -> Reading {
    let url = if manifest.kind == Kind::Github {
        format!("https://api.github.com/repos/{}", manifest.target)
    } else {
        manifest.target.clone()
    };
    let start = Instant::now();
    match http(&url, manifest.kind == Kind::Github, token, epoch) {
        Ok((status, body)) if manifest.kind == Kind::Github && status == 200 => {
            github_reading(&body).unwrap_or(Reading {
                title: "Invalid repository response".into(),
                detail: "Try again later.".into(),
                ok: false,
                retry_seconds: 300,
            })
        }
        Ok((status, _)) if manifest.kind == Kind::Website => Reading {
            title: if (200..300).contains(&status) {
                "Responding".into()
            } else if (300..400).contains(&status) {
                "Redirect response".into()
            } else {
                "Needs attention".into()
            },
            detail: format!("HTTP {status} · {} ms", start.elapsed().as_millis()),
            ok: (200..400).contains(&status),
            retry_seconds: if status == 429 || status == 503 {
                300
            } else {
                0
            },
        },
        Ok((status, _)) => Reading {
            title: if status == 404 {
                "Repository not found"
            } else if status == 403 || status == 429 {
                "GitHub request limit"
            } else {
                "Repository unavailable"
            }
            .into(),
            detail: format!("HTTP {status} · public repositories only"),
            ok: false,
            retry_seconds: if status == 403 || status == 429 {
                3600
            } else {
                300
            },
        },
        Err(error) => Reading {
            title: "Could not check right now".into(),
            detail: error,
            ok: false,
            retry_seconds: 60,
        },
    }
}
fn github_reading(body: &[u8]) -> Option<Reading> {
    let value: serde_json::Value = serde_json::from_slice(body).ok()?;
    let stars = value.get("stargazers_count")?.as_u64()?;
    let forks = value.get("forks_count")?.as_u64()?;
    let issues = value.get("open_issues_count")?.as_u64()?;
    Some(Reading {
        title: format!("{stars} stars   ·   {forks} forks"),
        detail: format!("{issues} open issues + pull requests"),
        ok: true,
        retry_seconds: 0,
    })
}
/// Explicit diagnostic only; normal test runs never contact these services.
pub fn live_check() -> Result<Vec<String>, String> {
    let token = AtomicU64::new(1);
    let mut results = Vec::new();
    let github = fetch(&catalog()[0], &token, 1);
    if !github.ok {
        return Err(format!("GitHub: {} · {}", github.title, github.detail));
    }
    results.push(format!(
        "PASS public GitHub repository over production WinHTTP: {} · {}",
        github.title, github.detail
    ));
    let (status, body) = http("https://github.com", false, &token, 1)?;
    if !(200..400).contains(&status) || !body.is_empty() {
        return Err(format!("Website HEAD: HTTP {status}"));
    }
    results.push(format!(
        "PASS production HTTPS HEAD returns HTTP {status} without reading the website body"
    ));
    token.store(2, Ordering::Relaxed);
    if http("https://github.com", false, &token, 1).is_ok() {
        return Err("Cancelled request reached the network".into());
    }
    results.push("PASS cancelled widget request is rejected before opening WinHTTP".into());
    Ok(results)
}
fn http(url: &str, json: bool, token: &AtomicU64, epoch: u64) -> Result<(u32, Vec<u8>), String> {
    use std::{
        ffi::c_void,
        ptr::{null, null_mut},
    };
    use windows_sys::Win32::Networking::WinHttp::*;
    struct Handle(*mut c_void);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
    fn handle(raw: *mut c_void) -> Result<Handle, String> {
        if raw.is_null() {
            Err("Network request could not start.".into())
        } else {
            Ok(Handle(raw))
        }
    }
    let (host, path) = https(url)?;
    let deadline = Instant::now() + Duration::from_secs(12);
    let check = || -> Result<(), String> {
        if token.load(Ordering::Relaxed) != epoch {
            Err("Cancelled".into())
        } else if Instant::now() > deadline {
            Err("The server took too long to respond.".into())
        } else {
            Ok(())
        }
    };
    macro_rules! call {
        ($e:expr) => {{
            check()?;
            if $e == 0 {
                return Err("Network error. Check your connection or try again later.".into());
            }
            check()?;
        }};
    }
    unsafe {
        check()?;
        let session = handle(WinHttpOpen(
            wide(format!("Luma/{}", env!("CARGO_PKG_VERSION"))).as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        call!(WinHttpSetTimeouts(session.0, 2000, 2500, 2500, 2500));
        let connection = handle(WinHttpConnect(session.0, wide(&host).as_ptr(), 443, 0))?;
        let request = handle(WinHttpOpenRequest(
            connection.0,
            wide(if json { "GET" } else { "HEAD" }).as_ptr(),
            wide(path).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let redirects = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        call!(WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            (&redirects as *const u32).cast(),
            4
        ));
        let disable = WINHTTP_DISABLE_COOKIES;
        call!(WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_DISABLE_FEATURE,
            (&disable as *const u32).cast(),
            4
        ));
        let auth = WINHTTP_AUTOLOGON_SECURITY_LEVEL_HIGH;
        call!(WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_AUTOLOGON_POLICY,
            (&auth as *const u32).cast(),
            4
        ));
        let headers = wide(if json {
            "Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n"
        } else {
            "Accept: */*\r\n"
        });
        call!(WinHttpSendRequest(
            request.0,
            headers.as_ptr(),
            (headers.len() - 1) as u32,
            null(),
            0,
            0,
            0
        ));
        call!(WinHttpReceiveResponse(request.0, null_mut()));
        let mut status = 0u32;
        let mut size = 4u32;
        call!(WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut status as *mut u32).cast(),
            &mut size,
            null_mut()
        ));
        let mut data = Vec::new();
        if json && status == 200 {
            loop {
                let mut buffer = [0u8; 8192];
                let mut read = 0;
                call!(WinHttpReadData(
                    request.0,
                    buffer.as_mut_ptr().cast(),
                    buffer.len() as u32,
                    &mut read
                ));
                if read == 0 {
                    break;
                }
                if data.len() + read as usize > 262_144 {
                    return Err("Repository response is too large.".into());
                }
                data.extend_from_slice(&buffer[..read as usize]);
            }
        }
        Ok((status, data))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Control {
    Tab(bool),
    Catalog(usize),
    Select(usize),
    Toggle(usize),
    Move(usize, i32),
    Remove(usize),
    Configure,
    Import,
    Create,
    Share,
    Field,
    Install,
    Cancel,
    Refresh,
    Link(usize),
    Native(usize),
    Next(i32),
    Manage,
    EditLayout,
    Element(usize),
}
pub unsafe fn review(a: &mut App, manifest: Manifest, configure: bool) {
    if a.page != 10 {
        a.transition = None;
        a.queued = None;
        a.navigate(10, 1);
        a.page = 10;
        a.transition = None;
        a.open_anim = None;
        a.widgets.view = View::Installed;
    }
    let target = todo::TextField::new(&manifest.target);
    a.widgets.review = Some(Review {
        manifest,
        target,
        configure,
        focused: false,
    });
    a.widgets.status.clear();
    a.widgets.cancel_request();
    a.closing = None;
    a.draw();
}
pub unsafe fn act(a: &mut App, control: Control) {
    if a.synthetic_input && std::env::var_os("LUMA_TRACE_WIDGETS").is_some() {
        log(&format!(
            "Widget action {control:?}; page={}; review={}",
            a.page,
            a.widgets.editing()
        ));
    }
    if !a.state.pages[10] || (a.page != 10 && a.widgets.library.page(a.page).is_none()) {
        return;
    }
    if a.widgets.review.is_some()
        && !matches!(control, Control::Install | Control::Cancel | Control::Field)
    {
        return;
    }
    match control {
        Control::Manage => {
            a.widgets.view = View::Installed;
            a.navigate(10, -1);
        }
        Control::EditLayout => widget_builder::open(a, true),
        Control::Element(index) => widget_layout::execute(a, index),
        Control::Tab(gallery) => {
            a.widgets.view = if gallery {
                View::Gallery
            } else {
                View::Installed
            };
            a.widgets.scroll = 0;
            a.widgets.status.clear();
            a.widgets.cancel_request();
            if a.page != 10 {
                a.transition = None;
                a.queued = None;
                a.navigate(10, -1);
                a.page = 10;
                a.transition = None;
                a.open_anim = None;
            }
        }
        Control::Catalog(index) => {
            if let Some(m) = catalog().get(index) {
                review(a, m.clone(), false);
            }
        }
        Control::Select(index) => {
            if let Some(w) = a.widgets.library.installed.get(index).filter(|w| w.enabled) {
                let mut library = a.widgets.library.clone();
                library.selected = Some(w.manifest.id.clone());
                if a.widgets.commit(library, &a.store.root) {
                    a.widgets.view = View::Installed;
                    a.widgets.scroll = 0;
                    let target = page_id(&a.widgets.library.installed[index].manifest.id);
                    a.navigate(target, 1);
                }
            }
        }
        Control::Toggle(index) => {
            let mut library = a.widgets.library.clone();
            if let Some(w) = library.installed.get_mut(index) {
                w.enabled = !w.enabled;
                a.widgets.commit(library, &a.store.root);
            }
        }
        Control::Move(index, delta) => {
            let mut library = a.widgets.library.clone();
            library.reorder(index, delta);
            a.widgets.commit(library, &a.store.root);
        }
        Control::Remove(index) => {
            let mut library = a.widgets.library.clone();
            if index < library.installed.len() {
                let removed = library.installed.remove(index);
                if library.selected.as_ref() == Some(&removed.manifest.id) {
                    library.selected = None;
                }
                a.widgets.commit(library, &a.store.root);
                a.widgets.scroll = a
                    .widgets
                    .scroll
                    .min(a.widgets.library.installed.len().saturating_sub(ROWS));
            }
        }
        Control::Configure => {
            if let Some(m) = a.widgets.displayed(a.page).cloned() {
                review(a, m, true);
            }
        }
        Control::Import => dialogs::choose_widget(a),
        Control::Create => widget_builder::open(a, false),
        Control::Share => {
            if let Some(m) = a.widgets.displayed(a.page).cloned() {
                let folder = a.store.root.join("widget-exports");
                let result = std::fs::create_dir_all(&folder).and_then(|_| {
                    std::fs::write(
                        folder.join(format!("{}.luma-widget.json", m.id)),
                        serde_json::to_vec_pretty(&m).unwrap_or_default(),
                    )
                });
                match result {
                    Ok(()) => App::open_path(&folder),
                    Err(e) => a.widgets.status = e.to_string(),
                }
            }
        }
        Control::Field => {
            if let Some(r) = &mut a.widgets.review {
                r.focused = true;
                SetForegroundWindow(a.hwnd);
                SetFocus(a.hwnd);
            }
        }
        Control::Install => install_review(a),
        Control::Cancel => {
            a.widgets.review = None;
            a.widgets.status.clear();
            a.closing = if a.hover { None } else { Some(Instant::now()) };
            a.animate();
        }
        Control::Refresh => {
            if let Some(m) = a.widgets.displayed(a.page) {
                let key = m.key();
                if a.widgets.readings.get(&key).is_none_or(|c| {
                    c.checked.elapsed() >= Duration::from_secs(c.reading.retry_seconds.max(15))
                }) {
                    a.widgets.readings.remove(&key);
                    a.widgets.cancel_request();
                    a.widgets.status.clear();
                } else {
                    a.widgets.status = "Please wait before checking again.".into();
                }
            }
        }
        Control::Link(index) => {
            if let Some(m) = a.widgets.displayed(a.page) {
                let url = match m.kind {
                    Kind::Github => Some(format!("https://github.com/{}", m.target)),
                    Kind::Website => Some(m.target.clone()),
                    Kind::Links => m.links.get(index).map(|l| l.url.clone()),
                    _ => None,
                };
                if let Some(url) = url.filter(|u| https(u).is_ok()) {
                    ShellExecuteW(
                        a.hwnd,
                        wide("open").as_ptr(),
                        wide(url).as_ptr(),
                        null(),
                        null(),
                        SW_SHOWNORMAL,
                    );
                }
            }
        }
        Control::Native(page) => {
            if [0, 1, 4].contains(&page) && a.state.pages[page] {
                a.navigate(page, 1);
            } else {
                a.widgets.status = "Enable this feature in Settings first.".into();
            }
        }
        Control::Next(delta) => {
            let enabled: Vec<_> = a
                .widgets
                .library
                .installed
                .iter()
                .enumerate()
                .filter_map(|(i, w)| w.enabled.then_some(i))
                .collect();
            if !enabled.is_empty() {
                let current = enabled
                    .iter()
                    .position(|i| {
                        Some(&a.widgets.library.installed[*i].manifest.id)
                            == a.widgets.library.selected.as_ref()
                    })
                    .unwrap_or(0);
                let next =
                    enabled[(current as i32 + delta).rem_euclid(enabled.len() as i32) as usize];
                act(a, Control::Select(next));
            }
        }
    }
    services(a);
    a.draw();
}
unsafe fn install_review(a: &mut App) {
    let Some(r) = &a.widgets.review else {
        return;
    };
    let mut manifest = r.manifest.clone();
    if matches!(manifest.kind, Kind::Github | Kind::Website) {
        manifest.target = r.target.text().trim().into();
    }
    let id = manifest.id.clone();
    let mut library = a.widgets.library.clone();
    match library.install(manifest, r.configure) {
        Ok(()) => {
            library.selected = Some(id);
            if a.widgets.commit(library, &a.store.root) {
                a.widgets.review = None;
                a.widgets.view = View::Installed;
                a.widgets.cancel_request();
                a.widgets.readings.clear();
                if let Some(widget) = a
                    .widgets
                    .library
                    .installed
                    .iter()
                    .find(|w| Some(&w.manifest.id) == a.widgets.library.selected.as_ref())
                    .filter(|w| w.enabled)
                {
                    let target = page_id(&widget.manifest.id);
                    a.navigate(target, 1);
                }
            }
        }
        Err(error) => a.widgets.status = error,
    }
}
pub unsafe fn scroll(a: &mut App, delta: i32) {
    if a.widgets.review.is_some() || a.widgets.view == View::Detail {
        return;
    }
    let count = if a.widgets.view == View::Gallery {
        catalog().len()
    } else {
        a.widgets.library.installed.len()
    };
    a.widgets.scroll = if delta < 0 {
        (a.widgets.scroll + 1).min(count.saturating_sub(ROWS))
    } else {
        a.widgets.scroll.saturating_sub(1)
    };
    a.draw();
}
pub unsafe fn character(a: &mut App, code: u16) {
    if let Some(r) = a.widgets.review.as_mut().filter(|r| r.focused) {
        if let Some(ch) = char::from_u32(code as u32).filter(|c| c.is_ascii() && !c.is_control()) {
            r.target.insert(&ch.to_string(), 1024);
            a.widgets.status.clear();
            a.draw();
        }
    }
}
pub unsafe fn key(a: &mut App, key: u16) -> bool {
    if !a.widgets.editing() {
        return false;
    }
    if key == VK_ESCAPE {
        act(a, Control::Cancel);
        return true;
    }
    if key == VK_RETURN {
        act(a, Control::Install);
        return true;
    }
    let r = a.widgets.review.as_mut().unwrap();
    if key == VK_TAB {
        r.focused = true;
        a.draw();
        return true;
    }
    if !r.focused {
        return true;
    }
    let f = &mut r.target;
    let shift = GetKeyState(VK_SHIFT as i32) < 0;
    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
    match key {
        VK_LEFT => f.move_to(f.cursor.saturating_sub(1), shift),
        VK_RIGHT => f.move_to(f.cursor + 1, shift),
        VK_HOME => f.move_to(0, shift),
        VK_END => f.move_to(f.chars.len(), shift),
        VK_BACK => f.erase(true),
        VK_DELETE => f.erase(false),
        0x41 if ctrl => {
            f.anchor = 0;
            f.cursor = f.chars.len();
        }
        0x56 if ctrl => {
            if let Some(v) = todo::read_clipboard(a.hwnd) {
                f.insert(&v, 1024);
            }
        }
        _ => return true,
    }
    a.widgets.status.clear();
    a.draw();
    true
}

unsafe fn button(
    a: &mut App,
    r: &mut Renderer,
    label: &str,
    x: f32,
    y: f32,
    w: f32,
    control: Control,
) {
    ui::button(a, r, label, x, y, w, 23., 0, Action::Widget(control));
}
pub unsafe fn draw(a: &mut App, r: &mut Renderer) {
    if a.widgets.builder.is_some() {
        widget_builder::draw(a, r);
        return;
    }
    if a.widgets.review.is_some() {
        draw_review(a, r);
        return;
    }
    button(a, r, "Installed", 30., 38., 82., Control::Tab(false));
    button(a, r, "Marketplace", 120., 38., 100., Control::Tab(true));
    let tab = if a.widgets.view == View::Gallery {
        (124., 90.)
    } else {
        (38., 66.)
    };
    r.round_rect(tab.0, 64., tab.1, 2., 1., MINT, None);
    if a.widgets.view == View::Detail {
        draw_detail(a, r);
    } else {
        let items: Vec<_> = if a.widgets.view == View::Gallery {
            catalog().into_iter().map(|m| (m, true)).collect()
        } else {
            a.widgets
                .library
                .installed
                .iter()
                .map(|w| (w.manifest.clone(), w.enabled))
                .collect()
        };
        if items.is_empty() {
            r.text(
                "A little space for your favourite tools.",
                38.,
                94.,
                470.,
                17.,
                true,
                WHITE,
            );
            r.text(
                "Browse the Marketplace or import a community widget.",
                38.,
                125.,
                470.,
                11.,
                false,
                DIM,
            );
        }
        for (slot, (index, (m, enabled))) in items
            .iter()
            .enumerate()
            .skip(a.widgets.scroll)
            .take(ROWS)
            .enumerate()
        {
            let y = 77. + slot as f32 * 44.;
            let gallery = a.widgets.view == View::Gallery;
            r.text(
                &m.name,
                38.,
                y,
                if gallery { 360. } else { 205. },
                12.,
                true,
                if *enabled { WHITE } else { DIM },
            );
            r.text(
                if gallery { &m.description } else { &m.author },
                38.,
                y + 18.,
                if gallery { 362. } else { 205. },
                9.,
                false,
                DIM,
            );
            if gallery {
                let installed = a
                    .widgets
                    .library
                    .installed
                    .iter()
                    .any(|w| w.manifest.id == m.id);
                if installed {
                    r.text("Installed", 444., y + 7., 74., 10., false, DIM);
                } else {
                    button(a, r, "Review", 438., y + 2., 76., Control::Catalog(index));
                }
            } else {
                if *enabled {
                    button(a, r, "Open", 249., y + 2., 49., Control::Select(index));
                }
                button(
                    a,
                    r,
                    if *enabled { "On" } else { "Off" },
                    305.,
                    y + 2.,
                    40.,
                    Control::Toggle(index),
                );
                if index > 0 {
                    button(a, r, "↑", 351., y + 2., 28., Control::Move(index, -1));
                }
                if index + 1 < items.len() {
                    button(a, r, "↓", 383., y + 2., 28., Control::Move(index, 1));
                }
                button(a, r, "Remove", 421., y + 2., 93., Control::Remove(index));
            }
            if slot < 2 {
                r.line(38., y + 39., 514., y + 39., 0xff24252a, 1.);
            }
        }
        button(a, r, "Import widget", 35., 217., 116., Control::Import);
        button(a, r, "Create a widget", 159., 217., 124., Control::Create);
        let count = items.len();
        r.text(
            &format!(
                "{}–{} of {count}",
                if count == 0 { 0 } else { a.widgets.scroll + 1 },
                (a.widgets.scroll + ROWS).min(count)
            ),
            386.,
            224.,
            125.,
            9.,
            false,
            DIM,
        );
    }
    r.text(&a.widgets.status, 36., 246., 478., 8.5, false, DIM);
}
unsafe fn draw_review(a: &mut App, r: &mut Renderer) {
    let review = a.widgets.review.as_ref().unwrap();
    let m = review.manifest.clone();
    let configured = review.configure;
    r.text(&m.name, 36., 39., 480., 17., true, WHITE);
    r.text(
        &format!("{} · v{} · author supplied by package", m.author, m.version),
        36.,
        65.,
        480.,
        9.,
        false,
        DIM,
    );
    r.text(&m.description, 36., 84., 480., 10.5, false, WHITE);
    let network = matches!(m.kind, Kind::Github | Kind::Website);
    r.text(
        if network {
            "Repository / HTTPS website — click to edit"
        } else {
            "Access used by this widget"
        },
        36.,
        111.,
        480.,
        9.,
        false,
        MINT,
    );
    if network {
        let review = a.widgets.review.as_ref().unwrap();
        r.round_rect(
            36.,
            130.,
            478.,
            29.,
            9.,
            0xff202126,
            Some(if review.focused { MINT } else { 0xff414248 }),
        );
        let clip = r.save();
        r.clip(44., 132., 462., 25.);
        let value = review.target.text();
        let cursor: String = review.target.chars[..review.target.cursor].iter().collect();
        let width = r.text_width(&cursor, 11., false);
        let offset = (width - 444.).max(0.);
        let range = review.target.range();
        if review.focused && !range.is_empty() {
            let before: String = review.target.chars[..range.start].iter().collect();
            let selected: String = review.target.chars[range].iter().collect();
            let selection_x = r.text_width(&before, 11., false);
            let selection_width = r.text_width(&selected, 11., false);
            r.rect(
                44. + selection_x - offset,
                135.,
                selection_width,
                18.,
                0xff35534c,
            );
        }
        r.text(&value, 44. - offset, 137., 1200., 11., false, WHITE);
        if review.focused {
            r.rect(44. + width - offset, 135., 1., 18., MINT);
        }
        r.restore(clip);
        a.hits.push(Hit {
            x: r.ox + 36.,
            y: 130.,
            w: 478.,
            h: 29.,
            action: Action::Widget(Control::Field),
        });
        r.text(
            if m.kind == Kind::Github {
                "Public data from api.github.com · no account or token"
            } else {
                "HTTPS HEAD only · no cookies, sign-in, or redirect following"
            },
            36.,
            170.,
            478.,
            9.,
            false,
            DIM,
        );
    } else if m.kind == Kind::Links {
        for (index, link) in m.links.iter().enumerate() {
            let host = https(&link.url).map(|(host, _)| host).unwrap_or_default();
            r.text(
                &format!("{} · {}", link.label, host),
                36.,
                130. + index as f32 * 14.,
                478.,
                9.,
                false,
                DIM,
            );
        }
    } else {
        r.text(&m.permission(), 36., 135., 478., 10., false, DIM);
    }
    r.text(
        &format!("Native widget API {} · a dedicated notch page", m.schema),
        36.,
        193.,
        478.,
        9.,
        false,
        DIM,
    );
    button(a, r, "Cancel", 36., 216., 78., Control::Cancel);
    button(
        a,
        r,
        if configured {
            "Save changes"
        } else if a
            .widgets
            .library
            .installed
            .iter()
            .any(|w| w.manifest.id == m.id)
        {
            "Update widget"
        } else {
            "Install widget"
        },
        370.,
        216.,
        144.,
        Control::Install,
    );
    r.text(&a.widgets.status, 36., 246., 478., 8.5, false, RED);
}
unsafe fn draw_detail(a: &mut App, r: &mut Renderer) {
    let Some(m) = a.widgets.selected().cloned() else {
        a.widgets.view = View::Installed;
        return;
    };
    draw_detail_for(a, r, m, false);
}
pub unsafe fn draw_page(a: &mut App, r: &mut Renderer, page: usize) {
    let Some(manifest) = a
        .widgets
        .library
        .page(page)
        .filter(|w| w.enabled)
        .map(|w| w.manifest.clone())
    else {
        return;
    };
    if let Some(layout) = &manifest.layout {
        button(a, r, "Manage widgets", 36., 38., 124., Control::Manage);
        button(a, r, "Edit layout", 314., 38., 98., Control::EditLayout);
        button(a, r, "Export", 428., 38., 80., Control::Share);
        widget_layout::render(a, r, &manifest, layout, 36., 76., 1., None, false);
    } else {
        draw_detail_for(a, r, manifest, true);
    }
    r.text(&a.widgets.status, 36., 246., 478., 8.5, false, DIM);
}
unsafe fn draw_detail_for(a: &mut App, r: &mut Renderer, m: Manifest, standalone: bool) {
    if standalone {
        button(a, r, "Manage widgets", 36., 38., 124., Control::Manage);
        button(a, r, "Layout", 237., 38., 80., Control::EditLayout);
    }
    r.text(&m.name, 38., 78., 380., 15., true, WHITE);
    if !standalone {
        button(a, r, "‹", 442., 75., 28., Control::Next(-1));
        button(a, r, "›", 480., 75., 28., Control::Next(1));
    }
    match m.kind {
        Kind::Github | Kind::Website => {
            let cached = a.widgets.readings.get(&m.key());
            r.text(
                cached
                    .map(|c| c.reading.title.as_str())
                    .unwrap_or(if a.widgets.active.is_some() {
                        "Checking…"
                    } else {
                        "Ready to check"
                    }),
                38.,
                115.,
                474.,
                23.,
                true,
                if cached.is_some_and(|c| !c.reading.ok) {
                    RED
                } else {
                    MINT
                },
            );
            r.text(
                cached
                    .map(|c| c.reading.detail.as_str())
                    .unwrap_or("Network checks run only while this widget is visible."),
                38.,
                151.,
                474.,
                10.,
                false,
                DIM,
            );
            r.text(&m.target, 38., 174., 360., 9., false, DIM);
            if let Some(c) = cached {
                r.text(
                    &format!("{}s ago", c.checked.elapsed().as_secs()),
                    430.,
                    174.,
                    80.,
                    9.,
                    false,
                    DIM,
                );
            }
            button(a, r, "Open website", 36., 212., 114., Control::Link(0));
            button(a, r, "Refresh", 158., 212., 76., Control::Refresh);
        }
        Kind::Music => {
            r.text(
                if a.media.available {
                    &a.media.title
                } else {
                    "Play something in Spotify or your browser"
                },
                38.,
                112.,
                474.,
                16.,
                true,
                WHITE,
            );
            r.text(&a.media.artist, 38., 142., 474., 10., false, DIM);
            if a.state.pages[0] {
                ui::button(
                    a,
                    r,
                    "Previous",
                    36.,
                    174.,
                    94.,
                    27.,
                    0,
                    Action::MediaPrevious,
                );
                ui::button(
                    a,
                    r,
                    if a.media.playing { "Pause" } else { "Play" },
                    140.,
                    174.,
                    90.,
                    27.,
                    0,
                    Action::MediaPlay,
                );
                ui::button(a, r, "Next", 240., 174., 80., 27., 0, Action::MediaNext);
            } else {
                r.text(
                    "Enable Music in Settings to use media controls.",
                    38.,
                    174.,
                    474.,
                    10.,
                    false,
                    DIM,
                );
            }
        }
        Kind::Productivity => {
            let count = a.state.todos.iter().filter(|t| t.done_at.is_none()).count();
            r.text(
                &format!("{count} tasks to go"),
                38.,
                112.,
                230.,
                24.,
                true,
                MINT,
            );
            r.text(
                &format!("{} · {}", a.focus.label(), format_time(a.focus.seconds())),
                38.,
                150.,
                474.,
                12.,
                false,
                WHITE,
            );
            button(a, r, "Tasks", 36., 187., 94., Control::Native(4));
            button(a, r, "Focus timer", 140., 187., 110., Control::Native(1));
        }
        Kind::Custom => {}
        Kind::Links => {
            for (i, link) in m.links.iter().enumerate() {
                button(
                    a,
                    r,
                    &link.label,
                    36.,
                    108. + i as f32 * 27.,
                    478.,
                    Control::Link(i),
                );
            }
        }
    }
    button(a, r, "Configure", 332., 38., 86., Control::Configure);
    button(a, r, "Export", 428., 38., 80., Control::Share);
    if matches!(m.kind, Kind::Music | Kind::Productivity) {
        button(
            a,
            r,
            "Open full page",
            36.,
            219.,
            122.,
            Control::Native(if m.kind == Kind::Music { 0 } else { 4 }),
        );
    }
}

pub unsafe fn ui_check(a: &mut App, results: &mut Vec<String>) -> Result<(), String> {
    let old = std::mem::replace(
        &mut a.widgets,
        Widgets::new(&a.store.root.join("empty-widget-fixture")),
    );
    let page = a.page;
    let state = a.state.clone();
    let hover = a.hover;
    let expanded = a.expanded;
    a.page = 10;
    a.expanded = true;
    a.hover = true;
    a.open_anim = None;
    a.transition = None;
    a.widgets.view = View::Gallery;
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/widgets-marketplace.png"))?;
    assert_eq!(a.hit(516., 89.), Some(Action::Widget(Control::Catalog(0))));
    assert_eq!(a.window_width, WIDTH);
    assert_eq!(a.window_height, HEIGHT);
    act(a, Control::Catalog(0));
    assert!(a.widgets.library.installed.is_empty() && a.widgets.review.is_some());
    a.hover = false;
    a.closing = Some(Instant::now() - Duration::from_secs(1));
    a.animation_tick();
    a.navigate(3, 1);
    assert!(a.expanded && a.page == 10 && a.closing.is_none());
    a.widgets.review.as_mut().unwrap().target = todo::TextField::new("invalid-repository");
    act(a, Control::Install);
    assert!(a.widgets.review.is_some() && !a.widgets.status.is_empty());
    act(a, Control::Cancel);
    assert!(a.widgets.library.installed.is_empty());
    results.push(
        "PASS widget review keeps the notch open, validates targets and cancels without installing"
            .into(),
    );
    a.hover = true;
    a.closing = None;
    act(a, Control::Catalog(0));
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/widgets-install.png"))?;
    act(a, Control::Install);
    a.transition = None;
    a.queued = None;
    a.open_anim = None;
    a.draw();
    assert!(a.widgets.review.is_none() && a.widgets.library.installed.len() == 1);
    a.widgets.readings.insert(
        catalog()[0].key(),
        Cached {
            reading: Reading {
                title: "42 stars   ·   3 forks".into(),
                detail: "2 open issues + pull requests".into(),
                ok: true,
                retry_seconds: 0,
            },
            checked: Instant::now(),
        },
    );
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/widgets-github.png"))?;
    act(a, Control::Refresh);
    assert!(!a.widgets.status.is_empty());
    a.widgets
        .readings
        .get_mut(&catalog()[0].key())
        .unwrap()
        .checked = Instant::now() - Duration::from_secs(16);
    act(a, Control::Refresh);
    assert!(a.widgets.status.is_empty() && !a.widgets.readings.contains_key(&catalog()[0].key()));
    assert!(a.widgets.worker.is_none());
    act(a, Control::Tab(true));
    act(a, Control::Catalog(3));
    act(a, Control::Install);
    act(a, Control::Tab(false));
    act(a, Control::Move(1, -1));
    act(a, Control::Toggle(1));
    let mut update = a.widgets.library.installed[1].manifest.clone();
    update.version = "1.1.0".into();
    review(a, update, false);
    act(a, Control::Install);
    assert!(a.widgets.view == View::Installed && !a.widgets.library.installed[1].enabled);
    let (loaded, error) = Library::load(&a.store.root);
    assert!(error.is_empty());
    assert_eq!(loaded.installed[0].manifest.id, "luma.productivity");
    assert!(!loaded.installed[1].enabled);
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/widgets-installed.png"))?;
    act(a, Control::Select(0));
    act(a, Control::Next(1));
    assert_eq!(
        a.widgets.library.selected.as_deref(),
        Some("luma.productivity")
    );
    results.push("PASS installed widgets persist their order and enabled state; widget navigation skips disabled entries".into());
    act(a, Control::Configure);
    act(a, Control::Install);
    assert_eq!(a.widgets.library.installed.len(), 2);
    act(a, Control::Tab(false));
    let mut imported = parse(include_bytes!(
        "../../widget-examples/my-links.luma-widget.json"
    ))?;
    review(a, imported.clone(), false);
    act(a, Control::Install);
    a.transition = None;
    a.queued = None;
    a.open_anim = None;
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/widgets-community-links.png"))?;
    imported.version = "1.1.0".into();
    review(a, imported, false);
    act(a, Control::Install);
    assert_eq!(a.widgets.library.installed.len(), 3);
    assert_eq!(a.widgets.library.installed[2].manifest.version, "1.1.0");
    a.state.pages[4] = false;
    let widget_page = a.page;
    act(a, Control::Native(4));
    assert_eq!(a.page, widget_page);
    act(a, Control::Tab(false));
    act(a, Control::Remove(2));
    assert_eq!(Library::load(&a.store.root).0.installed.len(), 2);
    results.push("PASS community packages install and update in place; removal persists and native shortcuts respect disabled features".into());
    let (tx, _cmd) = mpsc::sync_channel(1);
    let (out, rx) = mpsc::sync_channel(2);
    let generation = Arc::new(AtomicU64::new(7));
    a.widgets.worker = Some(Worker {
        tx,
        rx,
        generation: generation.clone(),
    });
    a.widgets.active = Some(("current".into(), 7));
    out.send((
        "old-target".into(),
        6,
        Reading {
            title: "stale".into(),
            detail: String::new(),
            ok: true,
            retry_seconds: 0,
        },
    ))
    .unwrap();
    assert!(!a.widgets.poll() && !a.widgets.readings.contains_key("old-target"));
    a.expanded = false;
    services(a);
    assert!(
        a.widgets.worker.is_some()
            && a.widgets.active.is_none()
            && generation.load(Ordering::Relaxed) > 7
    );
    a.state.pages[10] = false;
    services(a);
    assert!(
        a.widgets.worker.is_none()
            && a.widgets.active.is_none()
            && generation.load(Ordering::Relaxed) > 7
    );
    results.push("PASS stale network results are ignored; closing the notch pauses checks and disabling Widgets releases the lazy worker".into());
    a.widgets = old;
    a.widgets.library.save(&a.store.root)?;
    a.state = state;
    a.page = page;
    a.hover = hover;
    a.expanded = expanded;
    a.closing = None;
    a.transition = None;
    a.open_anim = None;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_packages_and_example_use_the_same_api() {
        for m in catalog() {
            m.validate().unwrap();
            assert_eq!(parse(&serde_json::to_vec(&m).unwrap()).unwrap(), m);
        }
        parse(include_bytes!(
            "../../widget-examples/my-links.luma-widget.json"
        ))
        .unwrap();
    }
    #[test]
    fn rejects_active_content_and_invalid_metadata() {
        let valid = serde_json::to_value(&catalog()[0]).unwrap();
        for (field, value) in [
            ("schema", serde_json::json!(2)),
            ("script", serde_json::json!("run.exe")),
            ("id", serde_json::json!("../escape")),
            ("kind", serde_json::json!("javascript")),
            ("version", serde_json::json!("latest")),
            ("target", serde_json::json!("foo/../../x")),
        ] {
            let mut bad = valid.clone();
            bad[field] = value;
            assert!(
                parse(&serde_json::to_vec(&bad).unwrap()).is_err(),
                "{field}"
            );
        }
        assert!(parse(&vec![b' '; MAX_PACKAGE + 1]).is_err());
    }
    #[test]
    fn https_targets_reject_shell_paths_credentials_and_header_injection() {
        for url in [
            "file:///c:/a",
            "javascript:alert(1)",
            "http://example.com",
            "https://user:pass@example.com",
            "https://example.com:443",
            "https://127.0.0.1/",
            "https://[::1]",
            "https://localhost/",
            "https://a.local/",
            "https://example.com\r\nHost: x",
            "https://example.com\\@evil.com",
            "https://example.com/#x",
            "https://example.com/\"browser-switch",
            "https://example.com/<invalid>",
        ] {
            assert!(https(url).is_err(), "{url}");
        }
        assert_eq!(
            https("https://EXAMPLE.com?ok=1").unwrap(),
            ("example.com".into(), "/?ok=1".into())
        );
    }
    #[test]
    fn install_updates_keep_order_and_disabled_state_and_prevent_downgrades() {
        let mut library = Library::default();
        for m in catalog() {
            library.install(m, false).unwrap();
        }
        library.installed[0].enabled = false;
        let id = library.installed[0].manifest.id.clone();
        let mut update = library.installed[0].manifest.clone();
        assert!(library.install(update.clone(), false).is_err());
        update.version = "2.0.0".into();
        library.install(update.clone(), false).unwrap();
        assert_eq!(library.installed[0].manifest.version, "2.0.0");
        assert!(!library.installed[0].enabled);
        update.version = "1.0.0".into();
        assert!(library.install(update, false).is_err());
        library.reorder(0, 1);
        assert_eq!(library.installed[1].manifest.id, id);
        library.reorder(0, -1);
        library.reorder(99, 1);
    }
    #[test]
    fn widget_page_identity_is_stable_across_reorder_update_and_legacy_load() {
        let mut library = Library::default();
        for m in catalog() {
            library.install(m, false).unwrap();
        }
        let ids = library.page_ids();
        assert_eq!(ids.len(), 4);
        assert!(ids.iter().all(|id| *id >= PAGE_COUNT));
        library.reorder(0, 3);
        assert_eq!(library.page_ids(), vec![ids[3], ids[1], ids[2], ids[0]]);
        let mut update = library.installed[3].manifest.clone();
        update.version = "2.0.0".into();
        library.install(update, false).unwrap();
        assert_eq!(library.page_ids()[3], ids[0]);
        library.installed[3].enabled = false;
        assert!(!library.page_ids().contains(&ids[0]));
        let restored: Library =
            serde_json::from_slice(&serde_json::to_vec(&library).unwrap()).unwrap();
        assert_eq!(restored.page_ids(), library.page_ids());
    }
    #[test]
    fn custom_example_uses_schema_two_and_rejects_unknown_layout_fields() {
        let m = parse(include_bytes!(
            "../../widget-examples/daily-space.luma-widget.json"
        ))
        .unwrap();
        assert_eq!(m.kind, Kind::Custom);
        assert_eq!(m.schema, 2);
        let mut json = serde_json::to_value(&m).unwrap();
        json["layout"]["javascript"] = serde_json::json!("run()");
        assert!(parse(&serde_json::to_vec(&json).unwrap()).is_err());
    }
    #[test]
    fn github_data_is_bounded_plain_numbers_and_labels_issue_count_truthfully() {
        let reading=github_reading(br#"{"stargazers_count":42,"forks_count":3,"open_issues_count":2,"html_url":"javascript:bad"}"#).unwrap();
        assert_eq!(reading.title, "42 stars   ·   3 forks");
        assert!(reading.detail.contains("pull requests"));
        assert!(github_reading(b"{}").is_none());
    }
}
