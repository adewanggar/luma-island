//! Daily overview and its city/agenda editors share the notch surface.
use crate::*;
use chrono::{Datelike, NaiveDate, NaiveTime};

pub const WIDTH: f32 = 560.0;
pub const HEIGHT: f32 = 272.0;
pub struct Editor {
    pub fields: [todo::TextField; 2],
    pub field: usize,
    pub error: String,
    pub blink: Instant,
    surrogate: Option<u16>,
}
pub struct Overview {
    pub weather: weather::Snapshot,
    pub worker: Option<weather::Worker>,
    pub query: Option<Editor>,
    pub results: Vec<weather::Location>,
    pub search_status: String,
    pub searching: bool,
    pub search_selection: usize,
    pub calendar: agenda::Calendar,
    pub month: NaiveDate,
    pub day: NaiveDate,
    pub editor: Option<Editor>,
    pub scroll: usize,
    pub status: String,
    today: NaiveDate,
    items_cache: std::cell::RefCell<Option<(NaiveDate, u64, Vec<Item>)>>,
}
impl Overview {
    pub fn new(root: &std::path::Path) -> Self {
        let today = Local::now().date_naive();
        Self {
            weather: weather::load(root),
            worker: None,
            query: None,
            results: Vec::new(),
            search_status: String::new(),
            searching: false,
            search_selection: 0,
            calendar: agenda::Calendar::load(root),
            month: today.with_day(1).unwrap(),
            day: today,
            editor: None,
            scroll: 0,
            status: String::new(),
            today,
            items_cache: std::cell::RefCell::new(None),
        }
    }
    pub fn editing(&self) -> bool {
        self.query.is_some() || self.editor.is_some()
    }
    pub fn roll_day(&mut self, today: NaiveDate) -> bool {
        if today == self.today || self.editing() {
            return false;
        }
        if self.day == self.today {
            self.day = today;
            self.month = today.with_day(1).unwrap();
            self.scroll = 0;
        }
        self.today = today;
        self.invalidate();
        true
    }
    pub fn items(&self, state: &State) -> Vec<Item> {
        use std::hash::{Hash, Hasher};
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        for todo in &state.todos {
            todo.title.hash(&mut hash);
            todo.due.hash(&mut hash);
            todo.done_at.hash(&mut hash);
        }
        let fingerprint = hash.finish();
        if let Some((day, f, items)) = &*self.items_cache.borrow() {
            if *day == self.day && *f == fingerprint {
                return items.clone();
            }
        }
        let mut items: Vec<Item> = self
            .calendar
            .events_on(self.day)
            .into_iter()
            .map(|e| Item {
                title: e.title,
                time: if e.all_day {
                    "All day".into()
                } else {
                    e.start.format("%H:%M").to_string()
                },
                detail: e.source,
                uid: Some(e.uid),
                todo: None,
                order: if e.all_day { 0 } else { e.start.timestamp() },
            })
            .collect();
        for (index, task) in state
            .todos
            .iter()
            .enumerate()
            .filter(|(_, t)| t.done_at.is_none())
        {
            let due = task.due;
            if due
                .map(|d| d.date_naive() == self.day)
                .unwrap_or(self.day == Local::now().date_naive())
            {
                items.push(Item {
                    title: task.title.clone(),
                    time: due
                        .map(|d| d.format("%H:%M").to_string())
                        .unwrap_or_else(|| "Anytime".into()),
                    detail: "Task".into(),
                    uid: None,
                    todo: Some(index),
                    order: due.map(|d| d.timestamp()).unwrap_or(1),
                });
            }
        }
        items.sort_by(|a, b| a.order.cmp(&b.order).then(a.title.cmp(&b.title)));
        *self.items_cache.borrow_mut() = Some((self.day, fingerprint, items.clone()));
        items
    }
    pub fn invalidate(&self) {
        *self.items_cache.borrow_mut() = None;
    }
}
#[derive(Clone)]
pub struct Item {
    pub title: String,
    pub time: String,
    pub detail: String,
    pub uid: Option<String>,
    pub todo: Option<usize>,
    order: i64,
}

