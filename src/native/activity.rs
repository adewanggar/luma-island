//! Context metadata only: key-event counts, memory pressure and read-only Night Light state.
use crate::*;
use windows_sys::Win32::{
    System::{Registry::*, SystemInformation::*, Threading::*},
    UI::Input::*,
};

#[derive(Default)]
pub struct Typing {
    started: Option<Instant>,
    last: Option<Instant>,
    count: u8,
    fired: Option<Instant>,
}
impl Typing {
    pub fn key(&mut self, now: Instant) -> bool {
        if self
            .last
            .is_none_or(|last| now.saturating_duration_since(last) > Duration::from_millis(900))
        {
            self.started = Some(now);
            self.count = 0;
        }
        self.last = Some(now);
        self.count = self.count.saturating_add(1);
        if self.count >= 4
            && self
                .started
                .is_some_and(|t| now.saturating_duration_since(t) <= Duration::from_millis(900))
            && self
                .fired
                .is_none_or(|t| now.saturating_duration_since(t) >= Duration::from_secs(12))
        {
            self.fired = Some(now);
            return true;
        }
        // Bound the observation window without retaining individual keys or text.
        if self
            .started
            .is_some_and(|t| now.saturating_duration_since(t) > Duration::from_millis(900))
        {
            self.started = Some(now);
            self.count = 1;
        }
        false
    }
}
pub struct Keyboard {
    hwnd: HWND,
}
impl Keyboard {
    pub unsafe fn start(hwnd: HWND) -> Option<Self> {
        if hwnd.is_null() {
            return None;
        }
        let device = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 6,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        };
        (RegisterRawInputDevices(&device, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32) != 0)
            .then_some(Self { hwnd })
    }
    pub unsafe fn press(input: LPARAM) -> bool {
        let mut raw: RAWINPUT = std::mem::zeroed();
        let mut size = std::mem::size_of::<RAWINPUT>() as u32;
        let got = GetRawInputData(
            input as HRAWINPUT,
            RID_INPUT,
            (&mut raw as *mut RAWINPUT).cast(),
            &mut size,
            std::mem::size_of::<RAWINPUTHEADER>() as u32,
        );
        if got == u32::MAX
            || got
                < (std::mem::size_of::<RAWINPUTHEADER>() + std::mem::size_of::<RAWKEYBOARD>())
                    as u32
            || raw.header.dwType != RIM_TYPEKEYBOARD
        {
            return false;
        }
        let flags = raw.data.keyboard.Flags;
        // Read only make/break metadata. VKey, MakeCode and characters are never examined or stored.
        if flags & 1 != 0 {
            return false;
        }
        ![VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
            .iter()
            .any(|v| GetAsyncKeyState(*v as i32) < 0)
    }
}
impl Drop for Keyboard {
    fn drop(&mut self) {
        unsafe {
            // Unregister only when this process still owns the same keyboard sink.
            let mut devices = [RAWINPUTDEVICE {
                usUsagePage: 0,
                usUsage: 0,
                dwFlags: 0,
                hwndTarget: null_mut(),
            }; 16];
            let mut count = devices.len() as u32;
            let got = GetRegisteredRawInputDevices(
                devices.as_mut_ptr(),
                &mut count,
                std::mem::size_of::<RAWINPUTDEVICE>() as u32,
            );
            if got != u32::MAX
                && devices[..(got as usize).min(devices.len())]
                    .iter()
                    .any(|d| d.usUsagePage == 1 && d.usUsage == 6 && d.hwndTarget == self.hwnd)
            {
                let remove = RAWINPUTDEVICE {
                    usUsagePage: 1,
                    usUsage: 6,
                    dwFlags: RIDEV_REMOVE,
                    hwndTarget: null_mut(),
                };
                RegisterRawInputDevices(&remove, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32);
            }
        }
    }
}
#[derive(Default)]
pub struct MemoryPressure {
    since: Option<Instant>,
    latched: bool,
}
impl MemoryPressure {
    pub fn sample(&mut self, usage: Option<f32>, now: Instant) -> bool {
        let Some(value) = usage.filter(|v| v.is_finite() && (0.0..=100.0).contains(v)) else {
            self.since = None;
            return false;
        };
        if value < 80.0 {
            self.since = None;
            self.latched = false;
        } else if value >= 90.0 {
            let start = self.since.get_or_insert(now);
            if !self.latched && now.saturating_duration_since(*start) >= Duration::from_secs(20) {
                self.latched = true;
                return true;
            }
        } else {
            self.since = None;
        }
        false
    }
}
pub fn memory_percent() -> Option<f32> {
    unsafe {
        let mut data: MEMORYSTATUSEX = std::mem::zeroed();
        data.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        (GlobalMemoryStatusEx(&mut data) != 0 && data.dwMemoryLoad <= 100)
            .then_some(data.dwMemoryLoad as f32)
    }
}
const NIGHT_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\CloudStore\Store\DefaultAccount\Current\default$windows.data.bluelightreduction.bluelightreductionstate\windows.data.bluelightreduction.bluelightreductionstate";
struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        let out = self.data.get(self.at..end)?;
        self.at = end;
        Some(out)
    }
    fn byte(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn expect(&mut self, b: &[u8]) -> Option<()> {
        (self.take(b.len())? == b).then_some(())
    }
    fn varint(&mut self) -> Option<u64> {
        let mut value = 0;
        for shift in (0..70).step_by(7) {
            let b = self.byte()?;
            if shift == 63 && b > 1 {
                return None;
            }
            value |= ((b & 127) as u64) << shift;
            if b & 128 == 0 {
                return Some(value);
            }
        }
        None
    }
}
/// Strict, bounded reader of the known CB-v1 state schema; unknown layouts stay unavailable.
/// Schema reference: kvnxiao/win-nightlight-cli/docs/nightlight-registry-format.md.
pub fn parse_night(data: &[u8]) -> Option<bool> {
    if data.len() > 8192 {
        return None;
    }
    let mut r = Reader { data, at: 0 };
    r.expect(&[0x43, 0x42, 1, 0, 0x0a, 2, 1, 0, 0x2a, 6])?;
    r.varint()?;
    r.expect(&[0x2a, 0x2b, 0x0e])?;
    let length = usize::try_from(r.varint()?).ok()?;
    let payload = r.take(length)?;
    r.expect(&[0, 0, 0])?;
    if r.at != data.len() {
        return None;
    }
    let mut r = Reader {
        data: payload,
        at: 0,
    };
    r.expect(&[0x43, 0x42, 1, 0])?;
    let mut running = false;
    let mut usable = true;
    let mut seen = 0u8;
    loop {
        let header = r.byte()?;
        if header == 0 {
            break;
        }
        let kind = header & 31;
        let id = match header >> 5 {
            6 => r.byte()? as u16,
            7 => u16::from_le_bytes(r.take(2)?.try_into().ok()?),
            v => v as u16,
        };
        match (id, kind) {
            (0, 16) if seen & 1 == 0 => {
                if r.varint()? != 0 {
                    return None;
                }
                running = true;
                seen |= 1;
            }
            (10, 16) if seen & 2 == 0 => {
                if r.varint()? > 2 {
                    return None;
                }
                seen |= 2;
            }
            (20, 6) if seen & 4 == 0 => {
                r.varint()?;
                seen |= 4;
            }
            (30, 2) if seen & 8 == 0 => {
                usable = match r.byte()? {
                    0 => false,
                    1 => true,
                    _ => return None,
                };
                seen |= 8;
            }
            _ => return None,
        }
    }
    (r.at == payload.len()).then_some(running && usable)
}
pub struct NightLight {
    key: HKEY,
    event: HANDLE,
    pub on: Option<bool>,
}
impl NightLight {
    pub unsafe fn start() -> Option<Self> {
        let mut key = null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            wide(NIGHT_KEY).as_ptr(),
            0,
            KEY_QUERY_VALUE | KEY_NOTIFY,
            &mut key,
        ) != 0
        {
            return None;
        }
        let event = CreateEventW(null(), 0, 0, null());
        if event.is_null() {
            RegCloseKey(key);
            return None;
        }
        let mut watcher = Self {
            key,
            event,
            on: None,
        };
        if !watcher.arm() {
            return None;
        }
        watcher.on = watcher.read();
        Some(watcher)
    }
    unsafe fn arm(&self) -> bool {
        RegNotifyChangeKeyValue(self.key, 0, REG_NOTIFY_CHANGE_LAST_SET, self.event, 1) == 0
    }
    unsafe fn read(&self) -> Option<bool> {
        let mut data = [0u8; 8192];
        let mut size = data.len() as u32;
        let mut kind = 0;
        if RegQueryValueExW(
            self.key,
            wide("Data").as_ptr(),
            null(),
            &mut kind,
            data.as_mut_ptr(),
            &mut size,
        ) != 0
            || kind != REG_BINARY
        {
            return None;
        }
        parse_night(data.get(..size as usize)?)
    }
    pub unsafe fn poll(&mut self) -> Option<bool> {
        if WaitForSingleObject(self.event, 0) != WAIT_OBJECT_0 {
            return None;
        }
        if !self.arm() {
            return None;
        }
        let current = self.read()?;
        let old = self.on.replace(current);
        old.filter(|old| *old != current).map(|_| current)
    }
}
impl Drop for NightLight {
    fn drop(&mut self) {
        unsafe {
            RegCloseKey(self.key);
            CloseHandle(self.event);
        }
    }
}

