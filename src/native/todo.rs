use crate::*;
use chrono::{NaiveDateTime, NaiveTime, TimeZone};
use windows_sys::Win32::System::{DataExchange::*, Memory::*};

#[derive(Clone, Default)]
pub struct TextField {
    pub chars: Vec<char>,
    pub cursor: usize,
    pub anchor: usize,
}
impl TextField {
    pub fn new(text: &str) -> Self {
        let chars: Vec<char> = text.chars().collect();
        let cursor = chars.len();
        Self {
            chars,
            cursor,
            anchor: cursor,
        }
    }
    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }
    pub fn range(&self) -> std::ops::Range<usize> {
        self.cursor.min(self.anchor)..self.cursor.max(self.anchor)
    }
    pub fn selected(&self) -> String {
        self.chars[self.range()].iter().collect()
    }
    pub fn move_to(&mut self, to: usize, extend: bool) {
        self.cursor = to.min(self.chars.len());
        if !extend {
            self.anchor = self.cursor;
        }
    }
    pub fn insert(&mut self, value: &str, limit: usize) {
        let range = self.range();
        let at = range.start;
        self.chars.drain(range);
        let available = limit.saturating_sub(self.chars.len());
        let add: Vec<char> = value
            .chars()
            .filter(|c| !c.is_control())
            .take(available)
            .collect();
        let n = add.len();
        self.chars.splice(at..at, add);
        self.move_to(at + n, false);
    }
    pub fn erase(&mut self, backwards: bool) {
        let mut range = self.range();
        if range.is_empty() {
            if backwards && self.cursor > 0 {
                range.start -= 1;
            } else if !backwards && self.cursor < self.chars.len() {
                range.end += 1;
            }
        }
        let start = range.start;
        self.chars.drain(range);
        self.move_to(start, false);
    }
}
pub struct InlineEditor {
    pub index: Option<usize>,
    pub fields: [TextField; 2],
    pub field: usize,
    pub error: String,
    pub blink: Instant,
    surrogate: Option<u16>,
}
impl InlineEditor {
    pub fn new(index: Option<usize>, task: Option<&Todo>) -> Self {
        let title = task.map(|t| t.title.clone()).unwrap_or_default();
        let due = task
            .and_then(|t| t.due)
            .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_default();
        Self {
            index,
            fields: [TextField::new(&title), TextField::new(&due)],
            field: 0,
            error: String::new(),
            blink: Instant::now(),
            surrogate: None,
        }
    }
}
pub fn reminder(
    raw: &str,
    now: chrono::DateTime<Local>,
) -> Result<Option<chrono::DateTime<Local>>, &'static str> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(None);
    }
    if let Ok(time) = NaiveTime::parse_from_str(raw, "%H:%M") {
        let due = Local
            .from_local_datetime(&now.date_naive().and_time(time))
            .earliest()
            .ok_or("Invalid local time")?;
        return Ok(Some(if due <= now {
            due + chrono::Duration::days(1)
        } else {
            due
        }));
    }
    if let Ok(time) = NaiveDateTime::parse_from_str(raw, "%Y-%m-%d %H:%M") {
        return Local
            .from_local_datetime(&time)
            .earliest()
            .map(Some)
            .ok_or("Invalid local time");
    }
    Err("Use HH:mm for reminder")
}
pub unsafe fn begin(a: &mut App, index: Option<usize>) {
    if !a.state.pages[4] || a.settings.is_some() {
        return;
    }
    a.todo_editor = Some(InlineEditor::new(
        index,
        index.and_then(|i| a.state.todos.get(i)),
    ));
    a.page = 4;
    a.peek = None;
    a.expanded = true;
    a.lyrics = false;
    a.closing = None;
    a.open_anim = None;
    a.transition = None;
    a.queued = None;
    SetForegroundWindow(a.hwnd);
    SetFocus(a.hwnd);
    SetTimer(a.hwnd, 3, 500, None);
    a.draw();
}
pub unsafe fn cancel(a: &mut App) {
    a.todo_editor = None;
    KillTimer(a.hwnd, 3);
    a.draw();
    if !a.hover {
        a.closing = Some(Instant::now());
        a.animate();
    }
}
pub unsafe fn save(a: &mut App) {
    let Some(editor) = a.todo_editor.as_mut() else {
        return;
    };
    let title = editor.fields[0].text().trim().to_string();
    let due = reminder(&editor.fields[1].text(), Local::now());
    if title.is_empty() {
        editor.error = "Enter a task title".into();
        editor.field = 0;
        a.draw();
        return;
    }
    let due = match due {
        Ok(due) => due,
        Err(error) => {
            editor.error = error.into();
            editor.field = 1;
            a.draw();
            return;
        }
    };
    if let Some(task) = editor.index.and_then(|i| a.state.todos.get_mut(i)) {
        task.title = title;
        task.due = due;
        task.reminded = false;
    } else {
        a.state.todos.push(Todo {
            title,
            due,
            ..Default::default()
        });
    }
    a.save();
    a.todo_editor = None;
    KillTimer(a.hwnd, 3);
    a.draw();
    if !a.hover {
        a.closing = Some(Instant::now());
        a.animate();
    }
}
pub unsafe fn focus(a: &mut App, field: usize, x: f32) {
    let left = (640.0 - a.window_width) / 2.0;
    if let (Some(editor), Some(r)) = (a.todo_editor.as_mut(), a.renderer.as_mut()) {
        editor.field = field.min(1);
        editor.blink = Instant::now();
        let f = &mut editor.fields[editor.field];
        let padding = if field == 0 { 10.0 } else { 29.0 };
        let caret = r.text_width(&f.chars[..f.cursor].iter().collect::<String>(), 12.0, false);
        let scroll = (caret - (175.0 - padding - 12.0)).max(0.0);
        let target = x - left - 202.0 - padding + scroll;
        let mut closest = 0;
        let mut distance = target.abs();
        for i in 1..=f.chars.len() {
            let width = r.text_width(&f.chars[..i].iter().collect::<String>(), 12.0, false);
            if (width - target).abs() < distance {
                closest = i;
                distance = (width - target).abs();
            }
        }
        f.move_to(closest, GetKeyState(VK_SHIFT as i32) < 0);
    }
    SetForegroundWindow(a.hwnd);
    SetFocus(a.hwnd);
    a.draw();
}
pub unsafe fn character(a: &mut App, code: u16) {
    let Some(editor) = a.todo_editor.as_mut().filter(|_| a.page == 4) else {
        return;
    };
    let ch = if (0xd800..=0xdbff).contains(&code) {
        editor.surrogate = Some(code);
        return;
    } else if (0xdc00..=0xdfff).contains(&code) {
        editor.surrogate.take().and_then(|high| {
            char::from_u32(0x10000 + (((high - 0xd800) as u32) << 10) + (code - 0xdc00) as u32)
        })
    } else {
        editor.surrogate = None;
        char::from_u32(code as u32)
    };
    if let Some(ch) = ch.filter(|c| !c.is_control()) {
        if editor.field == 1 && !(ch.is_ascii_digit() || ":- ".contains(ch)) {
            return;
        }
        editor.fields[editor.field]
            .insert(&ch.to_string(), if editor.field == 0 { 160 } else { 16 });
        editor.blink = Instant::now();
        editor.error.clear();
        a.draw();
    }
}
pub unsafe fn key(a: &mut App, key: u16) -> bool {
    if a.page != 4 || a.todo_editor.is_none() {
        return false;
    }
    if key == VK_ESCAPE {
        cancel(a);
        return true;
    }
    if key == VK_RETURN {
        save(a);
        return true;
    }
    let editor = a.todo_editor.as_mut().unwrap();
    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
    let shift = GetKeyState(VK_SHIFT as i32) < 0;
    let field = &mut editor.fields[editor.field];
    match key {
        VK_TAB => {
            editor.field = 1 - editor.field;
            editor.fields[editor.field].anchor = 0;
            editor.fields[editor.field].cursor = editor.fields[editor.field].chars.len();
        }
        VK_LEFT => {
            let pos = if !shift && !field.range().is_empty() {
                field.range().start
            } else {
                field.cursor.saturating_sub(1)
            };
            field.move_to(pos, shift);
        }
        VK_RIGHT => {
            let pos = if !shift && !field.range().is_empty() {
                field.range().end
            } else {
                field.cursor + 1
            };
            field.move_to(pos, shift);
        }
        VK_HOME => field.move_to(0, shift),
        VK_END => field.move_to(field.chars.len(), shift),
        VK_BACK => field.erase(true),
        VK_DELETE => field.erase(false),
        0x41 if ctrl => {
            field.anchor = 0;
            field.cursor = field.chars.len();
        }
        0x43 | 0x58 if ctrl => {
            let selected = field.selected();
            if !selected.is_empty() {
                write_clipboard(a.hwnd, &selected);
                if key == 0x58 {
                    field.erase(true);
                }
            }
        }
        0x56 if ctrl => {
            if let Some(text) = read_clipboard(a.hwnd) {
                let text = if editor.field == 1 {
                    text.chars()
                        .filter(|c| c.is_ascii_digit() || ":- ".contains(*c))
                        .collect()
                } else {
                    text
                };
                field.insert(&text, if editor.field == 0 { 160 } else { 16 });
            }
        }
        _ => return false,
    }
    editor.blink = Instant::now();
    editor.error.clear();
    a.draw();
    true
}
pub(crate) unsafe fn read_clipboard(hwnd: HWND) -> Option<String> {
    if OpenClipboard(hwnd) == 0 {
        return None;
    }
    let handle = GetClipboardData(13);
    let result = if !handle.is_null() {
        let data = GlobalLock(handle).cast::<u16>();
        if data.is_null() {
            None
        } else {
            let count = (GlobalSize(handle) / 2).min(16_384);
            let slice = std::slice::from_raw_parts(data, count);
            let end = slice.iter().position(|x| *x == 0).unwrap_or(count);
            let text = String::from_utf16_lossy(&slice[..end]);
            GlobalUnlock(handle);
            Some(text)
        }
    } else {
        None
    };
    CloseClipboard();
    result
}
pub(crate) unsafe fn write_clipboard(hwnd: HWND, text: &str) {
    let utf = wide(text);
    let memory = GlobalAlloc(GMEM_MOVEABLE, utf.len() * 2);
    if memory.is_null() {
        return;
    }
    let ptr = GlobalLock(memory).cast::<u16>();
    if ptr.is_null() {
        GlobalFree(memory);
        return;
    }
    std::ptr::copy_nonoverlapping(utf.as_ptr(), ptr, utf.len());
    GlobalUnlock(memory);
    if OpenClipboard(hwnd) == 0 {
        GlobalFree(memory);
        return;
    }
    EmptyClipboard();
    if SetClipboardData(13, memory).is_null() {
        GlobalFree(memory);
    }
    CloseClipboard();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_edit_selection_and_limits() {
        let mut f = TextField::new("a🎵c");
        f.move_to(2, false);
        f.erase(true);
        assert_eq!(f.text(), "ac");
        f.anchor = 0;
        f.cursor = 2;
        f.insert("Luma\n🎧", 5);
        assert_eq!(f.text(), "Luma🎧");
        f.insert("extra", 5);
        assert_eq!(f.text(), "Luma🎧");
    }
    #[test]
    fn reminders_are_optional_and_validated() {
        let now = Local.with_ymd_and_hms(2026, 10, 23, 12, 0, 0).unwrap();
        assert!(reminder("", now).unwrap().is_none());
        assert_eq!(
            reminder("11:30", now).unwrap().unwrap().date_naive(),
            now.date_naive() + chrono::Duration::days(1)
        );
        assert!(reminder("25:80", now).is_err());
    }
}
