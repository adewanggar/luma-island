//! Observe paired Bluetooth connection metadata without pairing or reading device content.
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Arc, Mutex},
};
use windows::{
    core::{Interface, HSTRING},
    Devices::Enumeration::*,
    Foundation::{
        Collections::IIterable, EventRegistrationToken, IPropertyValue, TypedEventHandler,
    },
};
#[derive(Default)]
pub struct Connections {
    known: BTreeMap<String, (String, bool)>,
    pub ready: bool,
}
impl Connections {
    pub fn update(
        &mut self,
        id: String,
        name: Option<String>,
        connected: Option<bool>,
    ) -> Option<String> {
        if self.known.len() >= 128 && !self.known.contains_key(&id) {
            return None;
        }
        let old = self.known.get(&id).cloned();
        let name = name
            .or_else(|| old.as_ref().map(|p| p.0.clone()))
            .unwrap_or_else(|| "Bluetooth device".into());
        let state = connected
            .or_else(|| old.as_ref().map(|p| p.1))
            .unwrap_or(false);
        self.known.insert(id, (name.clone(), state));
        if self.ready && connected == Some(true) && old.is_none_or(|p| !p.1) {
            Some(name)
        } else {
            None
        }
    }
}
struct Shared {
    connections: Connections,
    events: VecDeque<String>,
}
pub struct Watcher {
    watcher: DeviceWatcher,
    tokens: [EventRegistrationToken; 4],
    shared: Arc<Mutex<Shared>>,
}
impl Watcher {
    pub fn start(hwnd: isize) -> windows::core::Result<Self> {
        let properties =
            IIterable::<HSTRING>::try_from(vec![HSTRING::from("System.Devices.Aep.IsConnected")])?;
        let aqs=HSTRING::from("(System.Devices.Aep.ProtocolId:=\"{e0cbf06c-cd8b-4647-bb8a-263b43f0f974}\" OR System.Devices.Aep.ProtocolId:=\"{bb7bb05e-5972-42b5-94fc-76eaa7084d49}\") AND System.Devices.Aep.IsPaired:=System.StructuredQueryType.Boolean#True");
        let watcher = DeviceInformation::CreateWatcherWithKindAqsFilterAndAdditionalProperties(
            &aqs,
            &properties,
            DeviceInformationKind::AssociationEndpoint,
        )?;
        let shared = Arc::new(Mutex::new(Shared {
            connections: Connections::default(),
            events: VecDeque::new(),
        }));
        let state = shared.clone();
        let added = watcher.Added(&TypedEventHandler::<DeviceWatcher, DeviceInformation>::new(
            move |_, info| {
                if let Some(info) = info {
                    let connected = info
                        .Properties()?
                        .Lookup(&HSTRING::from("System.Devices.Aep.IsConnected"))
                        .ok()
                        .and_then(|v| v.cast::<IPropertyValue>().ok())
                        .and_then(|v| v.GetBoolean().ok());
                    let mut state = state.lock().unwrap_or_else(|e| e.into_inner());
                    let event = state.connections.update(
                        info.Id()?.to_string(),
                        Some(info.Name()?.to_string()),
                        connected,
                    );
                    if let Some(name) = event {
                        enqueue(&mut state, hwnd, name);
                    }
                }
                Ok(())
            },
        ))?;
        let state = shared.clone();
        let updated = watcher.Updated(&TypedEventHandler::<
            DeviceWatcher,
            DeviceInformationUpdate,
        >::new(move |_, info| {
            if let Some(info) = info {
                let connected = info
                    .Properties()?
                    .Lookup(&HSTRING::from("System.Devices.Aep.IsConnected"))
                    .ok()
                    .and_then(|v| v.cast::<IPropertyValue>().ok())
                    .and_then(|v| v.GetBoolean().ok());
                let mut state = state.lock().unwrap_or_else(|e| e.into_inner());
                let event = state
                    .connections
                    .update(info.Id()?.to_string(), None, connected);
                if let Some(name) = event {
                    enqueue(&mut state, hwnd, name);
                }
            }
            Ok(())
        }))?;
        let state = shared.clone();
        let removed = watcher.Removed(&TypedEventHandler::<
            DeviceWatcher,
            DeviceInformationUpdate,
        >::new(move |_, info| {
            if let Some(info) = info {
                state
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .connections
                    .known
                    .remove(&info.Id()?.to_string());
            }
            Ok(())
        }))?;
        let state = shared.clone();
        let ready = watcher.EnumerationCompleted(&TypedEventHandler::new(move |_, _| {
            state
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .connections
                .ready = true;
            Ok(())
        }))?;
        watcher.Start()?;
        Ok(Self {
            watcher,
            tokens: [added, updated, removed, ready],
            shared,
        })
    }
    pub fn take(&self) -> Option<String> {
        let mut s = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        let last = s.events.pop_back();
        s.events.clear();
        last
    }
    pub fn ready(&self) -> bool {
        self.shared
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .connections
            .ready
    }
}
fn enqueue(state: &mut Shared, hwnd: isize, name: String) {
    if state.events.len() == 8 {
        state.events.pop_front();
    }
    state.events.push_back(name);
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
            hwnd as _,
            crate::WM_BLUETOOTH,
            0,
            0,
        );
    }
}
impl Drop for Watcher {
    fn drop(&mut self) {
        let _ = self.watcher.RemoveAdded(self.tokens[0]);
        let _ = self.watcher.RemoveUpdated(self.tokens[1]);
        let _ = self.watcher.RemoveRemoved(self.tokens[2]);
        let _ = self.watcher.RemoveEnumerationCompleted(self.tokens[3]);
        let _ = self.watcher.Stop();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn existing_connections_are_silent_and_reconnect_is_an_edge() {
        let mut c = Connections::default();
        assert!(c
            .update("one".into(), Some("Headphones".into()), Some(true))
            .is_none());
        c.ready = true;
        assert!(c.update("one".into(), None, None).is_none());
        assert!(c.update("one".into(), None, Some(true)).is_none());
        assert!(c.update("one".into(), None, Some(false)).is_none());
        assert_eq!(
            c.update("one".into(), None, Some(true)),
            Some("Headphones".into())
        );
        assert!(c.update("one".into(), None, Some(true)).is_none());
    }
}
