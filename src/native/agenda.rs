//! Local agenda and bounded iCalendar import. Unsupported calendar constructs are reported.
use chrono::{
    DateTime, Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc,
};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

const MAX_BYTES: usize = 4 * 1024 * 1024;
const MAX_EVENTS: usize = 512;
const MAX_LINE: usize = 16 * 1024;
static IDS: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Moment {
    Date { date: NaiveDate },
    Time { wall: NaiveDateTime, zone: String },
}
impl Moment {
    fn date(&self) -> NaiveDate {
        match self {
            Self::Date { date } => *date,
            Self::Time { wall, .. } => wall.date(),
        }
    }
    fn wall(&self) -> NaiveDateTime {
        match self {
            Self::Date { date } => date.and_hms_opt(0, 0, 0).unwrap(),
            Self::Time { wall, .. } => *wall,
        }
    }
    fn at_date(&self, date: NaiveDate) -> Self {
        match self {
            Self::Date { .. } => Self::Date { date },
            Self::Time { wall, zone } => Self::Time {
                wall: date.and_time(wall.time()),
                zone: zone.clone(),
            },
        }
    }
    pub fn local(&self) -> Option<DateTime<Local>> {
        match self {
            Self::Date { date } => local_boundary(*date),
            Self::Time { wall, zone } if zone.is_empty() => {
                Local.from_local_datetime(wall).earliest()
            }
            Self::Time { wall, zone } => tz(zone)
                .ok()?
                .from_local_datetime(wall)
                .earliest()
                .map(|t| t.with_timezone(&Local)),
        }
    }
    fn key(&self) -> String {
        match self {
            Self::Date { date } => format!("D{date}"),
            _ => self
                .local()
                .map(|t| format!("T{}", t.timestamp()))
                .unwrap_or_else(|| format!("X{}", self.wall())),
        }
    }
    fn date_in_zone(&self, time: DateTime<Local>) -> NaiveDate {
        match self {
            Self::Time { zone, .. } if !zone.is_empty() => tz(zone)
                .map(|z| time.with_timezone(&z).date_naive())
                .unwrap_or(time.date_naive()),
            _ => time.date_naive(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Frequency {
    Daily,
    Weekly,
    Monthly,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recurrence {
    pub frequency: Frequency,
    pub interval: u32,
    pub count: Option<u32>,
    pub until: Option<Moment>,
    pub weekdays: Vec<u8>,
    pub month_days: Vec<i8>,
    pub ordinal_weekday: Option<(i8, u8)>,
    pub week_start: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub uid: String,
    pub title: String,
    pub start: Moment,
    pub end: Moment,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub source_id: String,
    #[serde(default)]
    pub recurrence: Option<Recurrence>,
    #[serde(default)]
    pub excluded: Vec<Moment>,
    #[serde(default)]
    pub additional: Vec<Moment>,
    #[serde(default)]
    pub recurrence_id: Option<Moment>,
    #[serde(default)]
    pub cancelled: bool,
}
impl Event {
    pub fn from_local(
        title: &str,
        date: NaiveDate,
        time: Option<NaiveTime>,
    ) -> Result<Self, String> {
        let title = clean_title(title)?;
        let (start, end) = if let Some(time) = time {
            let start = date.and_time(time);
            (
                Moment::Time {
                    wall: start,
                    zone: String::new(),
                },
                Moment::Time {
                    wall: start + Duration::hours(1),
                    zone: String::new(),
                },
            )
        } else {
            (
                Moment::Date { date },
                Moment::Date {
                    date: date.succ_opt().ok_or("Date is out of range")?,
                },
            )
        };
        let event = Self {
            uid: format!(
                "local-{}-{}",
                Utc::now().timestamp_nanos_opt().unwrap_or_default(),
                IDS.fetch_add(1, Ordering::Relaxed)
            ),
            title,
            start,
            end,
            source: "Luma".into(),
            source_id: "local".into(),
            recurrence: None,
            excluded: vec![],
            additional: vec![],
            recurrence_id: None,
            cancelled: false,
        };
        event.validate()?;
        Ok(event)
    }
    pub fn all_day(&self) -> bool {
        matches!(self.start, Moment::Date { .. })
    }
    fn key(&self) -> String {
        format!(
            "{}|{}",
            self.uid,
            self.recurrence_id
                .as_ref()
                .map(Moment::key)
                .unwrap_or_default()
        )
    }
    fn validate(&self) -> Result<(), String> {
        if self.uid.is_empty() || self.uid.len() > 512 {
            return Err("Event UID is missing or too long".into());
        }
        clean_title(&self.title)?;
        if self.all_day() != matches!(self.end, Moment::Date { .. }) {
            return Err("Start/end use different date types".into());
        }
        for moment in [&self.start, &self.end] {
            if !(1900..=2200).contains(&moment.date().year()) {
                return Err("Supported event years are 1900–2200".into());
            }
            if let Moment::Time { zone, .. } = moment {
                if !zone.is_empty() {
                    tz(zone)?;
                }
            }
            if moment.local().is_none() {
                return Err("Event falls in a nonexistent daylight-saving time".into());
            }
        }
        let seconds =
            self.end.local().unwrap().timestamp() - self.start.local().unwrap().timestamp();
        if seconds < 0 || seconds > 366 * 86400 {
            return Err("Event duration must be between zero and 366 days".into());
        }
        if self.all_day() && self.end.date() <= self.start.date() {
            return Err("All-day end must be after start".into());
        }
        Ok(())
    }
}
#[derive(Clone, Debug)]
pub struct Occurrence {
    pub uid: String,
    pub title: String,
    pub start: DateTime<Local>,
    pub end: DateTime<Local>,
    pub all_day: bool,
    pub source: String,
}
impl Occurrence {
    pub fn time_label(&self, date: NaiveDate) -> String {
        if self.all_day {
            "All day".into()
        } else if self.start.date_naive() < date {
            "Continues".into()
        } else {
            self.start.format("%H:%M").to_string()
        }
    }
}
#[derive(Default, Clone, Debug)]
pub struct ImportReport {
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
    pub skipped: usize,
    pub warnings: Vec<String>,
}
impl ImportReport {
    pub fn summary(&self) -> String {
        format!(
            "{} added · {} updated · {} removed{}",
            self.added,
            self.updated,
            self.removed,
            if self.skipped > 0 {
                format!(" · {} unsupported", self.skipped)
            } else {
                String::new()
            }
        )
    }
}
#[derive(Serialize, Deserialize, Default)]
struct Saved {
    #[serde(default)]
    events: Vec<Event>,
}
pub struct Calendar {
    pub events: Vec<Event>,
    pub warnings: Vec<String>,
    root: PathBuf,
}
impl Calendar {
    pub fn load(root: &Path) -> Self {
        let mut out = Self {
            events: vec![],
            warnings: vec![],
            root: root.to_owned(),
        };
        let path = root.join("agenda.json");
        if !path.exists() {
            return out;
        }
        match bounded_read(&path).and_then(|s| {
            serde_json::from_str::<Saved>(&s).map_err(|e| format!("Could not read agenda: {e}"))
        }) {
            Ok(saved) => {
                for event in saved.events.into_iter().take(MAX_EVENTS) {
                    match event.validate() {
                        Ok(()) => out.events.push(event),
                        Err(e) => out.warnings.push(e),
                    }
                }
            }
            Err(e) => out.warnings.push(e),
        }
        out
    }
    pub fn save(&self) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|e| e.to_string())?;
        let bytes = serde_json::to_vec_pretty(&Saved {
            events: self.events.clone(),
        })
        .map_err(|e| e.to_string())?;
        if bytes.len() > MAX_BYTES {
            return Err("Agenda storage limit reached".into());
        }
        let temp = self.root.join("agenda.json.tmp");
        fs::write(&temp, bytes).map_err(|e| e.to_string())?;
        fs::rename(temp, self.root.join("agenda.json")).map_err(|e| e.to_string())
    }
    pub fn upsert(&mut self, event: Event) -> Result<(), String> {
        event.validate()?;
        let previous = self.events.clone();
        if let Some(existing) = self.events.iter_mut().find(|e| e.key() == event.key()) {
            *existing = event;
        } else {
            if self.events.len() >= MAX_EVENTS {
                return Err("Agenda is limited to 512 events".into());
            }
            self.events.push(event);
        }
        if let Err(e) = self.save() {
            self.events = previous;
            return Err(e);
        }
        Ok(())
    }
    /// Remove the series and its imported exceptions by UID.
    pub fn remove(&mut self, uid: &str) -> Result<bool, String> {
        let previous = self.events.clone();
        self.events.retain(|e| e.uid != uid);
        let changed = previous.len() != self.events.len();
        if changed {
            if let Err(e) = self.save() {
                self.events = previous;
                return Err(e);
            }
        }
        Ok(changed)
    }
    pub fn import_file(&mut self, path: &Path) -> Result<ImportReport, String> {
        let text = bounded_read(path)?;
        let id = path
            .canonicalize()
            .unwrap_or_else(|_| path.to_owned())
            .to_string_lossy()
            .into_owned();
        let label = path.file_name().unwrap_or_default().to_string_lossy();
        self.import_text_with_id(&text, &id, &label)
    }
    pub fn import_text(&mut self, text: &str, source: &str) -> Result<ImportReport, String> {
        self.import_text_with_id(text, source, source)
    }
    fn import_text_with_id(
        &mut self,
        text: &str,
        source_id: &str,
        label: &str,
    ) -> Result<ImportReport, String> {
        let (incoming, mut report) = parse_ics(text, source_id, label)?;
        let previous = self.events.clone();
        let keys: BTreeSet<_> = incoming.iter().map(Event::key).collect();
        self.events
            .retain(|e| e.source_id != source_id || keys.contains(&e.key()));
        report.removed = previous.len() - self.events.len();
        for event in incoming {
            if event.cancelled && event.recurrence_id.is_none() {
                let before = self.events.len();
                self.events.retain(|e| e.uid != event.uid);
                report.removed += before - self.events.len();
                continue;
            }
            if let Some(existing) = self.events.iter_mut().find(|e| e.key() == event.key()) {
                *existing = event;
                report.updated += 1;
            } else if self.events.len() < MAX_EVENTS {
                self.events.push(event);
                report.added += 1;
            } else {
                report.skipped += 1;
                if report.warnings.len() < 16 {
                    report
                        .warnings
                        .push("Agenda event limit reached (512)".into());
                }
            }
        }
        if let Err(e) = self.save() {
            self.events = previous;
            return Err(e);
        }
        self.warnings = report.warnings.clone();
        Ok(report)
    }
    pub fn events_on(&self, date: NaiveDate) -> Vec<Occurrence> {
        let Some(day_start) = local_boundary(date) else {
            return vec![];
        };
        let Some(day_end) = date.succ_opt().and_then(local_boundary) else {
            return vec![];
        };
        let mut out = vec![];
        for event in self
            .events
            .iter()
            .filter(|e| e.recurrence_id.is_none() && !e.cancelled)
        {
            let mut seen = BTreeSet::new();
            let mut starts = vec![event.start.clone()];
            if let Some(rule) = &event.recurrence {
                let base_seconds = event.end.local().unwrap().timestamp()
                    - event.start.local().unwrap().timestamp();
                let lookback = (base_seconds / 86400 + 2).clamp(2, 368);
                let low = event.start.date_in_zone(day_start) - Duration::days(lookback);
                let high = event.start.date_in_zone(day_end) + Duration::days(1);
                let mut candidate = low.max(event.start.date());
                while candidate <= high {
                    if recurrence_matches(rule, &event.start, candidate) {
                        starts.push(event.start.at_date(candidate));
                    }
                    let Some(next) = candidate.succ_opt() else {
                        break;
                    };
                    candidate = next;
                }
            }
            starts.extend(event.additional.iter().cloned());
            for start in starts {
                let key = start.key();
                if !seen.insert(key.clone()) || event.excluded.iter().any(|x| x.key() == key) {
                    continue;
                }
                if self.events.iter().any(|x| {
                    x.uid == event.uid && x.recurrence_id.as_ref().is_some_and(|r| r.key() == key)
                }) {
                    continue;
                }
                if let Some(item) = occurrence(event, &start) {
                    if overlaps(&item, day_start, day_end) {
                        out.push(item);
                    }
                }
            }
        }
        for event in self
            .events
            .iter()
            .filter(|e| e.recurrence_id.is_some() && !e.cancelled)
        {
            if let Some(item) = occurrence(event, &event.start) {
                if overlaps(&item, day_start, day_end) {
                    out.push(item);
                }
            }
        }
        out.sort_by(|a, b| (!a.all_day, a.start, &a.title).cmp(&(!b.all_day, b.start, &b.title)));
        out.truncate(256);
        out
    }
}
fn occurrence(event: &Event, start: &Moment) -> Option<Occurrence> {
    let at = start.local()?;
    let end = if event.all_day() {
        start
            .at_date(
                start.date() + Duration::days((event.end.date() - event.start.date()).num_days()),
            )
            .local()?
    } else {
        at + Duration::seconds(event.end.local()?.timestamp() - event.start.local()?.timestamp())
    };
    Some(Occurrence {
        uid: event.uid.clone(),
        title: event.title.clone(),
        start: at,
        end,
        all_day: event.all_day(),
        source: event.source.clone(),
    })
}
fn overlaps(item: &Occurrence, start: DateTime<Local>, end: DateTime<Local>) -> bool {
    if item.start == item.end {
        item.start >= start && item.start < end
    } else {
        item.start < end && item.end > start
    }
}
fn local_boundary(date: NaiveDate) -> Option<DateTime<Local>> {
    (0..=3).find_map(|h| {
        Local
            .from_local_datetime(&date.and_hms_opt(h, 0, 0)?)
            .earliest()
    })
}
fn clean_title(s: &str) -> Result<String, String> {
    let value = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if value.is_empty() {
        return Err("Enter an agenda title".into());
    }
    if value.chars().count() > 240 {
        return Err("Agenda title is limited to 240 characters".into());
    }
    Ok(value)
}
fn bounded_read(path: &Path) -> Result<String, String> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > MAX_BYTES as u64 {
        return Err("Calendar file exceeds 4 MiB".into());
    }
    fs::read_to_string(path).map_err(|e| format!("Could not read UTF-8 calendar: {e}"))
}
fn tz(value: &str) -> Result<Tz, String> {
    if let Ok(zone) = value.parse::<Tz>() {
        return Ok(zone);
    }
    let mapped = match value {
        "UTC" | "GMT Standard Time (UTC)" => "UTC",
        "SE Asia Standard Time" => "Asia/Jakarta",
        "Singapore Standard Time" => "Asia/Singapore",
        "Tokyo Standard Time" => "Asia/Tokyo",
        "Korea Standard Time" => "Asia/Seoul",
        "China Standard Time" => "Asia/Shanghai",
        "India Standard Time" => "Asia/Kolkata",
        "GMT Standard Time" => "Europe/London",
        "W. Europe Standard Time" => "Europe/Berlin",
        "Romance Standard Time" => "Europe/Paris",
        "Eastern Standard Time" => "America/New_York",
        "Central Standard Time" => "America/Chicago",
        "Mountain Standard Time" => "America/Denver",
        "Pacific Standard Time" => "America/Los_Angeles",
        "AUS Eastern Standard Time" => "Australia/Sydney",
        "E. Australia Standard Time" => "Australia/Brisbane",
        "New Zealand Standard Time" => "Pacific/Auckland",
        _ => {
            return Err(format!(
                "Unsupported calendar timezone: {}",
                value.chars().take(80).collect::<String>()
            ))
        }
    };
    mapped.parse().map_err(|_| "Unknown timezone".into())
}

/// Monday-first fixed six-week grid, with empty cells outside the requested month.
pub fn month_grid(year: i32, month: u32) -> [Option<NaiveDate>; 42] {
    let mut out = [None; 42];
    let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else {
        return out;
    };
    let offset = first.weekday().num_days_from_monday() as usize;
    for day in 1..=31 {
        if let Some(date) = NaiveDate::from_ymd_opt(year, month, day) {
            out[offset + day as usize - 1] = Some(date);
        }
    }
    out
}
pub fn shift_month(date: NaiveDate, delta: i32) -> NaiveDate {
    let absolute =
        (date.year() * 12 + date.month0() as i32 + delta).clamp(1900 * 12, 2200 * 12 + 11);
    let (year, month) = (absolute.div_euclid(12), absolute.rem_euclid(12) as u32 + 1);
    let mut day = date.day();
    loop {
        if let Some(d) = NaiveDate::from_ymd_opt(year, month, day) {
            return d;
        }
        day -= 1;
    }
}

#[derive(Clone)]
struct Property {
    name: String,
    params: BTreeMap<String, String>,
    value: String,
}
fn property(line: &str) -> Result<Property, String> {
    let mut quoted = false;
    let mut split = None;
    for (i, c) in line.char_indices() {
        if c == '"' {
            quoted = !quoted;
        } else if c == ':' && !quoted {
            split = Some(i);
            break;
        }
    }
    let split = split.ok_or("Malformed calendar property")?;
    let mut parts = line[..split].split(';');
    let name = parts.next().unwrap_or("").to_ascii_uppercase();
    let mut params = BTreeMap::new();
    for part in parts {
        let (k, v) = part.split_once('=').ok_or("Malformed calendar parameter")?;
        params.insert(k.to_ascii_uppercase(), v.trim_matches('"').to_owned());
    }
    Ok(Property {
        name,
        params,
        value: line[split + 1..].to_owned(),
    })
}
fn moment(p: &Property) -> Result<Moment, String> {
    if p.params.get("VALUE").is_some_and(|v| v == "DATE") || p.value.len() == 8 {
        if p.params.contains_key("TZID") {
            return Err("TZID on an all-day date is unsupported".into());
        }
        let date =
            NaiveDate::parse_from_str(&p.value, "%Y%m%d").map_err(|_| "Invalid all-day date")?;
        return Ok(Moment::Date { date });
    }
    let utc = p.value.ends_with('Z');
    if utc && p.params.contains_key("TZID") {
        return Err("UTC date cannot also contain TZID".into());
    }
    let value = p.value.trim_end_matches('Z');
    let wall = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S")
        .map_err(|_| "Unsupported date-time format")?;
    let zone = if utc {
        "UTC".into()
    } else {
        p.params.get("TZID").cloned().unwrap_or_default()
    };
    if !zone.is_empty() {
        tz(&zone)?;
    }
    Ok(Moment::Time { wall, zone })
}
fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(v) => out.push(v),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}
fn duration(value: &str) -> Result<Duration, String> {
    let raw = value
        .strip_prefix('P')
        .ok_or("Unsupported calendar duration")?;
    let mut number = String::new();
    let mut seconds = 0_i64;
    let mut time = false;
    for c in raw.chars() {
        if c.is_ascii_digit() {
            number.push(c);
            continue;
        }
        if c == 'T' && number.is_empty() {
            time = true;
            continue;
        }
        let n = number
            .parse::<i64>()
            .map_err(|_| "Invalid calendar duration")?;
        number.clear();
        let factor = match (c, time) {
            ('W', false) => 604800,
            ('D', false) => 86400,
            ('H', true) => 3600,
            ('M', true) => 60,
            ('S', true) => 1,
            _ => return Err("Unsupported calendar duration".into()),
        };
        seconds = seconds
            .checked_add(n.checked_mul(factor).ok_or("Calendar duration overflow")?)
            .ok_or("Calendar duration overflow")?;
    }
    if !number.is_empty() || seconds > 366 * 86400 {
        return Err("Invalid or excessive calendar duration".into());
    }
    Ok(Duration::seconds(seconds))
}
fn event(properties: &[Property], source_id: &str, label: &str) -> Result<Event, String> {
    let get = |name: &str| properties.iter().find(|p| p.name == name);
    let cancelled = get("STATUS").is_some_and(|p| p.value.eq_ignore_ascii_case("CANCELLED"));
    let recurrence_id = get("RECURRENCE-ID").map(moment).transpose()?;
    if get("RECURRENCE-ID").is_some_and(|p| p.params.contains_key("RANGE")) {
        return Err("Recurring RANGE overrides are unsupported".into());
    }
    let start = get("DTSTART")
        .map(moment)
        .transpose()?
        .or_else(|| recurrence_id.clone())
        .ok_or("Event DTSTART is missing")?;
    let end = if let Some(p) = get("DTEND") {
        if get("DURATION").is_some() {
            return Err("Event has both DTEND and DURATION".into());
        }
        moment(p)?
    } else if let Some(p) = get("DURATION") {
        let d = duration(&p.value)?;
        match &start {
            Moment::Date { date } => {
                if d.num_seconds() % 86400 != 0 {
                    return Err("All-day duration must use whole days".into());
                }
                Moment::Date {
                    date: *date + Duration::days(d.num_days()),
                }
            }
            Moment::Time { wall, zone } => Moment::Time {
                wall: *wall + d,
                zone: zone.clone(),
            },
        }
    } else {
        match &start {
            Moment::Date { date } => Moment::Date {
                date: date.succ_opt().ok_or("Date out of range")?,
            },
            _ => start.clone(),
        }
    };
    let mut value = Event {
        uid: get("UID").map(|p| p.value.clone()).unwrap_or_default(),
        title: get("SUMMARY")
            .map(|p| unescape(&p.value))
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Untitled event".into()),
        start,
        end,
        source: label.chars().take(120).collect(),
        source_id: source_id.into(),
        recurrence: None,
        excluded: vec![],
        additional: vec![],
        recurrence_id,
        cancelled,
    };
    if let Some(p) = get("RRULE") {
        value.recurrence = Some(rule(&p.value, &value.start)?);
    }
    if properties.iter().any(|p| p.name == "EXRULE") {
        return Err("EXRULE is unsupported; use EXDATE".into());
    }
    for p in properties
        .iter()
        .filter(|p| p.name == "EXDATE" || p.name == "RDATE")
    {
        if p.params.get("VALUE").is_some_and(|v| v == "PERIOD") {
            return Err("RDATE periods are unsupported".into());
        }
        for part in p.value.split(',') {
            let mut item = p.clone();
            item.value = part.into();
            let m = moment(&item)?;
            if matches!(m, Moment::Date { .. }) != value.all_day() {
                return Err("Recurrence dates use a different date type".into());
            }
            let list = if p.name == "EXDATE" {
                &mut value.excluded
            } else {
                &mut value.additional
            };
            if list.len() >= 512 {
                return Err("Too many recurrence exceptions".into());
            }
            list.push(m);
        }
    }
    value.title = clean_title(&value.title)?;
    value.validate()?;
    Ok(value)
}
pub fn parse_ics(
    text: &str,
    source_id: &str,
    label: &str,
) -> Result<(Vec<Event>, ImportReport), String> {
    if text.len() > MAX_BYTES {
        return Err("Calendar file exceeds 4 MiB".into());
    }
    let mut lines: Vec<String> = vec![];
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim_end_matches('\r');
        if line.starts_with(' ') || line.starts_with('\t') {
            let last = lines.last_mut().ok_or("Invalid folded calendar line")?;
            last.push_str(&line[1..]);
            if last.len() > MAX_LINE {
                return Err("Calendar line exceeds 16 KiB".into());
            }
        } else {
            if line.len() > MAX_LINE {
                return Err("Calendar line exceeds 16 KiB".into());
            }
            lines.push(line.into());
        }
    }
    if !lines
        .iter()
        .any(|l| l.eq_ignore_ascii_case("BEGIN:VCALENDAR"))
        || !lines
            .iter()
            .any(|l| l.eq_ignore_ascii_case("END:VCALENDAR"))
    {
        return Err("Select an iCalendar (.ics) file".into());
    }
    let mut rows = vec![];
    let mut current: Option<Vec<Property>> = None;
    let mut nested = 0;
    let mut report = ImportReport::default();
    for line in lines {
        if line.eq_ignore_ascii_case("BEGIN:VEVENT") {
            if current.is_some() {
                return Err("Nested calendar event".into());
            }
            current = Some(vec![]);
            nested = 0;
            continue;
        }
        if line.eq_ignore_ascii_case("END:VEVENT") {
            let fields = current.take().ok_or("Unexpected event end")?;
            match event(&fields, source_id, label) {
                Ok(e) => rows.push(e),
                Err(e) => {
                    report.skipped += 1;
                    if report.warnings.len() < 16 {
                        report.warnings.push(e);
                    }
                }
            }
            if rows.len() + report.skipped > 2048 {
                return Err("Calendar file contains too many events".into());
            }
            continue;
        }
        if let Some(fields) = &mut current {
            if line.starts_with("BEGIN:") {
                nested += 1;
                continue;
            }
            if line.starts_with("END:") {
                nested = (nested - 1).max(0);
                continue;
            }
            if nested == 0 && !line.is_empty() {
                fields.push(property(&line)?);
            }
        }
    }
    if current.is_some() {
        return Err("Calendar event is incomplete".into());
    }
    Ok((rows, report))
}
fn weekday(value: &str) -> Result<u8, String> {
    match value {
        "MO" => Ok(0),
        "TU" => Ok(1),
        "WE" => Ok(2),
        "TH" => Ok(3),
        "FR" => Ok(4),
        "SA" => Ok(5),
        "SU" => Ok(6),
        _ => Err("Unsupported recurrence weekday".into()),
    }
}
fn rule(text: &str, start: &Moment) -> Result<Recurrence, String> {
    let mut values = BTreeMap::new();
    for item in text.split(';') {
        let (k, v) = item.split_once('=').ok_or("Invalid recurrence rule")?;
        let key = k.to_ascii_uppercase();
        if values.insert(key, v.to_ascii_uppercase()).is_some() {
            return Err("Duplicate recurrence rule part".into());
        }
    }
    for key in values.keys() {
        if ![
            "FREQ",
            "INTERVAL",
            "COUNT",
            "UNTIL",
            "BYDAY",
            "BYMONTHDAY",
            "WKST",
        ]
        .contains(&key.as_str())
        {
            return Err(format!("Unsupported recurrence part: {key}"));
        }
    }
    let frequency = match values.get("FREQ").map(String::as_str) {
        Some("DAILY") => Frequency::Daily,
        Some("WEEKLY") => Frequency::Weekly,
        Some("MONTHLY") => Frequency::Monthly,
        _ => return Err("Only daily, weekly and monthly repeats are supported".into()),
    };
    let interval = values
        .get("INTERVAL")
        .map(|v| v.parse::<u32>())
        .transpose()
        .map_err(|_| "Invalid repeat interval")?
        .unwrap_or(1);
    if interval == 0 || interval > 365 {
        return Err("Repeat interval must be 1–365".into());
    }
    let count = values
        .get("COUNT")
        .map(|v| v.parse::<u32>())
        .transpose()
        .map_err(|_| "Invalid repeat count")?;
    if count.is_some_and(|v| v == 0 || v > 10000) {
        return Err("Repeat count must be 1–10000".into());
    }
    if count.is_some() && values.contains_key("UNTIL") {
        return Err("Repeat rule has both COUNT and UNTIL".into());
    }
    let until = values
        .get("UNTIL")
        .map(|value| {
            let mut params = BTreeMap::new();
            if start_matches_date(start) {
                params.insert("VALUE".into(), "DATE".into());
            }
            moment(&Property {
                name: "UNTIL".into(),
                params,
                value: value.clone(),
            })
        })
        .transpose()?;
    if until
        .as_ref()
        .is_some_and(|u| matches!(u, Moment::Date { .. }) != start_matches_date(start))
    {
        return Err("UNTIL uses a different date type".into());
    }
    let mut weekdays = vec![];
    let mut ordinal_weekday = None;
    if let Some(days) = values.get("BYDAY") {
        for day in days.split(',') {
            if day.len() < 2 {
                return Err("Invalid recurrence weekday".into());
            }
            let (number, name) = day.split_at(day.len() - 2);
            let w = weekday(name)?;
            if number.is_empty() {
                weekdays.push(w);
            } else {
                let ordinal = number
                    .parse::<i8>()
                    .map_err(|_| "Invalid ordinal weekday")?;
                if ordinal == 0
                    || !(-5..=5).contains(&ordinal)
                    || ordinal_weekday.is_some()
                    || !weekdays.is_empty()
                {
                    return Err("Only one ordinal monthly weekday is supported".into());
                }
                ordinal_weekday = Some((ordinal, w));
            }
        }
    }
    weekdays.sort_unstable();
    weekdays.dedup();
    if ordinal_weekday.is_some()
        && (!weekdays.is_empty() || !matches!(frequency, Frequency::Monthly))
    {
        return Err("Ordinal weekday requires a monthly rule".into());
    }
    if matches!(frequency, Frequency::Daily) && (!weekdays.is_empty() || ordinal_weekday.is_some())
    {
        return Err("Daily BYDAY is unsupported; use a weekly rule".into());
    }
    let mut month_days = vec![];
    if let Some(days) = values.get("BYMONTHDAY") {
        for day in days.split(',') {
            let day = day.parse::<i8>().map_err(|_| "Invalid monthly day")?;
            if day == 0 || !(-31..=31).contains(&day) {
                return Err("Invalid monthly day".into());
            }
            month_days.push(day);
        }
    }
    month_days.sort_unstable();
    month_days.dedup();
    if !month_days.is_empty()
        && (!matches!(frequency, Frequency::Monthly)
            || !weekdays.is_empty()
            || ordinal_weekday.is_some())
    {
        return Err("Combined BYMONTHDAY filters are unsupported".into());
    }
    let week_start = values
        .get("WKST")
        .map(|s| weekday(s))
        .transpose()?
        .unwrap_or(0);
    Ok(Recurrence {
        frequency,
        interval,
        count,
        until,
        weekdays,
        month_days,
        ordinal_weekday,
        week_start,
    })
}
fn start_matches_date(value: &Moment) -> bool {
    matches!(value, Moment::Date { .. })
}
fn monthly_dates(rule: &Recurrence, start: NaiveDate, year: i32, month: u32) -> Vec<NaiveDate> {
    let mut days: Vec<_> = (1..=31)
        .filter_map(|d| NaiveDate::from_ymd_opt(year, month, d))
        .collect();
    if let Some((ordinal, w)) = rule.ordinal_weekday {
        days.retain(|d| d.weekday().num_days_from_monday() as u8 == w);
        let index = if ordinal > 0 {
            ordinal as isize - 1
        } else {
            days.len() as isize + ordinal as isize
        };
        return days
            .get(index.max(0) as usize)
            .filter(|_| index >= 0)
            .copied()
            .into_iter()
            .collect();
    }
    let last = days.len() as i8;
    days.retain(|d| {
        if !rule.month_days.is_empty() {
            rule.month_days.iter().any(|v| {
                if *v > 0 {
                    d.day() as i8 == *v
                } else {
                    d.day() as i8 == last + v + 1
                }
            })
        } else if !rule.weekdays.is_empty() {
            rule.weekdays
                .contains(&(d.weekday().num_days_from_monday() as u8))
        } else {
            d.day() == start.day()
        }
    });
    days
}
fn recurrence_matches(rule: &Recurrence, start: &Moment, date: NaiveDate) -> bool {
    let base = start.date();
    if date < base {
        return false;
    }
    let candidate = start.at_date(date);
    if let Some(until) = &rule.until {
        if start_matches_date(start) {
            if date > until.date() {
                return false;
            }
        } else if candidate
            .local()
            .zip(until.local())
            .is_none_or(|(a, b)| a > b)
        {
            return false;
        }
    }
    let ordinal = match rule.frequency {
        Frequency::Daily => {
            let days = (date - base).num_days();
            if days % rule.interval as i64 != 0 {
                return false;
            }
            days / rule.interval as i64 + 1
        }
        Frequency::Weekly => {
            let start_week = base
                - Duration::days(
                    (base.weekday().num_days_from_monday() as i64 - rule.week_start as i64)
                        .rem_euclid(7),
                );
            let weeks = (date - start_week).num_days() / 7;
            if weeks % rule.interval as i64 != 0 {
                return false;
            }
            let mut days = if rule.weekdays.is_empty() {
                vec![base.weekday().num_days_from_monday() as u8]
            } else {
                rule.weekdays.clone()
            };
            days.sort_by_key(|w| (*w as i16 - rule.week_start as i16).rem_euclid(7));
            let wd = date.weekday().num_days_from_monday() as u8;
            let Some(pos) = days.iter().position(|w| *w == wd) else {
                return false;
            };
            let first: Vec<_> = days
                .iter()
                .filter(|w| {
                    start_week + Duration::days((**w as i64 - rule.week_start as i64).rem_euclid(7))
                        >= base
                })
                .collect();
            if weeks == 0 {
                first
                    .iter()
                    .position(|w| **w == wd)
                    .map(|i| i as i64 + 1)
                    .unwrap_or(0)
            } else {
                first.len() as i64
                    + (weeks / rule.interval as i64 - 1) * days.len() as i64
                    + pos as i64
                    + 1
            }
        }
        Frequency::Monthly => {
            let months =
                (date.year() - base.year()) * 12 + date.month0() as i32 - base.month0() as i32;
            if months < 0 || months % rule.interval as i32 != 0 {
                return false;
            }
            let dates = monthly_dates(rule, base, date.year(), date.month());
            if !dates.contains(&date) {
                return false;
            }
            if rule.count.is_none() {
                1
            } else {
                let mut count = 0_i64;
                for period in (0..=months).step_by(rule.interval as usize) {
                    let absolute = base.year() * 12 + base.month0() as i32 + period;
                    for d in monthly_dates(
                        rule,
                        base,
                        absolute.div_euclid(12),
                        absolute.rem_euclid(12) as u32 + 1,
                    ) {
                        if d >= base && d <= date {
                            count += 1;
                        }
                    }
                    if count > rule.count.unwrap() as i64 {
                        return false;
                    }
                }
                count
            }
        }
    };
    ordinal > 0 && rule.count.is_none_or(|limit| ordinal <= limit as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(body: &str) -> Event {
        let text=format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:fixture\r\n{body}\r\nEND:VEVENT\r\nEND:VCALENDAR");
        let (events, report) = parse_ics(&text, "fixture", "Fixture").unwrap();
        assert!(report.warnings.is_empty(), "{:?}", report.warnings);
        events.into_iter().next().unwrap()
    }
    fn d(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }
    #[test]
    fn calendar_grid_and_month_end_clamping() {
        let grid = month_grid(2026, 10);
        assert_eq!(grid[3], Some(d(2026, 10, 1)));
        assert_eq!(grid.iter().flatten().count(), 31);
        assert_eq!(shift_month(d(2024, 1, 31), 1), d(2024, 2, 29));
        assert_eq!(shift_month(d(2026, 1, 31), -1), d(2025, 12, 31));
    }
    #[test]
    fn folded_unicode_text_and_exclusive_all_day_end() {
        let e=parse("DTSTART;VALUE=DATE:20261024\r\nDTEND;VALUE=DATE:20261026\r\nSUMMARY:Planning\\, café\r\n  bersama tim");
        assert_eq!(e.title, "Planning, café bersama tim");
        let c = Calendar {
            events: vec![e],
            warnings: vec![],
            root: PathBuf::new(),
        };
        assert_eq!(c.events_on(d(2026, 10, 24)).len(), 1);
        assert_eq!(c.events_on(d(2026, 10, 25)).len(), 1);
        assert!(c.events_on(d(2026, 10, 26)).is_empty());
    }
    #[test]
    fn weekly_count_exdate_and_dst_keep_wall_time() {
        let e=parse("DTSTART;TZID=America/New_York:20260301T090000\r\nDTEND;TZID=America/New_York:20260301T100000\r\nSUMMARY:Weekly\r\nRRULE:FREQ=WEEKLY;BYDAY=SU;COUNT=3\r\nEXDATE;TZID=America/New_York:20260308T090000");
        let rule = e.recurrence.as_ref().unwrap();
        assert!(recurrence_matches(rule, &e.start, d(2026, 3, 15)));
        assert!(!recurrence_matches(rule, &e.start, d(2026, 3, 22)));
        let before = e.start.local().unwrap().with_timezone(&Utc);
        let after = e
            .start
            .at_date(d(2026, 3, 8))
            .local()
            .unwrap()
            .with_timezone(&Utc);
        assert_eq!(before.format("%H:%M").to_string(), "14:00");
        assert_eq!(after.format("%H:%M").to_string(), "13:00");
        assert_eq!(e.excluded[0].key(), e.start.at_date(d(2026, 3, 8)).key());
    }
    #[test]
    fn monthly_invalid_dates_do_not_consume_count_and_ordinal_days_work() {
        let e =
            parse("DTSTART;VALUE=DATE:20260131\r\nSUMMARY:Month end\r\nRRULE:FREQ=MONTHLY;COUNT=3");
        let r = e.recurrence.as_ref().unwrap();
        assert!(recurrence_matches(r, &e.start, d(2026, 3, 31)));
        assert!(recurrence_matches(r, &e.start, d(2026, 5, 31)));
        assert!(!recurrence_matches(r, &e.start, d(2026, 7, 31)));
        let e = parse(
            "DTSTART;VALUE=DATE:20261012\r\nSUMMARY:Second Monday\r\nRRULE:FREQ=MONTHLY;BYDAY=2MO",
        );
        assert!(recurrence_matches(
            e.recurrence.as_ref().unwrap(),
            &e.start,
            d(2026, 11, 9)
        ));
    }
    #[test]
    fn unsupported_rules_and_unknown_zones_are_visible_warnings() {
        let text="BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:x\nDTSTART;TZID=Unknown/Somewhere:20261024T090000\nSUMMARY:Bad zone\nEND:VEVENT\nBEGIN:VEVENT\nUID:y\nDTSTART;VALUE=DATE:20261024\nRRULE:FREQ=YEARLY\nSUMMARY:Yearly\nEND:VEVENT\nEND:VCALENDAR";
        let (events, report) = parse_ics(text, "fixture", "Fixture").unwrap();
        assert!(events.is_empty());
        assert_eq!(report.skipped, 2);
        assert_eq!(report.warnings.len(), 2);
        assert!(parse_ics("BEGIN:VCALENDAR\nBEGIN:VEVENT", "x", "x").is_err());
    }
    #[test]
    fn local_add_persist_reimport_dedup_and_snapshot_removal() {
        let root = std::env::temp_dir().join(format!(
            "luma-agenda-test-{}",
            Utc::now().timestamp_nanos_opt().unwrap()
        ));
        let mut c = Calendar::load(&root);
        c.upsert(Event::from_local("Local event", d(2026, 10, 24), None).unwrap())
            .unwrap();
        let text="BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:imported\nDTSTART;VALUE=DATE:20261024\nSUMMARY:First\nEND:VEVENT\nEND:VCALENDAR";
        assert_eq!(c.import_text(text, "fixture").unwrap().added, 1);
        assert_eq!(
            c.import_text(&text.replace("First", "Updated"), "fixture")
                .unwrap()
                .updated,
            1
        );
        assert_eq!(Calendar::load(&root).events.len(), 2);
        assert_eq!(c.events_on(d(2026, 10, 24)).len(), 2);
        assert_eq!(
            c.import_text("BEGIN:VCALENDAR\nEND:VCALENDAR", "fixture")
                .unwrap()
                .removed,
            1
        );
        assert_eq!(c.events.len(), 1);
        fs::remove_dir_all(&root).unwrap();
    }
}