pub unsafe fn ensure_worker(a: &mut App) {
    if a.overview.worker.is_none()
        && !a.preview
        && (!a.synthetic_input || std::env::var_os("LUMA_TEST_WEATHER").is_some())
        && a.state.pages[8]
    {
        match weather::Worker::start(a.hwnd as isize, a.store.root.clone()) {
            Ok(worker) => a.overview.worker = Some(worker),
            Err(error) => a.overview.search_status = error,
        }
    }
}
pub unsafe fn poll(a: &mut App) {
    let mut events = Vec::new();
    if let Some(worker) = &a.overview.worker {
        while let Ok(event) = worker.rx.try_recv() {
            events.push(event);
        }
    }
    for event in events {
        match event {
            weather::Event::Snapshot(snapshot) => a.overview.weather = snapshot,
            weather::Event::Search {
                query,
                results,
                error,
            } => {
                if a.overview
                    .query
                    .as_ref()
                    .is_some_and(|e| e.fields[0].text().trim() == query.trim())
                {
                    a.overview.results = results.into_iter().take(4).collect();
                    a.overview.search_selection = 0;
                    a.overview.searching = false;
                    a.overview.search_status = error.unwrap_or_else(|| {
                        if a.overview.results.is_empty() {
                            "No matching cities. Try a nearby city.".into()
                        } else {
                            String::new()
                        }
                    });
                }
            }
        }
    }
    a.draw();
}
fn editor() -> Editor {
    Editor {
        fields: [todo::TextField::default(), todo::TextField::default()],
        field: 0,
        error: String::new(),
        blink: Instant::now(),
        surrogate: None,
    }
}
pub unsafe fn city(a: &mut App) {
    a.overview.editor = None;
    let mut e = editor();
    if let Some(location) = &a.overview.weather.location {
        e.fields[0] = todo::TextField::new(&location.name);
        e.fields[0].anchor = 0;
    }
    a.overview.query = Some(e);
    a.overview.results.clear();
    a.overview.search_status = "Type a city, region or country.".into();
    a.overview.searching = false;
    a.closing = None;
    ensure_worker(a);
    SetForegroundWindow(a.hwnd);
    SetFocus(a.hwnd);
    SetTimer(a.hwnd, 3, 500, None);
    a.draw();
}
pub unsafe fn search(a: &mut App) {
    KillTimer(a.hwnd, 6);
    let Some(e) = &a.overview.query else {
        return;
    };
    let value = e.fields[0].text().trim().to_owned();
    if value.chars().count() < 2 {
        a.overview.searching = false;
        a.overview.results.clear();
        a.overview.search_status = "Type at least two characters.".into();
        a.draw();
        return;
    }
    ensure_worker(a);
    a.overview.searching = true;
    a.overview.search_status = "Searching cities…".into();
    if let Some(worker) = &a.overview.worker {
        worker.search(value);
    } else {
        a.overview.searching = false;
        a.overview.search_status = "Weather search is unavailable.".into();
    }
    a.draw();
}
pub unsafe fn choose_city(a: &mut App, index: usize) {
    if let Some(location) = a.overview.results.get(index).cloned() {
        ensure_worker(a);
        if let Some(worker) = &a.overview.worker {
            worker.select(location);
        }
        cancel(a);
    }
}
pub unsafe fn cancel(a: &mut App) {
    if let Some(worker) = &a.overview.worker {
        worker.cancel_search();
    }
    a.overview.query = None;
    a.overview.editor = None;
    a.overview.results.clear();
    a.overview.searching = false;
    KillTimer(a.hwnd, 3);
    KillTimer(a.hwnd, 6);
    a.draw();
    if !a.hover {
        a.closing = Some(Instant::now());
        a.animate();
    }
}
pub unsafe fn add(a: &mut App) {
    a.overview.query = None;
    a.overview.editor = Some(editor());
    a.closing = None;
    SetForegroundWindow(a.hwnd);
    SetFocus(a.hwnd);
    SetTimer(a.hwnd, 3, 500, None);
    a.draw();
}
pub unsafe fn save(a: &mut App) {
    let Some(e) = a.overview.editor.as_mut() else {
        return;
    };
    let title = e.fields[0].text();
    let time = e.fields[1].text();
    let parsed = if time.trim().is_empty() {
        Ok(None)
    } else {
        NaiveTime::parse_from_str(time.trim(), "%H:%M")
            .map(Some)
            .map_err(|_| "Use HH:mm, or leave time empty for all day.".to_string())
    };
    let result = parsed
        .and_then(|time| agenda::Event::from_local(&title, a.overview.day, time))
        .and_then(|event| a.overview.calendar.upsert(event));
    match result {
        Ok(()) => {
            a.overview.invalidate();
            a.overview.status = "Agenda saved".into();
            cancel(a);
        }
        Err(error) => {
            a.overview.editor.as_mut().unwrap().error = error;
            a.draw();
        }
    }
}
pub unsafe fn remove(a: &mut App, index: usize) {
    if let Some(uid) = a
        .overview
        .items(&a.state)
        .get(index)
        .and_then(|e| e.uid.clone())
    {
        match a.overview.calendar.remove(&uid) {
            Ok(_) => a.overview.status = "Agenda item removed".into(),
            Err(e) => a.overview.status = e,
        }
        a.overview.invalidate();
        a.draw();
    }
}
pub unsafe fn focus(a: &mut App, field: usize) {
    let e = if let Some(e) = &mut a.overview.query {
        Some(e)
    } else {
        a.overview.editor.as_mut()
    };
    if let Some(e) = e {
        e.field = field.min(1);
        let f = &mut e.fields[e.field];
        f.anchor = 0;
        f.cursor = f.chars.len();
        e.blink = Instant::now();
    }
    SetForegroundWindow(a.hwnd);
    SetFocus(a.hwnd);
    a.draw();
}
pub unsafe fn character(a: &mut App, code: u16) {
    let city = a.overview.query.is_some();
    let e = if city {
        a.overview.query.as_mut()
    } else {
        a.overview.editor.as_mut()
    };
    let Some(e) = e else {
        return;
    };
    let ch = if (0xd800..=0xdbff).contains(&code) {
        e.surrogate = Some(code);
        return;
    } else if (0xdc00..=0xdfff).contains(&code) {
        e.surrogate.take().and_then(|high| {
            char::from_u32(0x10000 + (((high - 0xd800) as u32) << 10) + (code - 0xdc00) as u32)
        })
    } else {
        e.surrogate = None;
        char::from_u32(code as u32)
    };
    if let Some(ch) = ch.filter(|c| !c.is_control()) {
        if !city && e.field == 1 && !(ch.is_ascii_digit() || ch == ':') {
            return;
        }
        e.fields[e.field].insert(
            &ch.to_string(),
            if city {
                80
            } else if e.field == 0 {
                160
            } else {
                5
            },
        );
        e.error.clear();
        e.blink = Instant::now();
        if city {
            a.overview.results.clear();
            a.overview.searching = true;
            if let Some(w) = &a.overview.worker {
                w.cancel_search();
            }
            SetTimer(a.hwnd, 6, 50, None);
        }
        a.draw();
    }
}
pub unsafe fn key(a: &mut App, key: u16) -> bool {
    if !a.overview.editing() {
        return false;
    }
    if key == VK_ESCAPE {
        cancel(a);
        return true;
    }
    if key == VK_RETURN {
        if a.overview.query.is_some() {
            if !a.overview.results.is_empty() {
                choose_city(a, a.overview.search_selection);
            } else {
                search(a);
            }
        } else {
            save(a);
        }
        return true;
    }
    let city = a.overview.query.is_some();
    if city && (key == VK_UP || key == VK_DOWN) {
        a.overview.search_selection = if key == VK_UP {
            a.overview.search_selection.saturating_sub(1)
        } else {
            (a.overview.search_selection + 1).min(a.overview.results.len().saturating_sub(1))
        };
        a.draw();
        return true;
    }
    let e = if city {
        a.overview.query.as_mut().unwrap()
    } else {
        a.overview.editor.as_mut().unwrap()
    };
    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
    let shift = GetKeyState(VK_SHIFT as i32) < 0;
    let f = &mut e.fields[e.field];
    match key {
        VK_TAB => {
            if !city {
                let next = 1 - e.field;
                focus(a, next);
            }
            return true;
        }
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
        0x43 | 0x58 if ctrl => {
            let selected = f.selected();
            if !selected.is_empty() {
                todo::write_clipboard(a.hwnd, &selected);
                if key == 0x58 {
                    f.erase(true);
                }
            }
        }
        0x56 if ctrl => {
            if let Some(text) = todo::read_clipboard(a.hwnd) {
                f.insert(
                    &text,
                    if city {
                        80
                    } else if e.field == 0 {
                        160
                    } else {
                        5
                    },
                );
            }
        }
        _ => return true,
    }
    e.error.clear();
    e.blink = Instant::now();
    if city {
        a.overview.results.clear();
        a.overview.searching = true;
        if let Some(w) = &a.overview.worker {
            w.cancel_search();
        }
        SetTimer(a.hwnd, 6, 50, None);
    }
    a.draw();
    true
}

