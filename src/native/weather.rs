//! City-selected Open-Meteo forecasts. No IP geolocation or background location permission.
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const ATTRIBUTION: &str = "Weather: Open-Meteo · Cities: GeoNames";
pub const ATTRIBUTION_URL: &str = "https://open-meteo.com/";
pub const GEONAMES_URL: &str = "https://www.geonames.org/";
pub const REFRESH_SECONDS: i64 = 15 * 60;
const MAX_BODY: usize = 1_048_576;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Location {
    pub id: u64,
    pub name: String,
    pub admin1: String,
    pub country: String,
    pub country_code: String,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
}
impl Location {
    pub fn label(&self) -> String {
        let mut parts = vec![self.name.clone()];
        for part in [&self.admin1, &self.country] {
            if !part.is_empty() && !parts.iter().any(|p| p.eq_ignore_ascii_case(part)) {
                parts.push(part.clone());
            }
        }
        parts.join(", ")
    }
    pub fn valid(&self) -> bool {
        !self.name.trim().is_empty()
            && self.name.len() <= 300
            && self.admin1.len() <= 300
            && self.country.len() <= 300
            && self.timezone.len() <= 100
            && self.latitude.is_finite()
            && (-90.0..=90.0).contains(&self.latitude)
            && self.longitude.is_finite()
            && (-180.0..=180.0).contains(&self.longitude)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Clear,
    PartlyCloudy,
    Cloudy,
    Fog,
    Drizzle,
    Rain,
    Snow,
    Thunderstorm,
    Unknown,
}
pub fn icon(code: u16) -> Icon {
    match code {
        0 | 1 => Icon::Clear,
        2 => Icon::PartlyCloudy,
        3 => Icon::Cloudy,
        45 | 48 => Icon::Fog,
        51 | 53 | 55 | 56 | 57 => Icon::Drizzle,
        61 | 63 | 65 | 66 | 67 | 80 | 81 | 82 => Icon::Rain,
        71 | 73 | 75 | 77 | 85 | 86 => Icon::Snow,
        95 | 96 | 97 | 99 => Icon::Thunderstorm,
        _ => Icon::Unknown,
    }
}
pub fn description(code: u16) -> &'static str {
    match code {
        0 => "Clear sky",
        1 => "Mainly clear",
        2 => "Partly cloudy",
        3 => "Overcast",
        45 | 48 => "Fog",
        51 => "Light drizzle",
        53 => "Drizzle",
        55 => "Dense drizzle",
        56 | 57 => "Freezing drizzle",
        61 => "Light rain",
        63 => "Rain",
        65 => "Heavy rain",
        66 | 67 => "Freezing rain",
        71 => "Light snow",
        73 => "Snow",
        75 => "Heavy snow",
        77 => "Snow grains",
        80 => "Light showers",
        81 => "Showers",
        82 => "Heavy showers",
        85 | 86 => "Snow showers",
        95 | 97 => "Thunderstorm",
        96 | 99 => "Thunderstorm with hail",
        _ => "Weather unavailable",
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Forecast {
    pub temperature_c: f32,
    pub apparent_c: Option<f32>,
    pub weather_code: u16,
    pub is_day: bool,
    /// Maximum precipitation probability for the selected city's current local day.
    pub rain_probability: Option<f32>,
    pub high_c: Option<f32>,
    pub low_c: Option<f32>,
    pub observed_at: i64,
    pub fetched_at: i64,
    pub timezone: String,
    pub utc_offset_seconds: i32,
}
impl Forecast {
    pub fn icon(&self) -> Icon {
        icon(self.weather_code)
    }
    pub fn stale(&self) -> bool {
        self.stale_at(timestamp())
    }
    pub fn stale_at(&self, now: i64) -> bool {
        now.saturating_sub(self.fetched_at) > REFRESH_SECONDS * 2
            || self.fetched_at > now.saturating_add(300)
            || now.saturating_sub(self.observed_at) > 3 * 3600
            || (now.saturating_add(self.utc_offset_seconds as i64)).div_euclid(86400)
                != (self
                    .fetched_at
                    .saturating_add(self.utc_offset_seconds as i64))
                .div_euclid(86400)
    }
    fn valid(&self) -> bool {
        self.temperature_c.is_finite()
            && (-100.0..=70.0).contains(&self.temperature_c)
            && [self.apparent_c, self.high_c, self.low_c]
                .iter()
                .all(|v| v.is_none_or(|n| n.is_finite() && (-120.0..=90.0).contains(&n)))
            && self
                .rain_probability
                .is_none_or(|p| p.is_finite() && (0.0..=100.0).contains(&p))
            && self.observed_at > 0
            && self.fetched_at > 0
            && self.timezone.len() <= 100
            && (-86400..=86400).contains(&self.utc_offset_seconds)
    }
}
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub location: Option<Location>,
    pub forecast: Option<Forecast>,
    pub status: String,
    pub loading: bool,
    pub offline: bool,
}
#[derive(Clone, Debug)]
pub enum Event {
    Search {
        query: String,
        results: Vec<Location>,
        error: Option<String>,
    },
    Snapshot(Snapshot),
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Cache {
    location: Option<Location>,
    forecast: Option<Forecast>,
}
pub fn load(root: &Path) -> Snapshot {
    let mut cache = std::fs::read(root.join("weather.json"))
        .ok()
        .filter(|data| data.len() <= 131_072)
        .and_then(|data| serde_json::from_slice::<Cache>(&data).ok())
        .unwrap_or_default();
    cache.location = cache.location.filter(Location::valid);
    cache.forecast = cache.forecast.filter(Forecast::valid);
    if cache.location.is_none() {
        cache.forecast = None;
    }
    let status = if cache.location.is_none() {
        "Choose a city"
    } else if cache.forecast.is_none() {
        "Waiting for weather"
    } else if cache.forecast.as_ref().is_some_and(Forecast::stale) {
        "Saved weather · update needed"
    } else {
        "Saved weather"
    };
    Snapshot {
        location: cache.location,
        forecast: cache.forecast,
        status: status.into(),
        loading: false,
        offline: false,
    }
}
fn store(root: &Path, state: &Snapshot) -> Result<(), String> {
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let data = serde_json::to_vec(&Cache {
        location: state.location.clone(),
        forecast: state.forecast.clone(),
    })
    .map_err(|e| e.to_string())?;
    let temporary = root.join("weather.json.tmp");
    std::fs::write(&temporary, data).map_err(|e| e.to_string())?;
    std::fs::rename(&temporary, root.join("weather.json")).map_err(|e| e.to_string())
}
fn timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .min(i64::MAX as u64) as i64
}

enum Command {
    Search(String, u64),
    Select(Location, u64),
    Refresh(u64),
    Enable(bool, u64),
    CancelSearch,
    Stop,
}
pub struct Worker {
    tx: Sender<Command>,
    pub rx: Receiver<Event>,
    generation: Arc<AtomicU64>,
    enabled: AtomicBool,
    join: Option<thread::JoinHandle<()>>,
}
impl Worker {
    pub fn start(hwnd: isize, root: PathBuf) -> Result<Self, String> {
        let (tx, commands) = mpsc::channel();
        let (events, rx) = mpsc::channel();
        let generation = Arc::new(AtomicU64::new(0));
        let current = generation.clone();
        let join = thread::Builder::new()
            .name("Luma weather".into())
            .stack_size(512 * 1024)
            .spawn(move || {
                use windows::Win32::System::Com::*;
                let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
                run(hwnd, &root, commands, events, current);
                if com {
                    unsafe {
                        CoUninitialize();
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            tx,
            rx,
            generation,
            enabled: AtomicBool::new(true),
            join: Some(join),
        })
    }
    fn next(&self) -> u64 {
        self.generation.fetch_add(1, Ordering::Relaxed) + 1
    }
    pub fn search(&self, query: impl Into<String>) {
        let value = clean(&query.into(), 80);
        let _ = self.tx.send(Command::Search(value, self.next()));
    }
    pub fn select(&self, location: Location) {
        let _ = self.tx.send(Command::Select(location, self.next()));
    }
    pub fn refresh(&self) {
        let _ = self.tx.send(Command::Refresh(self.next()));
    }
    pub fn enable(&self, enabled: bool) {
        if self.enabled.swap(enabled, Ordering::Relaxed) == enabled {
            return;
        }
        let _ = self.tx.send(Command::Enable(enabled, self.next()));
    }
    pub fn cancel_search(&self) {
        self.next();
        let _ = self.tx.send(Command::CancelSearch);
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.next();
        let _ = self.tx.send(Command::Stop);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}
fn emit(events: &Sender<Event>, hwnd: isize, event: Event) -> bool {
    if events.send(event).is_err() {
        return false;
    }
    if hwnd != 0 {
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(hwnd as _, 0x8000 + 17, 0, 0);
        }
    }
    true
}
fn next_update(state: &Snapshot) -> Instant {
    if state.forecast.as_ref().is_some_and(Forecast::stale) {
        return Instant::now();
    }
    let remaining = state
        .forecast
        .as_ref()
        .map(|f| REFRESH_SECONDS - timestamp().saturating_sub(f.fetched_at))
        .unwrap_or(0)
        .clamp(0, REFRESH_SECONDS);
    Instant::now() + Duration::from_secs(remaining as u64)
}
fn run(
    hwnd: isize,
    root: &Path,
    commands: Receiver<Command>,
    events: Sender<Event>,
    generation: Arc<AtomicU64>,
) {
    let mut state = load(root);
    let mut enabled = true;
    let mut due = next_update(&state);
    let mut pending: Option<(String, u64, Instant)> = None;
    let mut search_cache: VecDeque<(String, Vec<Location>, Instant)> = VecDeque::new();
    let mut retry_after = Instant::now();
    let mut last_attempt: Option<Instant> = None;
    if !emit(&events, hwnd, Event::Snapshot(state.clone())) {
        return;
    }
    loop {
        let wait = pending
            .as_ref()
            .map(|p| p.2.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|| {
                if enabled && state.location.is_some() {
                    due.saturating_duration_since(Instant::now())
                } else {
                    Duration::from_secs(3600)
                }
            })
            .min(Duration::from_secs(3600));
        match commands.recv_timeout(wait) {
            Ok(Command::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => return,
            Ok(Command::Enable(on, epoch)) => {
                enabled = on;
                pending = None;
                state.loading = false;
                state.status = if on {
                    if state.location.is_none() {
                        "Choose a city"
                    } else {
                        "Weather enabled"
                    }
                } else {
                    "Weather paused"
                }
                .into();
                if on {
                    due = next_update(&state);
                }
                if !emit(&events, hwnd, Event::Snapshot(state.clone())) {
                    return;
                }
                if epoch != generation.load(Ordering::Relaxed) {
                    continue;
                }
            }
            Ok(Command::Search(query, epoch)) => {
                if !enabled || epoch != generation.load(Ordering::Relaxed) {
                    continue;
                }
                state.loading = false;
                if query.chars().count() < 2 {
                    pending = None;
                    if !emit(
                        &events,
                        hwnd,
                        Event::Search {
                            query,
                            results: vec![],
                            error: None,
                        },
                    ) {
                        return;
                    }
                } else {
                    pending = Some((query, epoch, Instant::now() + Duration::from_millis(350)));
                }
            }
            Ok(Command::Select(location, epoch)) => {
                if !location.valid() {
                    continue;
                }
                pending = None;
                state = Snapshot {
                    location: Some(location),
                    status: if enabled {
                        "Loading weather…"
                    } else {
                        "Weather paused"
                    }
                    .into(),
                    loading: enabled,
                    ..Default::default()
                };
                if store(root, &state).is_err() {
                    state.status = "Loading weather · location could not be saved".into();
                }
                due = Instant::now();
                last_attempt = None;
                if !emit(&events, hwnd, Event::Snapshot(state.clone())) {
                    return;
                }
                if epoch != generation.load(Ordering::Relaxed) {
                    continue;
                }
            }
            Ok(Command::Refresh(epoch)) => {
                if !enabled || epoch != generation.load(Ordering::Relaxed) {
                    continue;
                }
                pending = None;
                if last_attempt.is_none_or(|at| at.elapsed() >= Duration::from_secs(60)) {
                    due = Instant::now();
                }
            }
            Ok(Command::CancelSearch) => {
                pending = None;
                state.loading = false;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if !enabled {
            continue;
        }
        if pending.as_ref().is_some_and(|p| Instant::now() >= p.2) {
            let (query, epoch, _) = pending.take().unwrap();
            if epoch != generation.load(Ordering::Relaxed) {
                continue;
            }
            let cached = search_cache
                .iter()
                .find(|(q, _, at)| {
                    q.eq_ignore_ascii_case(&query) && at.elapsed() < Duration::from_secs(300)
                })
                .map(|(_, v, _)| v.clone());
            let result = if let Some(results) = cached {
                Ok(results)
            } else if Instant::now() < retry_after {
                Err(Failure::Busy(60))
            } else {
                http(&search_url(&query), &generation, epoch)
                    .and_then(|body| parse_locations(&body))
            };
            if epoch != generation.load(Ordering::Relaxed) {
                continue;
            }
            let (results, error) = match result {
                Ok(results) => {
                    search_cache.retain(|(q, _, _)| !q.eq_ignore_ascii_case(&query));
                    search_cache.push_back((query.clone(), results.clone(), Instant::now()));
                    while search_cache.len() > 8 {
                        search_cache.pop_front();
                    }
                    (results, None)
                }
                Err(Failure::Cancelled) => continue,
                Err(error) => {
                    if let Failure::Busy(seconds) = error {
                        retry_after = Instant::now() + Duration::from_secs(seconds);
                    }
                    (vec![], Some(error.message().into()))
                }
            };
            if !emit(
                &events,
                hwnd,
                Event::Search {
                    query,
                    results,
                    error,
                },
            ) {
                return;
            }
        }
        if pending.is_some() || state.location.is_none() || Instant::now() < due {
            continue;
        }
        if Instant::now() < retry_after {
            due = retry_after;
            continue;
        }
        let epoch = generation.load(Ordering::Relaxed);
        let location = state.location.as_ref().unwrap();
        state.loading = true;
        state.status = "Updating weather…".into();
        if !emit(&events, hwnd, Event::Snapshot(state.clone())) {
            return;
        }
        last_attempt = Some(Instant::now());
        let result = http(&forecast_url(location), &generation, epoch)
            .and_then(|body| parse_forecast(&body, timestamp()));
        if epoch != generation.load(Ordering::Relaxed) {
            state.loading = false;
            due = Instant::now() + Duration::from_secs(1);
            continue;
        }
        state.loading = false;
        match result {
            Ok(forecast) => {
                state.forecast = Some(forecast);
                state.status = "Updated just now".into();
                state.offline = false;
                due = Instant::now() + Duration::from_secs(REFRESH_SECONDS as u64);
                if store(root, &state).is_err() {
                    state.status = "Weather updated · could not save cache".into();
                }
            }
            Err(Failure::Cancelled) => {
                due = Instant::now() + Duration::from_secs(1);
                continue;
            }
            Err(error) => {
                state.offline = true;
                state.status = if state.forecast.is_some() {
                    format!("Saved weather · {}", error.message())
                } else {
                    error.message().into()
                };
                let wait = if let Failure::Busy(seconds) = error {
                    retry_after = Instant::now() + Duration::from_secs(seconds);
                    seconds.max(300)
                } else {
                    300
                };
                due = Instant::now() + Duration::from_secs(wait);
            }
        }
        if !emit(&events, hwnd, Event::Snapshot(state.clone())) {
            return;
        }
    }
}

#[derive(Debug, PartialEq)]
enum Failure {
    Network,
    Timeout,
    InvalidResponse,
    Busy(u64),
    Cancelled,
}
impl Failure {
    fn message(&self) -> &'static str {
        match self {
            Self::Network => "Cannot reach weather service",
            Self::Timeout => "Weather request timed out",
            Self::InvalidResponse => "Weather data unavailable",
            Self::Busy(_) => "Weather service busy · try later",
            Self::Cancelled => "Weather request cancelled",
        }
    }
}
fn clean(value: &str, limit: usize) -> String {
    value
        .chars()
        .filter(|c| !c.is_control())
        .take(limit)
        .collect::<String>()
        .trim()
        .to_owned()
}
fn search_url(query: &str) -> String {
    format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=6&language=en&format=json",
        urlencoding::encode(query)
    )
}
fn forecast_url(location: &Location) -> String {
    format!("https://api.open-meteo.com/v1/forecast?latitude={:.5}&longitude={:.5}&current=temperature_2m,apparent_temperature,is_day,weather_code&daily=temperature_2m_max,temperature_2m_min,precipitation_probability_max&timezone=auto&timeformat=unixtime&forecast_days=1",location.latitude,location.longitude)
}

fn http(url: &str, generation: &AtomicU64, epoch: u64) -> Result<String, Failure> {
    use std::{
        ffi::c_void,
        ptr::{null, null_mut},
    };
    use windows_sys::Win32::{Foundation::GetLastError, Networking::WinHttp::*};
    struct Handle(*mut c_void);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
    fn error() -> Failure {
        let code = unsafe { GetLastError() };
        crate::log(&format!("Weather WinHTTP error {code}"));
        if code == 12002 {
            Failure::Timeout
        } else {
            Failure::Network
        }
    }
    fn handle(raw: *mut c_void) -> Result<Handle, Failure> {
        if raw.is_null() {
            Err(error())
        } else {
            Ok(Handle(raw))
        }
    }
    let deadline = Instant::now() + Duration::from_secs(12);
    let check = || {
        if generation.load(Ordering::Relaxed) != epoch {
            Err(Failure::Cancelled)
        } else if Instant::now() > deadline {
            Err(Failure::Timeout)
        } else {
            Ok(())
        }
    };
    check()?;
    let (host, path) = url
        .strip_prefix("https://")
        .and_then(|v| v.split_once('/'))
        .ok_or(Failure::InvalidResponse)?;
    if !["api.open-meteo.com", "geocoding-api.open-meteo.com"].contains(&host) {
        return Err(Failure::InvalidResponse);
    }
    macro_rules! call {
        ($expression:expr) => {{
            check()?;
            if $expression == 0 {
                return Err(error());
            }
            check()?;
        }};
    }
    unsafe {
        let session = handle(WinHttpOpen(
            crate::wide(format!("Luma/{}", env!("CARGO_PKG_VERSION"))).as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        call!(WinHttpSetTimeouts(session.0, 2500, 3000, 3000, 3000));
        let connection = handle(WinHttpConnect(
            session.0,
            crate::wide(host).as_ptr(),
            443,
            0,
        ))?;
        let request = handle(WinHttpOpenRequest(
            connection.0,
            crate::wide("GET").as_ptr(),
            crate::wide(format!("/{path}")).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let redirect = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        call!(WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            (&redirect as *const u32).cast(),
            4
        ));
        let headers = crate::wide("Accept: application/json\r\n");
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
        if status == 429 || status == 503 {
            let mut buffer = [0u16; 128];
            let mut bytes = 256u32;
            let delay = if WinHttpQueryHeaders(
                request.0,
                WINHTTP_QUERY_CUSTOM,
                crate::wide("Retry-After").as_ptr(),
                buffer.as_mut_ptr().cast(),
                &mut bytes,
                null_mut(),
            ) != 0
            {
                let value = String::from_utf16_lossy(
                    &buffer[..buffer.iter().position(|v| *v == 0).unwrap_or(128)],
                );
                value
                    .trim()
                    .parse::<u64>()
                    .ok()
                    .or_else(|| {
                        chrono::DateTime::parse_from_rfc2822(value.trim())
                            .ok()
                            .map(|d| d.timestamp().saturating_sub(timestamp()).max(1) as u64)
                    })
                    .unwrap_or(60)
            } else {
                60
            };
            return Err(Failure::Busy(delay.clamp(1, 3600)));
        }
        if status != 200 {
            return Err(if status == 400 {
                Failure::InvalidResponse
            } else {
                Failure::Network
            });
        }
        let mut data = Vec::new();
        loop {
            let mut buffer = [0u8; 8192];
            let mut read = 0u32;
            call!(WinHttpReadData(
                request.0,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut read
            ));
            if read == 0 {
                break;
            }
            if data.len() + read as usize > MAX_BODY {
                return Err(Failure::InvalidResponse);
            }
            data.extend_from_slice(&buffer[..read as usize]);
        }
        String::from_utf8(data).map_err(|_| Failure::InvalidResponse)
    }
}
#[derive(Deserialize)]
struct SearchResponse {
    #[serde(default)]
    results: Vec<Location>,
    #[serde(default)]
    error: bool,
}
fn parse_locations(body: &str) -> Result<Vec<Location>, Failure> {
    if body.len() > MAX_BODY {
        return Err(Failure::InvalidResponse);
    }
    let response: SearchResponse =
        serde_json::from_str(body).map_err(|_| Failure::InvalidResponse)?;
    if response.error {
        return Err(Failure::InvalidResponse);
    }
    let mut results = Vec::new();
    for mut location in response.results.into_iter().take(100) {
        if !location.valid() {
            continue;
        }
        location.name = clean(&location.name, 80);
        location.admin1 = clean(&location.admin1, 80);
        location.country = clean(&location.country, 80);
        location.timezone = clean(&location.timezone, 100);
        if location.country.is_empty() {
            location.country = location.country_code.clone();
        }
        if !results.iter().any(|p: &Location| {
            p.id == location.id
                && p.latitude == location.latitude
                && p.longitude == location.longitude
        }) {
            results.push(location);
        }
        if results.len() == 6 {
            break;
        }
    }
    Ok(results)
}
#[derive(Deserialize)]
struct ForecastResponse {
    current: Current,
    #[serde(default)]
    daily: Daily,
    timezone: String,
    utc_offset_seconds: i32,
}
#[derive(Deserialize)]
struct Current {
    temperature_2m: f32,
    #[serde(default)]
    apparent_temperature: Option<f32>,
    weather_code: u16,
    is_day: u8,
    time: i64,
}
#[derive(Default, Deserialize)]
struct Daily {
    #[serde(default)]
    temperature_2m_max: Vec<Option<f32>>,
    #[serde(default)]
    temperature_2m_min: Vec<Option<f32>>,
    #[serde(default)]
    precipitation_probability_max: Vec<Option<f32>>,
}
fn parse_forecast(body: &str, now: i64) -> Result<Forecast, Failure> {
    if body.len() > MAX_BODY {
        return Err(Failure::InvalidResponse);
    }
    let response: ForecastResponse =
        serde_json::from_str(body).map_err(|_| Failure::InvalidResponse)?;
    let forecast = Forecast {
        temperature_c: response.current.temperature_2m,
        apparent_c: response.current.apparent_temperature,
        weather_code: response.current.weather_code,
        is_day: response.current.is_day == 1,
        rain_probability: response
            .daily
            .precipitation_probability_max
            .first()
            .copied()
            .flatten(),
        high_c: response.daily.temperature_2m_max.first().copied().flatten(),
        low_c: response.daily.temperature_2m_min.first().copied().flatten(),
        observed_at: response.current.time,
        fetched_at: now,
        timezone: response.timezone,
        utc_offset_seconds: response.utc_offset_seconds,
    };
    if !forecast.valid() || response.current.is_day > 1 {
        Err(Failure::InvalidResponse)
    } else {
        Ok(forecast)
    }
}

pub fn live_check() -> Result<Vec<String>, String> {
    use windows::Win32::System::Com::*;
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
    let result = (|| {
        let generation = AtomicU64::new(1);
        let body =
            http(&search_url("Bandung"), &generation, 1).map_err(|e| e.message().to_owned())?;
        let cities = parse_locations(&body).map_err(|e| e.message().to_owned())?;
        let city = cities
            .iter()
            .find(|c| c.country_code == "ID")
            .ok_or("Bandung city result missing")?;
        let body = http(&forecast_url(city), &generation, 1).map_err(|e| e.message().to_owned())?;
        let forecast = parse_forecast(&body, timestamp()).map_err(|e| e.message().to_owned())?;
        if forecast.rain_probability.is_none() {
            return Err("Daily rain probability missing".into());
        }
        Ok(vec!["PASS live Open-Meteo city search returns disambiguated locations".into(),"PASS live Open-Meteo current conditions and daily precipitation probability parse successfully".into()])
    })();
    if com {
        unsafe {
            CoUninitialize();
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample_location() -> Location {
        Location {
            id: 1650357,
            name: "Bandung".into(),
            admin1: "West Java".into(),
            country: "Indonesia".into(),
            country_code: "ID".into(),
            latitude: -6.92,
            longitude: 107.61,
            timezone: "Asia/Jakarta".into(),
        }
    }
    fn sample_body() -> String {
        serde_json::json!({"timezone":"Asia/Jakarta","utc_offset_seconds":25200,"current":{"temperature_2m":26.5,"apparent_temperature":28.0,"weather_code":61,"is_day":1,"time":1700000000},"daily":{"temperature_2m_max":[30.0],"temperature_2m_min":[21.0],"precipitation_probability_max":[85]}}).to_string()
    }
    #[test]
    fn city_results_are_bounded_distinguishable_and_coordinates_validated() {
        let location = sample_location();
        assert!(location.label().contains("West Java"));
        let mut other = location.clone();
        other.id = 9;
        other.country = "United States".into();
        let body = serde_json::json!({"results":[location.clone(),location,other]}).to_string();
        let results = parse_locations(&body).unwrap();
        assert_eq!(results.len(), 2);
        let mut invalid = sample_location();
        invalid.latitude = 91.0;
        assert!(!invalid.valid());
        assert!(
            parse_locations(r#"{"results":[{"name":"Test","latitude":999}]}"#)
                .unwrap()
                .is_empty()
        );
        assert!(parse_locations("<html>error</html>").is_err());
        assert_eq!(parse_locations("{}").unwrap().len(), 0);
    }
    #[test]
    fn forecast_has_separate_current_and_daily_values_and_rejects_bad_data() {
        let f = parse_forecast(&sample_body(), 1700000005).unwrap();
        assert_eq!(f.temperature_c, 26.5);
        assert_eq!(f.rain_probability, Some(85.0));
        assert_eq!(f.icon(), Icon::Rain);
        assert!(!f.stale_at(1700000600));
        assert!(f.stale_at(1700004000));
        let mut v: serde_json::Value = serde_json::from_str(&sample_body()).unwrap();
        v["current"]["temperature_2m"] = serde_json::json!(999);
        assert!(parse_forecast(&v.to_string(), 1700000005).is_err());
        assert_eq!(icon(97), Icon::Thunderstorm);
        assert_eq!(icon(999), Icon::Unknown);
        assert!(parse_forecast(r#"{"error":true,"reason":"invalid parameter"}"#, 1).is_err());
    }
    #[test]
    fn location_cache_roundtrip_and_new_city_never_keeps_previous_forecast() {
        let root = std::env::temp_dir().join(format!("luma-weather-{}", std::process::id()));
        let state = Snapshot {
            location: Some(sample_location()),
            forecast: Some(parse_forecast(&sample_body(), 1700000005).unwrap()),
            ..Default::default()
        };
        store(&root, &state).unwrap();
        let loaded = load(&root);
        assert_eq!(loaded.location, state.location);
        assert_eq!(loaded.forecast, state.forecast);
        store(
            &root,
            &Snapshot {
                location: Some(sample_location()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(load(&root).forecast.is_none());
        let _ = std::fs::remove_file(root.join("weather.json"));
        let _ = std::fs::remove_dir(root);
    }
    #[test]
    fn query_encoding_and_cancelled_requests_do_not_reach_the_network() {
        assert!(search_url("São Paulo, BR").contains("S%C3%A3o%20Paulo%2C%20BR"));
        assert_eq!(clean("\n  Bandung\t", 80), "Bandung");
        let current = AtomicU64::new(2);
        assert!(matches!(
            http("https://api.open-meteo.com/", &current, 1),
            Err(Failure::Cancelled)
        ));
    }
    #[test]
    fn disabling_is_not_lost_when_search_is_cancelled_and_city_selection_persists() {
        let root = std::env::temp_dir().join(format!("luma-weather-paused-{}", std::process::id()));
        let worker = Worker::start(0, root.clone()).unwrap();
        let _ = worker.rx.recv_timeout(Duration::from_secs(2)).unwrap();
        worker.enable(false);
        worker.cancel_search();
        let Event::Snapshot(paused) = worker.rx.recv_timeout(Duration::from_secs(2)).unwrap()
        else {
            panic!("Missing pause event")
        };
        assert_eq!(paused.status, "Weather paused");
        assert!(!paused.loading);
        worker.select(sample_location());
        let Event::Snapshot(selected) = worker.rx.recv_timeout(Duration::from_secs(2)).unwrap()
        else {
            panic!("Missing city event")
        };
        assert!(!selected.loading && selected.forecast.is_none());
        assert_eq!(load(&root).location, Some(sample_location()));
        worker.search("Bandung");
        assert!(worker.rx.recv_timeout(Duration::from_millis(500)).is_err());
        drop(worker);
        let _ = std::fs::remove_file(root.join("weather.json"));
        let _ = std::fs::remove_dir(root);
    }
}
