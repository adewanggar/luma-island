//! Water preferences are edited on the Water page, inside the notch.
use crate::*;
pub struct Editor {
    pub fields: [todo::TextField; 4],
    pub field: usize,
    pub error: String,
    pub blink: Instant,
    pub reset: bool,
}
impl Editor {
    fn new(state: &State) -> Self {
        Self {
            fields: [
                state.bottle_ml,
                state.goal_ml,
                state.start_hour,
                state.end_hour,
            ]
            .map(|v| todo::TextField::new(&v.to_string())),
            field: 0,
            error: String::new(),
            blink: Instant::now(),
            reset: false,
        }
    }
    fn values(&self) -> Result<[u32; 4], &'static str> {
        let mut values = [0; 4];
        for (i, field) in self.fields.iter().enumerate() {
            values[i] = field
                .text()
                .parse()
                .map_err(|_| "Enter whole numbers in all four fields.")?;
        }
        if !(100..=2000).contains(&values[0]) {
            return Err("Bottle size: 100–2000 ml.");
        }
        if !(500..=6000).contains(&values[1]) {
            return Err("Daily goal: 500–6000 ml.");
        }
        if values[2] >= 24 || values[3] > 24 || values[3] <= values[2] {
            return Err("Hours: 0–24, with end after start.");
        }
        Ok(values)
    }
}
pub unsafe fn open(a: &mut App) {
    if a.settings.is_some() || a.launcher.is_some() {
        return;
    }
    a.water_editor = Some(Editor::new(&a.state));
    a.peek = None;
    a.closing = None;
    a.transition = None;
    a.queued = None;
    focus(a, 0);
    SetTimer(a.hwnd, 3, 500, None);
}
pub unsafe fn focus(a: &mut App, field: usize) {
    if let Some(editor) = &mut a.water_editor {
        editor.field = field.min(3);
        let f = &mut editor.fields[editor.field];
        f.anchor = 0;
        f.cursor = f.chars.len();
        editor.blink = Instant::now();
        editor.reset = false;
    }
    SetForegroundWindow(a.hwnd);
    SetFocus(a.hwnd);
    a.draw();
}
pub unsafe fn close(a: &mut App) {
    a.water_editor = None;
    KillTimer(a.hwnd, 3);
    a.draw();
    if !a.hover {
        a.closing = Some(Instant::now());
        a.animate();
    }
}
pub unsafe fn save(a: &mut App) {
    let Some(editor) = &mut a.water_editor else {
        return;
    };
    match editor.values() {
        Ok([bottle, goal, start, end]) => {
            a.state.bottle_ml = bottle;
            a.state.goal_ml = goal;
            a.state.start_hour = start;
            a.state.end_hour = end;
            a.state.schedule_water();
            a.save();
            close(a);
        }
        Err(error) => {
            editor.error = error.into();
            a.draw();
        }
    }
}
pub unsafe fn reset(a: &mut App) {
    let Some(editor) = &mut a.water_editor else {
        return;
    };
    if editor.reset {
        let today = Local::now().date_naive();
        a.state.water.retain(|entry| entry.at.date_naive() != today);
        editor.reset = false;
        editor.error = "Today's log cleared.".into();
        a.save();
    } else {
        editor.reset = true;
        editor.error = "Clear today's water log? Click Confirm reset.".into();
    }
    a.draw();
}
pub unsafe fn character(a: &mut App, code: u16) {
    if let Some(editor) = &mut a.water_editor {
        if let Some(ch) = char::from_u32(code as u32).filter(char::is_ascii_digit) {
            editor.fields[editor.field].insert(&ch.to_string(), 4);
            editor.error.clear();
            editor.reset = false;
            editor.blink = Instant::now();
            a.draw();
        }
    }
}
pub unsafe fn key(a: &mut App, key: u16) -> bool {
    if a.water_editor.is_none() {
        return false;
    }
    if key == VK_ESCAPE {
        close(a);
        return true;
    }
    if key == VK_RETURN {
        save(a);
        return true;
    }
    let editor = a.water_editor.as_mut().unwrap();
    let shift = GetKeyState(VK_SHIFT as i32) < 0;
    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
    let f = &mut editor.fields[editor.field];
    match key {
        VK_TAB => {
            let next = (editor.field + if shift { 3 } else { 1 }) % 4;
            focus(a, next);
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
        0x56 if ctrl => {
            if let Some(value) = todo::read_clipboard(a.hwnd) {
                if value.trim().chars().all(|c| c.is_ascii_digit()) {
                    f.insert(value.trim(), 4);
                }
            }
        }
        _ => return true,
    }
    editor.error.clear();
    editor.reset = false;
    editor.blink = Instant::now();
    a.draw();
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_water_preferences_without_changing_log() {
        let state = State::default();
        let mut editor = Editor::new(&state);
        assert!(editor.values().is_ok());
        for (values, valid) in [
            ([450, 2500, 8, 18], true),
            ([100, 500, 0, 24], true),
            ([99, 2500, 8, 18], false),
            ([450, 6001, 8, 18], false),
            ([450, 2500, 18, 8], false),
            ([450, 2500, 24, 24], false),
        ] {
            editor.fields = values.map(|v| todo::TextField::new(&v.to_string()));
            assert_eq!(editor.values().is_ok(), valid);
        }
        editor.fields[0] = todo::TextField::new("");
        assert!(editor.values().is_err());
    }
}