pub unsafe fn weather_icon(
    r: &Renderer,
    icon: weather::Icon,
    is_day: bool,
    x: f32,
    y: f32,
    size: f32,
    color: u32,
) {
    let s = size / 24.0;
    let line = |ax: f32, ay: f32, bx: f32, by: f32| {
        r.line(
            x + ax * s,
            y + ay * s,
            x + bx * s,
            y + by * s,
            color,
            1.3 * s.max(0.7),
        )
    };
    if matches!(icon, weather::Icon::Clear | weather::Icon::PartlyCloudy) {
        if is_day {
            r.ring(
                x + 10.0 * s,
                y + 10.0 * s,
                4.0 * s,
                1.0,
                color,
                1.4 * s,
                false,
            );
            for i in 0..8 {
                let t = i as f32 * std::f32::consts::TAU / 8.0;
                line(
                    10.0 + t.cos() * 6.2,
                    10.0 + t.sin() * 6.2,
                    10.0 + t.cos() * 8.4,
                    10.0 + t.sin() * 8.4,
                );
            }
        } else {
            r.ellipse(x + 4.0 * s, y + 3.0 * s, 12.0 * s, 12.0 * s, color);
            r.ellipse(x + 8.0 * s, y + 0.5 * s, 12.0 * s, 12.0 * s, 0xff000000);
        }
    }
    if icon == weather::Icon::Clear {
        return;
    }
    if icon == weather::Icon::Unknown {
        r.ring(
            x + 12.0 * s,
            y + 12.0 * s,
            7.0 * s,
            1.0,
            color,
            1.2 * s,
            false,
        );
        line(12.0, 8.0, 12.0, 13.0);
        line(12.0, 16.0, 12.0, 16.5);
        return;
    }
    r.ring(
        x + 7.0 * s,
        y + 13.0 * s,
        4.0 * s,
        0.65,
        color,
        1.3 * s,
        false,
    );
    r.ring(
        x + 12.0 * s,
        y + 10.0 * s,
        5.0 * s,
        0.8,
        color,
        1.3 * s,
        false,
    );
    r.ring(
        x + 18.0 * s,
        y + 13.0 * s,
        4.0 * s,
        0.65,
        color,
        1.3 * s,
        false,
    );
    line(5.0, 17.0, 20.0, 17.0);
    match icon {
        weather::Icon::Rain | weather::Icon::Drizzle => {
            for dx in [8.0, 14.0, 19.0] {
                line(dx, 20.0, dx - 1.5, 23.0);
            }
        }
        weather::Icon::Snow => {
            for dx in [8.0, 17.0] {
                line(dx - 1.5, 21.0, dx + 1.5, 21.0);
                line(dx, 19.5, dx, 22.5);
            }
        }
        weather::Icon::Thunderstorm => {
            line(12.0, 18.0, 10.0, 21.0);
            line(10.0, 21.0, 14.0, 21.0);
            line(14.0, 21.0, 12.0, 24.0);
        }
        weather::Icon::Fog => {
            line(4.0, 20.0, 20.0, 20.0);
            line(6.0, 23.0, 18.0, 23.0);
        }
        _ => {}
    }
}
unsafe fn field(
    a: &mut App,
    r: &mut Renderer,
    index: usize,
    x: f32,
    y: f32,
    w: f32,
    placeholder: &str,
    city: bool,
) {
    let editor = if city {
        a.overview.query.as_ref().unwrap()
    } else {
        a.overview.editor.as_ref().unwrap()
    };
    let f = &editor.fields[index];
    let focused = editor.field == index;
    r.round_rect(
        x,
        y,
        w,
        30.0,
        9.0,
        0xff1c2633,
        if focused { Some(MINT) } else { None },
    );
    let caret = r.text_width(&f.chars[..f.cursor].iter().collect::<String>(), 12.0, false);
    let scroll = (caret - (w - 24.0)).max(0.0);
    let clip = r.save();
    r.clip(r.ox + x + 8.0, y + 2.0, w - 16.0, 26.0);
    let range = f.range();
    if focused && !range.is_empty() {
        let left = r.text_width(
            &f.chars[..range.start].iter().collect::<String>(),
            12.0,
            false,
        );
        let right = r.text_width(
            &f.chars[..range.end].iter().collect::<String>(),
            12.0,
            false,
        );
        r.rect(
            x + 8.0 + left - scroll,
            y + 5.0,
            right - left,
            20.0,
            0xff315f57,
        );
    }
    let text = f.text();
    r.text(
        if text.is_empty() { placeholder } else { &text },
        x + 8.0 - scroll,
        y + 5.0,
        10000.0,
        12.0,
        false,
        if text.is_empty() { DIM } else { WHITE },
    );
    if focused && (a.preview || editor.blink.elapsed().as_millis() % 1000 < 500) {
        r.rect(x + 8.0 + caret - scroll, y + 6.0, 1.0, 18.0, MINT);
    }
    r.restore(clip);
    a.hits.push(Hit {
        x: r.ox + x,
        y,
        w,
        h: 30.0,
        action: Action::OverviewField(index),
    });
}
pub unsafe fn draw(a: &mut App, r: &mut Renderer) {
    if a.overview.query.is_some() {
        r.text(
            "Choose your weather city",
            36.0,
            37.0,
            470.0,
            14.0,
            true,
            WHITE,
        );
        field(
            a,
            r,
            0,
            36.0,
            64.0,
            488.0,
            "Search city, region or country",
            true,
        );
        r.text(
            &a.overview.search_status,
            36.0,
            100.0,
            470.0,
            9.0,
            false,
            DIM,
        );
        let results = a.overview.results.clone();
        for (i, location) in results.iter().take(4).enumerate() {
            let y = 121.0 + i as f32 * 27.0;
            if a.overview.search_selection == i {
                r.round_rect(36.0, y - 2.0, 488.0, 26.0, 6.0, 0xff192923, None);
            }
            r.text(&location.name, 44.0, y, 190.0, 12.0, true, WHITE);
            r.text(
                &if location.admin1.is_empty() {
                    location.country.clone()
                } else if location.country.is_empty() {
                    location.admin1.clone()
                } else {
                    format!("{} · {}", location.admin1, location.country)
                },
                239.0,
                y + 1.0,
                275.0,
                10.0,
                false,
                DIM,
            );
            r.line(44.0, y + 23.0, 518.0, y + 23.0, 0xff1c2026, 1.0);
            a.hits.push(Hit {
                x: r.ox + 36.0,
                y: y - 2.0,
                w: 488.0,
                h: 27.0,
                action: Action::WeatherChoose(i),
            });
        }
        ui::button(
            a,
            r,
            "Cancel",
            432.0,
            236.0,
            88.0,
            25.0,
            0,
            Action::OverviewCancel,
        );
        r.text(weather::ATTRIBUTION, 36.0, 241.0, 380.0, 8.5, false, DIM);
        return;
    }
    if a.overview.editor.is_some() {
        r.text("Add to your agenda", 36.0, 37.0, 470.0, 15.0, true, WHITE);
        r.text(
            &a.overview.day.format("%A, %d %B %Y").to_string(),
            36.0,
            62.0,
            470.0,
            10.0,
            false,
            DIM,
        );
        field(a, r, 0, 36.0, 87.0, 488.0, "Event title", false);
        r.text(
            "Time · leave empty for an all-day event",
            36.0,
            131.0,
            470.0,
            10.0,
            false,
            DIM,
        );
        field(a, r, 1, 36.0, 153.0, 160.0, "HH:mm", false);
        r.text(
            &a.overview.editor.as_ref().unwrap().error,
            36.0,
            192.0,
            470.0,
            10.0,
            false,
            RED,
        );
        ui::button(
            a,
            r,
            "Cancel",
            338.0,
            224.0,
            86.0,
            26.0,
            0,
            Action::OverviewCancel,
        );
        ui::button(
            a,
            r,
            "Save",
            436.0,
            224.0,
            88.0,
            26.0,
            0xff245c4b,
            Action::AgendaSave,
        );
        return;
    }
    let snapshot = a.overview.weather.clone();
    if let Some(location) = &snapshot.location {
        ui::button(
            a,
            r,
            &location.name,
            31.0,
            32.0,
            177.0,
            24.0,
            0,
            Action::WeatherCity,
        );
        ui::button(
            a,
            r,
            "↻",
            209.0,
            32.0,
            24.0,
            24.0,
            0,
            Action::WeatherRefresh,
        );
        if let Some(f) = &snapshot.forecast {
            weather_icon(
                r,
                f.icon(),
                f.is_day,
                40.0,
                61.0,
                32.0,
                if f.stale() { DIM } else { MINT },
            );
            r.text(
                &format!("{:.0}°", f.temperature_c),
                84.0,
                51.0,
                140.0,
                30.0,
                true,
                WHITE,
            );
            r.text(
                weather::description(f.weather_code),
                87.0,
                91.0,
                143.0,
                9.0,
                false,
                DIM,
            );
            let rain_label = if f.stale() {
                "Rain (cached)"
            } else {
                "Rain today"
            };
            let rain = f
                .rain_probability
                .map(|v| format!("{rain_label} {v:.0}%"))
                .unwrap_or_else(|| format!("{rain_label} —"));
            r.text(&rain, 36.0, 108.0, 190.0, 10.0, false, BLUE);
        } else {
            r.text(
                if snapshot.loading {
                    "Loading weather…"
                } else {
                    "Weather unavailable"
                },
                36.0,
                65.0,
                192.0,
                12.0,
                false,
                DIM,
            );
        }
    } else {
        ui::button(
            a,
            r,
            "Choose a city",
            36.0,
            45.0,
            174.0,
            28.0,
            0xff24252a,
            Action::WeatherCity,
        );
        r.text(
            "Search for your weather location.",
            36.0,
            83.0,
            196.0,
            10.0,
            false,
            DIM,
        );
    }
    let month = a.overview.month;
    let day = a.overview.day;
    let grid = agenda::month_grid(month.year(), month.month());
    r.text(
        &month.format("%B %Y").to_string(),
        36.0,
        130.0,
        140.0,
        11.0,
        true,
        WHITE,
    );
    ui::button(
        a,
        r,
        "‹",
        174.0,
        125.0,
        24.0,
        24.0,
        0,
        Action::CalendarMonth(-1),
    );
    ui::button(
        a,
        r,
        "›",
        201.0,
        125.0,
        24.0,
        24.0,
        0,
        Action::CalendarMonth(1),
    );
    let pitch = if grid.iter().skip(35).any(Option::is_some) {
        13.0
    } else {
        15.5
    };
    for (i, name) in ["M", "T", "W", "T", "F", "S", "S"].iter().enumerate() {
        r.centered_text(name, 48.0 + i as f32 * 26.0, 147.0, 22.0, 9.0, false, DIM);
    }
    for (i, date) in grid.into_iter().enumerate() {
        if let Some(date) = date {
            let x = 48.0 + (i % 7) as f32 * 26.0;
            let y = 161.0 + (i / 7) as f32 * pitch;
            if date == day {
                r.round_rect(x - 10.0, y, 20.0, pitch, 6.0, 0xff254d43, None);
            }
            r.centered_text(
                &date.day().to_string(),
                x,
                y,
                22.0,
                10.0,
                date == Local::now().date_naive(),
                if date == day { MINT } else { WHITE },
            );
            a.hits.push(Hit {
                x: r.ox + x - 12.0,
                y: y - 1.0,
                w: 24.0,
                h: pitch,
                action: Action::CalendarDay(i),
            });
        }
    }
    r.line(239.0, 38.0, 239.0, 231.0, 0xff22252b, 1.0);
    r.text(
        &if day == Local::now().date_naive() {
            day.format("Today, %d %b").to_string()
        } else {
            day.format("%a, %d %b").to_string()
        },
        258.0,
        37.0,
        190.0,
        14.0,
        true,
        WHITE,
    );
    if day != Local::now().date_naive()
        || month.month() != day.month()
        || month.year() != day.year()
    {
        ui::button(
            a,
            r,
            "Today",
            466.0,
            34.0,
            56.0,
            23.0,
            0,
            Action::CalendarToday,
        );
    }
    let items = a.overview.items(&a.state);
    a.overview.scroll = a.overview.scroll.min(items.len().saturating_sub(1));
    if items.is_empty() {
        r.text(
            "No events scheduled",
            258.0,
            76.0,
            260.0,
            12.0,
            false,
            WHITE,
        );
        r.text(
            "Tasks with reminders appear here.",
            258.0,
            104.0,
            264.0,
            10.0,
            false,
            DIM,
        );
    }
    for (row, (i, item)) in items
        .iter()
        .enumerate()
        .skip(a.overview.scroll)
        .take(4)
        .enumerate()
    {
        let y = 65.0 + row as f32 * 36.0;
        r.text(&item.time, 258.0, y + 1.0, 50.0, 9.0, false, MINT);
        r.text(&item.title, 313.0, y, 189.0, 12.0, true, WHITE);
        r.text(&item.detail, 313.0, y + 17.0, 188.0, 8.5, false, DIM);
        if let Some(index) = item.todo {
            a.hits.push(Hit {
                x: r.ox + 254.0,
                y: y - 2.0,
                w: 250.0,
                h: 32.0,
                action: Action::OverviewTask(index),
            });
        }
        if item.uid.is_some() {
            ui::button(
                a,
                r,
                "×",
                502.0,
                y - 1.0,
                22.0,
                24.0,
                0,
                Action::AgendaRemove(i),
            );
        }
    }
    ui::button(
        a,
        r,
        "Add event",
        258.0,
        218.0,
        102.0,
        26.0,
        0xff245c4b,
        Action::AgendaAdd,
    );
    ui::button(
        a,
        r,
        "Import .ics",
        369.0,
        218.0,
        105.0,
        26.0,
        0,
        Action::AgendaImport,
    );
    ui::button(
        a,
        r,
        "Open-Meteo",
        31.0,
        239.0,
        100.0,
        20.0,
        0,
        Action::WeatherAttribution,
    );
    ui::button(
        a,
        r,
        "GeoNames",
        132.0,
        239.0,
        95.0,
        20.0,
        0,
        Action::WeatherCitiesAttribution,
    );
    let status = if !a.overview.status.is_empty() {
        a.overview.status.clone()
    } else if snapshot.offline {
        snapshot.status.clone()
    } else {
        snapshot
            .forecast
            .as_ref()
            .map(|f| {
                format!(
                    "{} {}",
                    if f.stale() { "Cached" } else { "Updated" },
                    chrono::DateTime::from_timestamp(f.fetched_at, 0)
                        .map(|d| d.with_timezone(&Local).format("%d %b %H:%M").to_string())
                        .unwrap_or_default()
                )
            })
            .unwrap_or_else(|| snapshot.status.clone())
    };
    r.text(&status, 258.0, 249.0, 220.0, 8.0, false, DIM);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midnight_advances_today_without_overwriting_a_selected_day_or_draft() {
        let root = std::env::temp_dir().join("luma-overview-read-only-fixture");
        let mut overview = Overview::new(&root);
        let old = NaiveDate::from_ymd_opt(2026, 10, 31).unwrap();
        let next = old.succ_opt().unwrap();
        overview.today = old;
        overview.day = old;
        overview.month = old.with_day(1).unwrap();
        overview.editor = Some(editor());
        assert!(!overview.roll_day(next));
        assert_eq!(overview.day, old);
        overview.editor = None;
        assert!(overview.roll_day(next));
        assert_eq!(overview.day, next);
        assert_eq!(overview.month, next.with_day(1).unwrap());
        overview.day = old;
        assert!(overview.roll_day(next.succ_opt().unwrap()));
        assert_eq!(overview.day, old);
        assert!(!overview.roll_day(next.succ_opt().unwrap()));
    }
}
