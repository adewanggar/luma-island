//! Detect browser focus using the process image, without inspecting tabs or page contents.
use crate::*;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows_sys::Win32::UI::Accessibility::*;

static RECEIVER: AtomicIsize = AtomicIsize::new(0);
pub struct Watcher(HWINEVENTHOOK);
impl Watcher {
    pub unsafe fn start(hwnd: HWND) -> Option<Self> {
        RECEIVER.store(hwnd as isize, Ordering::Release);
        let hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            null_mut(),
            Some(changed),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        if hook.is_null() {
            RECEIVER.store(0, Ordering::Release);
            None
        } else {
            Some(Self(hook))
        }
    }
}
impl Drop for Watcher {
    fn drop(&mut self) {
        unsafe {
            UnhookWinEvent(self.0);
        }
        RECEIVER.store(0, Ordering::Release);
    }
}
unsafe extern "system" fn changed(
    _: HWINEVENTHOOK,
    _: u32,
    hwnd: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    let receiver = RECEIVER.load(Ordering::Acquire) as HWND;
    if !receiver.is_null() && !hwnd.is_null() {
        PostMessageW(receiver, crate::WM_FOREGROUND_CHANGED, 0, hwnd as isize);
    }
}
pub fn browser_process(name: &str) -> bool {
    [
        "chrome.exe",
        "msedge.exe",
        "firefox.exe",
        "brave.exe",
        "opera.exe",
        "vivaldi.exe",
        "chromium.exe",
        "arc.exe",
        "zen.exe",
        "waterfox.exe",
        "librewolf.exe",
        "floorp.exe",
        "thorium.exe",
    ]
    .iter()
    .any(|browser| name.eq_ignore_ascii_case(browser))
}
pub unsafe fn process_image(pid: u32) -> Option<String> {
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if process.is_null() {
        return None;
    }
    let mut path = vec![0u16; 32768];
    let mut len = path.len() as u32;
    let result =
        QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, path.as_mut_ptr(), &mut len);
    CloseHandle(process);
    if result == 0 {
        return None;
    }
    Some(String::from_utf16_lossy(&path[..len as usize]))
}
pub unsafe fn browser_pid(pid: u32) -> bool {
    process_image(pid).is_some_and(|p| browser_process(p.rsplit(['\\', '/']).next().unwrap_or("")))
}
pub fn game_process(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    let name = path.rsplit(['\\', '/']).next().unwrap_or("");
    if [
        "steam.exe",
        "steamwebhelper.exe",
        "epicgameslauncher.exe",
        "riotclientservices.exe",
    ]
    .contains(&name)
    {
        return false;
    }
    path.contains("\\steamapps\\common\\")
        || [
            "valorant-win64-shipping.exe",
            "cs2.exe",
            "dota2.exe",
            "gta5.exe",
            "gta5_enhanced.exe",
            "minecraft.windows.exe",
            "robloxplayerbeta.exe",
            "fortniteclient-win64-shipping.exe",
            "league of legends.exe",
            "overwatch.exe",
            "r5apex.exe",
            "eldenring.exe",
        ]
        .contains(&name)
}
pub fn compact(manual: bool, browser: bool, recording: bool) -> bool {
    (manual || browser) && !recording
}

pub unsafe fn fixture(fullscreen: bool) -> Result<(), String> {
    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        match msg {
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
    let class = wide("Chrome_WidgetWin_1");
    let instance = GetModuleHandleW(null());
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(proc),
        hInstance: instance,
        hbrBackground: GetStockObject(GRAY_BRUSH) as _,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        lpszClassName: class.as_ptr(),
        ..std::mem::zeroed()
    };
    RegisterClassExW(&wc);
    let (x, y, width, height, style) = if fullscreen {
        (
            0,
            0,
            GetSystemMetrics(SM_CXSCREEN),
            GetSystemMetrics(SM_CYSCREEN),
            WS_POPUP,
        )
    } else {
        (60, 80, 720, 440, WS_OVERLAPPEDWINDOW)
    };
    let hwnd = CreateWindowExW(
        0,
        class.as_ptr(),
        wide("Luma foreground fixture").as_ptr(),
        style,
        x,
        y,
        width,
        height,
        null_mut(),
        null_mut(),
        instance,
        null(),
    );
    if hwnd.is_null() {
        return Err("Could not create foreground fixture".into());
    }
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
    let mut msg: MSG = std::mem::zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn common_browsers_are_recognized_case_insensitively() {
        for name in [
            "chrome.exe",
            "MSEdge.exe",
            "firefox.exe",
            "brave.exe",
            "opera.exe",
            "vivaldi.exe",
        ] {
            assert!(browser_process(name));
        }
    }
    #[test]
    fn electron_apps_and_partial_names_are_not_browsers() {
        for name in [
            "Codex.exe",
            "Code.exe",
            "Slack.exe",
            "chrome-helper.exe",
            "notchrome.exe",
            "chrome.exe.bak",
            "",
        ] {
            assert!(!browser_process(name));
        }
    }
    #[test]
    fn game_classification_excludes_launchers() {
        assert!(game_process(
            "C:\\Games\\Steam\\steamapps\\common\\Example\\game.exe"
        ));
        assert!(game_process("C:\\Games\\CS2.exe"));
        assert!(game_process("VALORANT-Win64-Shipping.exe"));
        assert!(!game_process("steam.exe"));
        assert!(!game_process("chrome.exe"));
        assert!(!game_process("Codex.exe"));
    }
    #[test]
    fn browser_context_preserves_manual_preference_and_recording_indicator() {
        assert!(compact(false, true, false));
        assert!(!compact(false, false, false));
        assert!(compact(true, false, false));
        assert!(!compact(true, true, true));
    }
}
