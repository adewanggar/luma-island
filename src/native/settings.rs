use crate::*;
const CLASS: &str = "Luma.Native.Settings";
const RETENTION: [u32; 5] = [1, 24, 168, 720, 0];
struct Fonts(HFONT, HFONT);
unsafe fn font(size: i32, scale: f32, bold: bool) -> HFONT {
    CreateFontW(
        -(size as f32 * scale) as i32,
        0,
        0,
        0,
        if bold { 700 } else { 400 },
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        wide("Segoe UI").as_ptr(),
    )
}
unsafe fn control(
    a: &App,
    hwnd: HWND,
    class: &str,
    text: &str,
    id: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    style: u32,
    font: HFONT,
) -> HWND {
    let s = a.scale;
    let y = if y >= 244 { y + 32 } else { y };
    let child = CreateWindowExW(
        0,
        wide(class).as_ptr(),
        wide(text).as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        (x as f32 * s) as i32,
        (y as f32 * s) as i32,
        (w as f32 * s) as i32,
        (h as f32 * s) as i32,
        hwnd,
        id as _,
        GetModuleHandleW(null()),
        null(),
    );
    SendMessageW(child, WM_SETFONT, font as usize, 1);
    child
}
unsafe fn check(a: &App, hwnd: HWND, text: &str, id: usize, y: i32, on: bool, f: HFONT) {
    let h = control(
        a,
        hwnd,
        "BUTTON",
        text,
        id,
        24,
        y,
        506,
        24,
        WS_TABSTOP | BS_AUTOCHECKBOX as u32,
        f,
    );
    SendMessageW(h, BM_SETCHECK, usize::from(on), 0);
}
pub unsafe fn open(a: &mut App) {
    if !a.dialog.is_null() {
        let mut class = [0u16; 64];
        let len = GetClassNameW(a.dialog, class.as_mut_ptr(), 64);
        if String::from_utf16_lossy(&class[..len.max(0) as usize]) == CLASS {
            ShowWindow(a.dialog, SW_RESTORE);
            SetForegroundWindow(a.dialog);
        } else {
            PostMessageW(a.dialog, WM_CLOSE, 0, 0);
            PostMessageW(a.hwnd, WM_SETTINGS, 0, 0);
        }
        return;
    }
    let instance = GetModuleHandleW(null());
    let class = wide(CLASS);
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(proc),
        hInstance: instance,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        lpszClassName: class.as_ptr(),
        ..std::mem::zeroed()
    };
    RegisterClassExW(&wc);
    let s = a.scale;
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: (560.0 * s) as i32,
        bottom: (606.0 * s) as i32,
    };
    AdjustWindowRectEx(
        &mut rect,
        WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
        0,
        WS_EX_APPWINDOW,
    );
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    let hwnd = CreateWindowExW(
        WS_EX_APPWINDOW,
        class.as_ptr(),
        wide("Luma Settings").as_ptr(),
        WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
        (GetSystemMetrics(SM_CXSCREEN) - width) / 2,
        (GetSystemMetrics(SM_CYSCREEN) - height) / 2,
        width,
        height,
        null_mut(),
        null_mut(),
        instance,
        null(),
    );
    if hwnd.is_null() {
        return;
    }
    let fonts = Box::new(Fonts(font(15, s, false), font(25, s, true)));
    let f = fonts.0;
    let heading = fonts.1;
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(fonts) as isize);
    a.dialog = hwnd;
    a.closing = None;
    a.eyes.update(false, Instant::now());
    let dark = 1i32;
    DwmSetWindowAttribute(hwnd, 20, (&dark as *const i32).cast(), 4);
    let icon = LoadImageW(instance, 1usize as _, IMAGE_ICON, 32, 32, LR_DEFAULTCOLOR);
    SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, icon as isize);
    // The shared executable icon is retained by the settings window until destruction.
    SetPropW(hwnd, wide("Luma.SettingsIcon").as_ptr(), icon);
    control(
        a,
        hwnd,
        "STATIC",
        "Luma Settings",
        0,
        24,
        20,
        500,
        36,
        0,
        heading,
    );
    control(
        a,
        hwnd,
        "STATIC",
        &format!(
            "Launcher: {} · also available from the tray",
            a.launcher_shortcut
        ),
        0,
        25,
        62,
        510,
        24,
        0,
        f,
    );
    control(a, hwnd, "STATIC", "GENERAL", 0, 24, 106, 500, 24, 0, f);
    check(
        a,
        hwnd,
        "Start Luma when Windows starts",
        301,
        136,
        startup(),
        f,
    );
    check(
        a,
        hwnd,
        "Show the occasional animated eyes",
        302,
        167,
        a.state.mascot,
        f,
    );
    check(a, hwnd, "Use a minimal notch", 303, 198, a.state.minimal, f);
    control(
        a,
        hwnd,
        "STATIC",
        "NOTIFICATIONS",
        0,
        24,
        244,
        500,
        24,
        0,
        f,
    );
    check(
        a,
        hwnd,
        "Network connection changes",
        304,
        274,
        a.state.network_notifications,
        f,
    );
    check(
        a,
        hwnd,
        "USB and drive connections",
        305,
        305,
        a.state.device_notifications,
        f,
    );
    check(
        a,
        hwnd,
        "Water reminders",
        306,
        336,
        a.state.water_reminders,
        f,
    );
    control(a, hwnd, "STATIC", "CLIPBOARD", 0, 24, 382, 500, 24, 0, f);
    check(
        a,
        hwnd,
        "Keep clipboard history",
        307,
        412,
        a.clipboard.index.enabled,
        f,
    );
    control(
        a,
        hwnd,
        "STATIC",
        "Automatically clear after",
        0,
        26,
        452,
        225,
        24,
        0,
        f,
    );
    check(
        a,
        hwnd,
        "Context-aware clipboard, microphone, downloads and games",
        312,
        229,
        a.state.context_aware,
        f,
    );
    let combo = control(
        a,
        hwnd,
        "COMBOBOX",
        "",
        308,
        260,
        447,
        270,
        200,
        WS_TABSTOP | CBS_DROPDOWNLIST as u32 | WS_VSCROLL,
        f,
    );
    for label in ["1 hour", "1 day", "7 days", "30 days", "Never"] {
        SendMessageW(combo, CB_ADDSTRING, 0, wide(label).as_ptr() as isize);
    }
    let index = RETENTION
        .iter()
        .position(|x| *x == a.clipboard.index.retention_hours)
        .unwrap_or(2);
    SendMessageW(combo, CB_SETCURSEL, index, 0);
    control(
        a,
        hwnd,
        "STATIC",
        "Pinned items are kept.",
        0,
        26,
        483,
        500,
        24,
        0,
        f,
    );
    control(a, hwnd, "STATIC", "", 309, 24, 532, 280, 24, 0, f);
    control(
        a,
        hwnd,
        "BUTTON",
        "Close",
        310,
        330,
        526,
        92,
        32,
        WS_TABSTOP | BS_PUSHBUTTON as u32,
        f,
    );
    control(
        a,
        hwnd,
        "BUTTON",
        "Save",
        311,
        434,
        526,
        96,
        32,
        WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
        f,
    );
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
    SetFocus(GetDlgItem(hwnd, 301));
}
#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: HWND,
        attribute: u32,
        value: *const std::ffi::c_void,
        size: u32,
    ) -> i32;
}
unsafe fn checked(hwnd: HWND, id: i32) -> bool {
    SendMessageW(GetDlgItem(hwnd, id), BM_GETCHECK, 0, 0) == 1
}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_ERASEBKGND {
        let mut rect: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut rect);
        SetDCBrushColor(w as HDC, 0x00181818);
        FillRect(w as HDC, &rect, GetStockObject(DC_BRUSH) as HBRUSH);
        return 1;
    }
    if matches!(
        msg,
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX
    ) {
        let dc = w as HDC;
        SetTextColor(dc, 0x00eeeeee);
        SetBkColor(dc, 0x00181818);
        SetDCBrushColor(dc, 0x00181818);
        return GetStockObject(DC_BRUSH) as isize;
    }
    if msg == WM_NCDESTROY {
        let p = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Fonts;
        if !p.is_null() {
            let f = Box::from_raw(p);
            DeleteObject(f.0);
            DeleteObject(f.1);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        }
        let icon = RemovePropW(hwnd, wide("Luma.SettingsIcon").as_ptr());
        if !icon.is_null() {
            DestroyIcon(icon);
        }
    }
    if msg == WM_COMMAND {
        let id = w & 0xffff;
        if id == 310 || id == 2 {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
            return 0;
        }
        if id == 311 || id == 1 {
            APP.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else {
                    return;
                };
                let Some(a) = guard.as_mut() else {
                    return;
                };
                let start = checked(hwnd, 301);
                if start != startup() {
                    set_startup(start);
                }
                if start != startup() {
                    SetWindowTextW(
                        GetDlgItem(hwnd, 309),
                        wide("Could not update Windows startup.").as_ptr(),
                    );
                    return;
                }
                let mut state = a.state.clone();
                state.context_aware = checked(hwnd, 312);
                state.mascot = checked(hwnd, 302);
                state.minimal = checked(hwnd, 303);
                state.network_notifications = checked(hwnd, 304);
                state.device_notifications = checked(hwnd, 305);
                state.water_reminders = checked(hwnd, 306);
                if state.water_reminders && !a.state.water_reminders {
                    state.schedule_water();
                }
                if let Err(e) = a.store.save(&state) {
                    log(&e);
                    SetWindowTextW(
                        GetDlgItem(hwnd, 309),
                        wide("Could not save settings.").as_ptr(),
                    );
                    return;
                }
                let old = a.compact();
                a.state = state;
                if let Some(worker) = &a.context_worker {
                    let _ = worker
                        .tx
                        .send(context::Command::Enable(a.state.context_aware));
                }
                a.game_active = a.state.context_aware && a.game_foreground;
                let index = SendMessageW(GetDlgItem(hwnd, 308), CB_GETCURSEL, 0, 0) as usize;
                let saved = a.clipboard.configure(
                    checked(hwnd, 307),
                    RETENTION.get(index).copied().unwrap_or(168),
                );
                a.eyes.update(false, Instant::now());
                a.compact_changed(old);
                a.draw();
                SetWindowTextW(
                    GetDlgItem(hwnd, 309),
                    wide(if saved {
                        "Settings saved."
                    } else {
                        "Clipboard settings could not be saved."
                    })
                    .as_ptr(),
                );
            });
            return 0;
        }
    }
    if msg == WM_CLOSE {
        APP.with(|cell| {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                if let Some(a) = guard.as_mut() {
                    if a.dialog == hwnd {
                        a.dialog = null_mut();
                    }
                }
            }
        });
        DestroyWindow(hwnd);
        return 0;
    }
    DefWindowProcW(hwnd, msg, w, l)
}
