use std::collections::BTreeMap;
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};

const USB: windows_sys::core::GUID =
    windows_sys::core::GUID::from_u128(0xa5dcbf10_6530_11d2_901f_00c04fb951ed);

pub struct Watcher(HDEVNOTIFY);
impl Watcher {
    pub unsafe fn start(hwnd: HWND) -> Option<Self> {
        let mut filter: DEV_BROADCAST_DEVICEINTERFACE_W = std::mem::zeroed();
        filter.dbcc_size = std::mem::size_of_val(&filter) as u32;
        filter.dbcc_devicetype = DBT_DEVTYP_DEVICEINTERFACE;
        filter.dbcc_classguid = USB;
        let handle = RegisterDeviceNotificationW(
            hwnd,
            (&filter as *const DEV_BROADCAST_DEVICEINTERFACE_W).cast(),
            DEVICE_NOTIFY_WINDOW_HANDLE,
        );
        if handle.is_null() {
            crate::log("USB notification registration failed");
            None
        } else {
            Some(Self(handle))
        }
    }
}
impl Drop for Watcher {
    fn drop(&mut self) {
        unsafe {
            UnregisterDeviceNotification(self.0);
        }
    }
}

#[derive(Default)]
pub struct Monitor {
    states: BTreeMap<String, bool>,
    pending: BTreeMap<String, bool>,
}
impl Monitor {
    fn event(&mut self, key: String, connected: bool) {
        if self.states.get(&key) == Some(&connected) {
            return;
        }
        // Bound retained identifiers; no device identifiers are persisted to disk.
        if self.states.len() >= 256 && !self.states.contains_key(&key) {
            self.states.retain(|_, present| *present);
            if self.states.len() >= 256 {
                return;
            }
        }
        self.states.insert(key.clone(), connected);
        if self.pending.get(&key).is_some_and(|old| *old != connected) {
            self.pending.remove(&key); // A brief plug/unplug within the same burst stays silent.
        } else {
            self.pending.insert(key, connected);
        }
    }
    // Windows owns this payload for the duration of WM_DEVICECHANGE only.
    pub unsafe fn receive(&mut self, event: usize, payload: isize) -> bool {
        if !matches!(event as u32, DBT_DEVICEARRIVAL | DBT_DEVICEREMOVECOMPLETE) || payload == 0 {
            return false;
        }
        let header = (payload as *const DEV_BROADCAST_HDR).read_unaligned();
        let connected = event as u32 == DBT_DEVICEARRIVAL;
        if header.dbch_devicetype == DBT_DEVTYP_VOLUME
            && header.dbch_size as usize >= std::mem::size_of::<DEV_BROADCAST_VOLUME>()
        {
            let volume = (payload as *const DEV_BROADCAST_VOLUME).read_unaligned();
            if volume.dbcv_flags & DBTF_NET != 0 {
                return false;
            }
            for i in 0..26 {
                if volume.dbcv_unitmask & (1 << i) != 0 {
                    self.event(format!("{}:", (b'A' + i) as char), connected);
                }
            }
        } else if header.dbch_devicetype == DBT_DEVTYP_DEVICEINTERFACE {
            let offset = std::mem::offset_of!(DEV_BROADCAST_DEVICEINTERFACE_W, dbcc_name);
            let size = header.dbch_size as usize;
            if size < std::mem::size_of::<DEV_BROADCAST_DEVICEINTERFACE_W>() || size > 65536 {
                return false;
            }
            let interface = (payload as *const DEV_BROADCAST_DEVICEINTERFACE_W).read_unaligned();
            if interface.dbcc_classguid.data1 != USB.data1
                || interface.dbcc_classguid.data2 != USB.data2
                || interface.dbcc_classguid.data3 != USB.data3
                || interface.dbcc_classguid.data4 != USB.data4
            {
                return false;
            }
            let name = (payload as *const u8).add(offset).cast::<u16>();
            let units: Vec<u16> = (0..(size - offset) / 2)
                .map(|i| name.add(i).read_unaligned())
                .take_while(|c| *c != 0)
                .collect();
            if units.is_empty() {
                return false;
            }
            self.event(
                format!("usb:{}", String::from_utf16_lossy(&units).to_lowercase()),
                connected,
            );
        }
        !self.pending.is_empty()
    }
    pub fn flush(&mut self) -> Option<String> {
        let pending = std::mem::take(&mut self.pending);
        let mut parts = Vec::new();
        for connected in [true, false] {
            let entries: Vec<_> = pending
                .iter()
                .filter(|(_, state)| **state == connected)
                .collect();
            if entries.is_empty() {
                continue;
            }
            let drives: Vec<_> = entries
                .iter()
                .filter(|(key, _)| !key.starts_with("usb:"))
                .map(|(key, _)| key.as_str())
                .collect();
            let label = if drives.is_empty() {
                "USB".to_owned()
            } else {
                format!("Drive {}", drives.join(", "))
            };
            parts.push(format!(
                "{label} {}",
                if connected {
                    "connected"
                } else {
                    "disconnected"
                }
            ));
        }
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" · "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeats_are_silent_but_reconnect_notifies() {
        let mut m = Monitor::default();
        assert!(m.flush().is_none());
        m.event("usb:test".into(), true);
        assert_eq!(m.flush().as_deref(), Some("USB connected"));
        m.event("usb:test".into(), true);
        assert!(m.flush().is_none());
        m.event("usb:test".into(), false);
        assert_eq!(m.flush().as_deref(), Some("USB disconnected"));
        m.event("usb:test".into(), true);
        assert_eq!(m.flush().as_deref(), Some("USB connected"));
    }
    #[test]
    fn drive_and_usb_burst_coalesce() {
        let mut m = Monitor::default();
        m.event("usb:test".into(), true);
        m.event("E:".into(), true);
        m.event("F:".into(), true);
        assert_eq!(m.flush().as_deref(), Some("Drive E:, F: connected"));
    }
    #[test]
    fn brief_flap_is_silent() {
        let mut m = Monitor::default();
        m.event("E:".into(), true);
        m.event("E:".into(), false);
        assert!(m.flush().is_none());
    }
    #[test]
    fn native_usb_payload_filters_class_and_duplicates() {
        #[repr(C)]
        struct Payload {
            size: u32,
            kind: u32,
            reserved: u32,
            guid: windows_sys::core::GUID,
            name: [u16; 8],
        }
        let mut payload = Payload {
            size: std::mem::size_of::<Payload>() as u32,
            kind: DBT_DEVTYP_DEVICEINTERFACE,
            reserved: 0,
            guid: USB,
            name: [85, 83, 66, 49, 0, 0, 0, 0],
        };
        let mut m = Monitor::default();
        unsafe {
            assert!(m.receive(DBT_DEVICEARRIVAL as usize, &payload as *const _ as isize));
        }
        assert_eq!(m.flush().as_deref(), Some("USB connected"));
        unsafe {
            assert!(!m.receive(DBT_DEVICEARRIVAL as usize, &payload as *const _ as isize));
        }
        payload.guid.data1 = 0;
        unsafe {
            assert!(!m.receive(
                DBT_DEVICEREMOVECOMPLETE as usize,
                &payload as *const _ as isize
            ));
        }
        payload.guid = USB;
        unsafe {
            assert!(m.receive(
                DBT_DEVICEREMOVECOMPLETE as usize,
                &payload as *const _ as isize
            ));
        }
        assert_eq!(m.flush().as_deref(), Some("USB disconnected"));
    }
    #[test]
    fn native_volume_mask_and_ignored_messages() {
        let mut m = Monitor::default();
        let volume = DEV_BROADCAST_VOLUME {
            dbcv_size: std::mem::size_of::<DEV_BROADCAST_VOLUME>() as u32,
            dbcv_devicetype: DBT_DEVTYP_VOLUME,
            dbcv_reserved: 0,
            dbcv_unitmask: (1 << 4) | (1 << 5),
            dbcv_flags: 0,
        };
        unsafe {
            assert!(!m.receive(DBT_DEVNODES_CHANGED as usize, 0));
            assert!(!m.receive(DBT_DEVICEQUERYREMOVE as usize, &volume as *const _ as isize));
            assert!(m.receive(DBT_DEVICEARRIVAL as usize, &volume as *const _ as isize));
        }
        assert_eq!(m.flush().as_deref(), Some("Drive E:, F: connected"));
    }
}