pub unsafe fn native_check() -> Vec<String> {
    let mut result = vec![];
    let hwnd = CreateWindowExW(
        0,
        wide("STATIC").as_ptr(),
        wide("Luma activity metadata check").as_ptr(),
        0,
        0,
        0,
        0,
        0,
        HWND_MESSAGE,
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    if let Some(keyboard) = Keyboard::start(hwnd) {
        drop(keyboard);
        result.push("PASS native keyboard activity sink registers and removes without collecting text or suppressing input".into());
    } else {
        result.push("SKIP keyboard activity sink unavailable".into());
    }
    if !hwnd.is_null() {
        DestroyWindow(hwnd);
    }
    match NightLight::start(){Some(watcher) if watcher.on.is_some()=>result.push("PASS current Windows Night Light state is parsed read-only without changing display settings".into()),_=>result.push("SKIP Night Light state format unavailable on this Windows build".into())}
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typing_requires_a_burst_and_rate_limits_without_storing_keys() {
        let now = Instant::now();
        let mut t = Typing::default();
        for i in 0..4 {
            assert_eq!(t.key(now + Duration::from_millis(i * 100)), i == 3);
        }
        for i in 4..80 {
            assert!(!t.key(now + Duration::from_millis(i * 100)));
        }
        let mut fired = false;
        for i in 120..130 {
            fired |= t.key(now + Duration::from_millis(i * 100));
        }
        assert!(fired);
        let mut slow = Typing::default();
        for i in 0..8 {
            assert!(!slow.key(now + Duration::from_secs(i * 2)));
        }
    }
    #[test]
    fn ram_requires_sustained_pressure_and_recovery() {
        let mut m = MemoryPressure::default();
        let now = Instant::now();
        for i in 0..50 {
            assert_eq!(m.sample(Some(95.0), now + Duration::from_secs(i)), i == 20);
        }
        assert!(!m.sample(Some(70.), now + Duration::from_secs(50)));
        assert!(!m.sample(None, now));
        assert!(!m.sample(Some(f32::NAN), now));
        assert!(!m.sample(Some(95.), now + Duration::from_secs(60)));
        assert!(m.sample(Some(95.), now + Duration::from_secs(80)));
    }
    fn envelope(payload: &[u8]) -> Vec<u8> {
        let mut out = vec![
            0x43,
            0x42,
            1,
            0,
            0x0a,
            2,
            1,
            0,
            0x2a,
            6,
            1,
            0x2a,
            0x2b,
            0x0e,
            payload.len() as u8,
        ];
        out.extend(payload);
        out.extend([0, 0, 0]);
        out
    }
    #[test]
    fn night_state_checks_schema_instead_of_fixed_offsets() {
        let off = envelope(&[0x43, 0x42, 1, 0, 0xd0, 10, 2, 0xc6, 20, 1, 0]);
        let on = envelope(&[0x43, 0x42, 1, 0, 0x10, 0, 0xd0, 10, 2, 0xc6, 20, 1, 0]);
        assert_eq!(parse_night(&off), Some(false));
        assert_eq!(parse_night(&on), Some(true));
        let unusable = envelope(&[0x43, 0x42, 1, 0, 0x10, 0, 0xc2, 30, 0, 0]);
        assert_eq!(parse_night(&unusable), Some(false));
        for n in 0..on.len() {
            assert_eq!(parse_night(&on[..n]), None);
        }
        assert_eq!(
            parse_night(&envelope(&[0x43, 0x42, 1, 0, 0x10, 2, 0])),
            None
        );
    }
}
