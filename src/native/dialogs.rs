use crate::*;
unsafe fn editor(a: &mut App, title: &str, kind: isize) -> HWND {
    if !a.dialog.is_null() {
        SetForegroundWindow(a.dialog);
        return a.dialog;
    }
    let class = wide("Luma.Native.Editor");
    let instance = GetModuleHandleW(null());
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(proc),
        hInstance: instance,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hbrBackground: CreateSolidBrush(0x00181818),
        lpszClassName: class.as_ptr(),
        ..std::mem::zeroed()
    };
    RegisterClassExW(&wc);
    let s = a.scale;
    let hwnd = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        class.as_ptr(),
        wide(title).as_ptr(),
        WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
        (GetSystemMetrics(SM_CXSCREEN) - (430.0 * s) as i32) / 2,
        (160.0 * s) as i32,
        (430.0 * s) as i32,
        (280.0 * s) as i32,
        a.hwnd,
        null_mut(),
        instance,
        null(),
    );
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, kind);
    a.dialog = hwnd;
    a.closing = None;
    let dark = 1i32;
    DwmSetWindowAttribute(hwnd, 20, &dark as *const _ as _, 4);
    hwnd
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
unsafe fn control(
    a: &App,
    parent: HWND,
    class: &str,
    text: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: usize,
    style: u32,
) -> HWND {
    let s = a.scale;
    let handle = CreateWindowExW(
        if class == "EDIT" { WS_EX_CLIENTEDGE } else { 0 },
        wide(class).as_ptr(),
        wide(text).as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        (x as f32 * s) as i32,
        (y as f32 * s) as i32,
        (w as f32 * s) as i32,
        (h as f32 * s) as i32,
        parent,
        id as _,
        GetModuleHandleW(null()),
        null(),
    );
    SendMessageW(
        handle,
        WM_SETFONT,
        GetStockObject(DEFAULT_GUI_FONT) as usize,
        1,
    );
    handle
}
pub unsafe fn water(a: &mut App) {
    let hwnd = editor(a, "Water settings — Luma", 2);
    control(
        a,
        hwnd,
        "STATIC",
        "Bottle (100–2000 ml)",
        20,
        15,
        185,
        20,
        0,
        0,
    );
    control(
        a,
        hwnd,
        "STATIC",
        "Daily goal (500–6000 ml)",
        218,
        15,
        185,
        20,
        0,
        0,
    );
    control(
        a,
        hwnd,
        "EDIT",
        &a.state.bottle_ml.to_string(),
        20,
        40,
        175,
        30,
        110,
        WS_TABSTOP | ES_AUTOHSCROLL as u32,
    );
    control(
        a,
        hwnd,
        "EDIT",
        &a.state.goal_ml.to_string(),
        218,
        40,
        175,
        30,
        111,
        WS_TABSTOP | ES_AUTOHSCROLL as u32,
    );
    control(
        a,
        hwnd,
        "STATIC",
        "Reminder hours (00–24)",
        20,
        86,
        375,
        20,
        0,
        0,
    );
    control(
        a,
        hwnd,
        "EDIT",
        &a.state.start_hour.to_string(),
        20,
        111,
        75,
        30,
        112,
        WS_TABSTOP | ES_AUTOHSCROLL as u32,
    );
    control(a, hwnd, "STATIC", "to", 110, 117, 30, 20, 0, 0);
    control(
        a,
        hwnd,
        "EDIT",
        &a.state.end_hour.to_string(),
        145,
        111,
        75,
        30,
        113,
        WS_TABSTOP | ES_AUTOHSCROLL as u32,
    );
    control(
        a,
        hwnd,
        "BUTTON",
        "Reset today",
        20,
        178,
        110,
        30,
        202,
        WS_TABSTOP,
    );
    control(
        a, hwnd, "BUTTON", "Cancel", 204, 178, 90, 30, 200, WS_TABSTOP,
    );
    control(
        a,
        hwnd,
        "BUTTON",
        "Save",
        305,
        178,
        90,
        30,
        201,
        WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
    );
}
unsafe fn text(hwnd: HWND, id: i32) -> String {
    let child = GetDlgItem(hwnd, id);
    let n = GetWindowTextLengthW(child);
    let mut buf = vec![0u16; n as usize + 1];
    GetWindowTextW(child, buf.as_mut_ptr(), n + 1);
    String::from_utf16_lossy(&buf[..n as usize]).trim().into()
}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_CTLCOLORSTATIC || msg == WM_CTLCOLOREDIT {
        let dc = w as HDC;
        SetTextColor(dc, 0x00eeeeee);
        SetBkColor(dc, 0x001f1f1f);
        SetDCBrushColor(dc, 0x001f1f1f);
        return GetStockObject(DC_BRUSH) as isize;
    }
    if msg == WM_CLOSE {
        APP.with(|c| {
            if let Ok(mut cell) = c.try_borrow_mut() {
                if let Some(a) = cell.as_mut() {
                    a.dialog = null_mut();
                    a.closing = Some(Instant::now());
                }
            }
        });
        DestroyWindow(hwnd);
        return 0;
    }
    if msg != WM_COMMAND {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    let id = (w & 0xffff) as i32;
    if id != 200 && id != 201 && id != 202 {
        return 0;
    }
    APP.with(|c| {
        let Ok(mut cell) = c.try_borrow_mut() else {
            return;
        };
        let Some(a) = cell.as_mut() else { return };
        if id == 200 {
            a.dialog = null_mut();
            DestroyWindow(hwnd);
            return;
        }
        if id == 202 {
            if MessageBoxW(
                hwnd,
                wide("Reset today's water log?").as_ptr(),
                wide("Luma").as_ptr(),
                MB_YESNO | MB_DEFBUTTON2,
            ) == IDYES
            {
                let today = Local::now().date_naive();
                a.state.water.retain(|e| e.at.date_naive() != today);
                a.save();
                a.draw();
            }
            return;
        }
        let result = {
            let b = text(hwnd, 110).parse::<u32>().ok();
            let g = text(hwnd, 111).parse::<u32>().ok();
            let s = text(hwnd, 112).parse::<u32>().ok();
            let e = text(hwnd, 113).parse::<u32>().ok();
            if let (Some(b), Some(g), Some(s), Some(e)) = (b, g, s, e) {
                if (100..=2000).contains(&b)
                    && (500..=6000).contains(&g)
                    && s < 24
                    && e > s
                    && e <= 24
                {
                    a.state.bottle_ml = b;
                    a.state.goal_ml = g;
                    a.state.start_hour = s;
                    a.state.end_hour = e;
                    a.state.schedule_water();
                    Ok(())
                } else {
                    Err("Check bottle, goal and reminder hours.")
                }
            } else {
                Err("Enter whole numbers for bottle, goal and hours.")
            }
        };
        match result {
            Ok(()) => {
                a.save();
                a.expanded = true;
                a.dialog = null_mut();
                a.draw();
                DestroyWindow(hwnd);
            }
            Err(e) => {
                MessageBoxW(
                    hwnd,
                    wide(e).as_ptr(),
                    wide("Luma").as_ptr(),
                    MB_OK | MB_ICONINFORMATION,
                );
            }
        }
    });
    0
}
pub unsafe fn choose_files(a: &mut App) {
    use windows::Win32::{System::Com::*, UI::Shell::*};
    let result = (|| -> windows::core::Result<Vec<String>> {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)?;
        dialog.SetOptions(dialog.GetOptions()? | FOS_ALLOWMULTISELECT | FOS_FILEMUSTEXIST)?;
        dialog.SetTitle(&windows::core::HSTRING::from("Add to Luma shelf"))?;
        dialog.Show(windows::Win32::Foundation::HWND(a.hwnd))?;
        let files = dialog.GetResults()?;
        let mut out = Vec::new();
        for i in 0..files.GetCount()? {
            let p = files.GetItemAt(i)?.GetDisplayName(SIGDN_FILESYSPATH)?;
            out.push(p.to_string()?);
            CoTaskMemFree(Some(p.0.cast()));
        }
        Ok(out)
    })();
    if let Ok(files) = result {
        a.add_files(files);
    }
    // Success, cancellation and setup failures all restore the same hover state.
    let mut point = POINT { x: 0, y: 0 };
    let hovered =
        !a.synthetic_input && GetCursorPos(&mut point) != 0 && WindowFromPoint(point) == a.hwnd;
    a.restore_hover_after_picker(hovered);
}
