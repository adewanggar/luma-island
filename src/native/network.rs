use std::time::{Duration, Instant};
use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation};

pub const SETTLE: Duration = Duration::from_millis(1500);
#[derive(Debug, PartialEq)]
pub enum Update {
    Quiet,
    Recheck,
    Changed(bool),
}
pub struct Monitor {
    stable: Option<bool>,
    candidate: Option<(bool, Instant)>,
    pub armed: bool,
}
impl Monitor {
    pub fn new(initial: Option<bool>) -> Self {
        Self {
            stable: initial,
            candidate: None,
            armed: false,
        }
    }
    pub fn event(&mut self) -> bool {
        // Coalesce a burst without continually resetting the timer deadline.
        if self.armed {
            return false;
        }
        self.armed = true;
        true
    }
    pub fn sample(&mut self, value: Option<bool>, now: Instant) -> Update {
        let Some(value) = value else {
            self.candidate = None;
            self.armed = false;
            return Update::Quiet;
        };
        let Some(stable) = self.stable else {
            self.stable = Some(value);
            self.candidate = None;
            self.armed = false;
            return Update::Quiet;
        };
        if value == stable {
            self.candidate = None;
            self.armed = false;
            return Update::Quiet;
        }
        if self.candidate.is_some_and(|(pending, since)| {
            pending == value && now.saturating_duration_since(since) >= SETTLE
        }) {
            self.stable = Some(value);
            self.candidate = None;
            self.armed = false;
            Update::Changed(value)
        } else {
            if !self.candidate.is_some_and(|(pending, _)| pending == value) {
                self.candidate = Some((value, now));
            }
            self.armed = true;
            Update::Recheck
        }
    }
}

fn linked(level: NetworkConnectivityLevel) -> bool {
    level != NetworkConnectivityLevel::None
}
pub fn wifi_snapshot() -> Option<bool> {
    let profiles = NetworkInformation::GetConnectionProfiles().ok()?;
    let mut unknown = false;
    for i in 0..profiles.Size().ok()? {
        let Ok(profile) = profiles.GetAt(i) else {
            unknown = true;
            continue;
        };
        match profile.IsWlanConnectionProfile() {
            Ok(true) => match profile.GetNetworkConnectivityLevel() {
                Ok(level) if linked(level) => return Some(true),
                Ok(_) => {}
                Err(_) => unknown = true,
            },
            Ok(false) => {}
            Err(_) => unknown = true,
        }
    }
    if unknown {
        None
    } else {
        Some(false)
    }
}
pub fn snapshot() -> Option<bool> {
    // Local/captive-portal/internet access are the same connected network for this toast.
    // Re-query current profiles; adapter/IP metadata changes do not imply a reconnect.
    let profiles = NetworkInformation::GetConnectionProfiles().ok()?;
    let count = profiles.Size().ok()?;
    let mut unknown = false;
    for i in 0..count {
        match profiles
            .GetAt(i)
            .and_then(|p| p.GetNetworkConnectivityLevel())
        {
            Ok(level) if linked(level) => return Some(true),
            Ok(_) => {}
            Err(_) => unknown = true,
        }
    }
    if unknown {
        None
    } else {
        Some(false)
    }
}

// Connectivity events include Windows internet-access validation changes; no probes or ping loops.
pub fn internet_snapshot() -> Option<bool> {
    let profiles = NetworkInformation::GetConnectionProfiles().ok()?;
    let mut unknown = false;
    for i in 0..profiles.Size().ok()? {
        match profiles
            .GetAt(i)
            .and_then(|p| p.GetNetworkConnectivityLevel())
        {
            Ok(NetworkConnectivityLevel::InternetAccess) => return Some(true),
            Ok(_) => {}
            Err(_) => unknown = true,
        }
    }
    if unknown {
        None
    } else {
        Some(false)
    }
}
pub struct InternetWatcher(windows::Foundation::EventRegistrationToken);
impl InternetWatcher {
    pub fn start(hwnd: isize) -> Option<Self> {
        use windows::Networking::Connectivity::NetworkStatusChangedEventHandler;
        NetworkInformation::NetworkStatusChanged(&NetworkStatusChangedEventHandler::new(
            move |_| {
                if hwnd != 0 {
                    unsafe {
                        windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                            hwnd as _,
                            crate::WM_NETWORK,
                            0,
                            0,
                        );
                    }
                }
                Ok(())
            },
        ))
        .ok()
        .map(Self)
    }
}
impl Drop for InternetWatcher {
    fn drop(&mut self) {
        let _ = NetworkInformation::RemoveNetworkStatusChanged(self.0);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn already_connected_and_repeated_adapter_events_are_silent() {
        let mut monitor = Monitor::new(Some(true));
        let start = Instant::now();
        for n in 0..100 {
            assert!(monitor.event());
            assert!(!monitor.event());
            assert_eq!(
                monitor.sample(Some(true), start + Duration::from_millis(n)),
                Update::Quiet
            );
        }
    }
    #[test]
    fn startup_unknown_establishes_a_silent_baseline() {
        for initial in [true, false] {
            let mut m = Monitor::new(None);
            m.event();
            assert_eq!(m.sample(Some(initial), Instant::now()), Update::Quiet);
        }
    }
    #[test]
    fn real_disconnect_and_reconnect_each_notify_once() {
        let start = Instant::now();
        let mut m = Monitor::new(Some(true));
        m.event();
        assert_eq!(m.sample(Some(false), start), Update::Recheck);
        assert_eq!(
            m.sample(Some(false), start + SETTLE),
            Update::Changed(false)
        );
        assert_eq!(m.sample(Some(false), start + SETTLE * 2), Update::Quiet);
        m.event();
        assert_eq!(m.sample(Some(true), start + SETTLE * 3), Update::Recheck);
        assert_eq!(
            m.sample(Some(true), start + SETTLE * 4),
            Update::Changed(true)
        );
        assert_eq!(m.sample(Some(true), start + SETTLE * 5), Update::Quiet);
        assert!(!m.armed);
    }
    #[test]
    fn short_flaps_do_not_announce_reconnections() {
        let start = Instant::now();
        let mut m = Monitor::new(Some(true));
        m.event();
        assert_eq!(m.sample(Some(false), start), Update::Recheck);
        assert_eq!(
            m.sample(Some(true), start + Duration::from_millis(300)),
            Update::Quiet
        );
        assert_eq!(m.sample(Some(true), start + SETTLE), Update::Quiet);
    }
    #[test]
    fn failed_queries_do_not_become_disconnections() {
        let start = Instant::now();
        let mut m = Monitor::new(Some(true));
        m.event();
        assert_eq!(m.sample(None, start), Update::Quiet);
        assert_eq!(m.sample(Some(true), start + SETTLE), Update::Quiet);
    }
    #[test]
    fn internet_validation_changes_are_not_link_changes() {
        assert!(!linked(NetworkConnectivityLevel::None));
        for level in [
            NetworkConnectivityLevel::LocalAccess,
            NetworkConnectivityLevel::ConstrainedInternetAccess,
            NetworkConnectivityLevel::InternetAccess,
        ] {
            assert!(linked(level));
        }
    }
}
