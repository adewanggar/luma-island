//! Bounded native telemetry. Unsupported counters remain unavailable, never fabricated.
use std::{
    collections::{BTreeMap, VecDeque},
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    NetworkManagement::{IpHelper::*, Ndis::IfOperStatusUp},
    System::{Performance::*, SystemInformation::*},
};

pub const HISTORY: usize = 60;
#[derive(Clone, Debug, Default)]
pub struct Sample {
    pub cpu: Option<f32>,
    pub gpu: Option<f32>,
    pub ram: Option<f32>,
}
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub cpu: Option<f32>,
    pub gpu: Option<f32>,
    pub ram_percent: Option<f32>,
    pub ram_used: u64,
    pub ram_total: u64,
    pub temperature_c: Option<f32>,
    pub temperature_label: String,
    pub gpu_status: String,
    pub upload_bps: Option<f64>,
    pub download_bps: Option<f64>,
    pub history: VecDeque<Sample>,
    pub sampled_at: Instant,
}
impl Default for Snapshot {
    fn default() -> Self {
        Self {
            cpu: None,
            gpu: None,
            ram_percent: None,
            ram_used: 0,
            ram_total: 0,
            temperature_c: None,
            temperature_label: "Sensor unavailable".into(),
            gpu_status: "Sampling…".into(),
            upload_bps: None,
            download_bps: None,
            history: VecDeque::new(),
            sampled_at: Instant::now(),
        }
    }
}
pub enum Command {
    Visible(bool),
    Economy(bool),
    Enable(bool),
    Stop,
}
pub struct Worker {
    pub tx: Sender<Command>,
    pub rx: Receiver<Snapshot>,
    join: Option<thread::JoinHandle<()>>,
}
impl Worker {
    pub fn start(hwnd: isize) -> Result<Self, String> {
        let (tx, commands) = mpsc::channel();
        let (out, rx) = mpsc::sync_channel(1);
        let join = thread::Builder::new()
            .name("Luma system monitor".into())
            .stack_size(512 * 1024)
            .spawn(move || {
                let mut sampler = Sampler::new();
                let mut visible = false;
                let mut economy = false;
                let mut enabled = true;
                loop {
                    if enabled {
                        let snapshot = sampler.sample();
                        if out.try_send(snapshot).is_ok() {
                            unsafe {
                                windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                                    hwnd as _,
                                    crate::WM_SYSTEM_MONITOR,
                                    0,
                                    0,
                                );
                            }
                        }
                    }
                    let wait = if !enabled {
                        Duration::from_secs(3600)
                    } else if visible {
                        Duration::from_secs(1)
                    } else {
                        Duration::from_secs(if economy { 15 } else { 5 })
                    };
                    match commands.recv_timeout(wait) {
                        Ok(Command::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Ok(Command::Visible(value)) => visible = value,
                        Ok(Command::Economy(value)) => economy = value,
                        Ok(Command::Enable(value)) => {
                            enabled = value;
                            if !enabled {
                                sampler.reset();
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            tx,
            rx,
            join: Some(join),
        })
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.tx.send(Command::Stop);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

#[derive(Default)]
struct Cpu {
    previous: Option<(u64, u64, u64)>,
}
impl Cpu {
    fn sample(&mut self, next: Option<(u64, u64, u64)>) -> Option<f32> {
        let Some(next) = next else {
            self.previous = None;
            return None;
        };
        let old = self.previous.replace(next)?;
        if next.0 < old.0 || next.1 < old.1 || next.2 < old.2 {
            return None;
        }
        let total = (next.1 - old.1) + (next.2 - old.2);
        let idle = next.0 - old.0;
        if total == 0 || idle > total {
            None
        } else {
            Some(((1.0 - idle as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as f32)
        }
    }
}
#[derive(Default)]
struct Traffic {
    previous: Option<(Instant, BTreeMap<u64, (u64, u64)>)>,
}
impl Traffic {
    fn sample(
        &mut self,
        next: Option<BTreeMap<u64, (u64, u64)>>,
        now: Instant,
    ) -> (Option<f64>, Option<f64>) {
        let Some(next) = next else {
            self.previous = None;
            return (None, None);
        };
        let Some((at, old)) = self.previous.replace((now, next.clone())) else {
            return (None, None);
        };
        let elapsed = now.saturating_duration_since(at).as_secs_f64();
        if elapsed <= 0.0 {
            return (None, None);
        }
        let (mut input, mut output, mut valid) = (0u64, 0u64, false);
        if next.is_empty() && old.is_empty() {
            return (Some(0.0), Some(0.0));
        }
        for (id, (rx, tx)) in next {
            if let Some((old_rx, old_tx)) = old.get(&id) {
                if rx >= *old_rx && tx >= *old_tx {
                    input = input.saturating_add(rx - old_rx);
                    output = output.saturating_add(tx - old_tx);
                    valid = true;
                }
            }
        }
        if valid {
            (Some(output as f64 / elapsed), Some(input as f64 / elapsed))
        } else {
            (None, None)
        }
    }
}
fn network_counters() -> Option<BTreeMap<u64, (u64, u64)>> {
    unsafe {
        let mut table = std::ptr::null_mut();
        if GetIfTable2(&mut table) != 0 || table.is_null() {
            return None;
        }
        let mut out = BTreeMap::new();
        let count = (*table).NumEntries as usize;
        if count <= 4096 {
            let rows = std::slice::from_raw_parts(
                std::ptr::addr_of!((*table).Table).cast::<MIB_IF_ROW2>(),
                count,
            );
            for row in rows {
                if row.OperStatus == IfOperStatusUp
                    && row.Type != IF_TYPE_SOFTWARE_LOOPBACK
                    && row.InterfaceAndOperStatusFlags._bitfield & 1 != 0
                {
                    out.insert(row.InterfaceLuid.Value, (row.InOctets, row.OutOctets));
                }
            }
        }
        FreeMibTable(table.cast());
        if count > 4096 {
            None
        } else {
            Some(out)
        }
    }
}
struct Counters {
    query: isize,
    gpu: isize,
    thermal: isize,
}
impl Counters {
    fn new() -> Self {
        unsafe {
            let mut c = Self {
                query: 0,
                gpu: 0,
                thermal: 0,
            };
            if PdhOpenQueryW(std::ptr::null(), 0, &mut c.query) == 0 {
                if PdhAddEnglishCounterW(
                    c.query,
                    crate::wide(r"\GPU Engine(*)\Utilization Percentage").as_ptr(),
                    0,
                    &mut c.gpu,
                ) != 0
                {
                    c.gpu = 0;
                }
                if PdhAddEnglishCounterW(
                    c.query,
                    crate::wide(r"\Thermal Zone Information(*)\Temperature").as_ptr(),
                    0,
                    &mut c.thermal,
                ) != 0
                {
                    c.thermal = 0;
                }
                PdhCollectQueryData(c.query);
            }
            c
        }
    }
    fn read(counter: isize) -> Vec<(String, f64)> {
        unsafe {
            if counter == 0 {
                return Vec::new();
            }
            let (mut bytes, mut count) = (0u32, 0u32);
            if PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut count,
                std::ptr::null_mut(),
            ) != PDH_MORE_DATA
                || bytes == 0
                || bytes > 4 * 1024 * 1024
            {
                return Vec::new();
            }
            // u64 backing storage supplies native alignment for both values and names.
            let mut storage = vec![0u64; (bytes as usize + 7) / 8];
            let ptr = storage.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut bytes, &mut count, ptr)
                != 0
            {
                return Vec::new();
            }
            if count as usize > bytes as usize / std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>()
            {
                return Vec::new();
            }
            let mut out = Vec::new();
            let start = storage.as_ptr() as usize;
            let end = start + bytes as usize;
            for item in std::slice::from_raw_parts(ptr, count as usize) {
                if item.FmtValue.CStatus > 1 || item.szName.is_null() {
                    continue;
                }
                let at = item.szName as usize;
                if at < start || at >= end || at % 2 != 0 {
                    continue;
                }
                let max = ((end - at) / 2).min(1024);
                let raw = std::slice::from_raw_parts(item.szName, max);
                let len = raw.iter().position(|v| *v == 0).unwrap_or(max);
                let value = item.FmtValue.Anonymous.doubleValue;
                if value.is_finite() {
                    out.push((String::from_utf16_lossy(&raw[..len]), value));
                }
            }
            out
        }
    }
    fn sample(&mut self) -> (Option<f32>, Option<(String, f32)>) {
        unsafe {
            if self.query == 0 || PdhCollectQueryData(self.query) != 0 {
                return (None, None);
            }
            let gpu = gpu_usage(Self::read(self.gpu));
            let temperature = Self::read(self.thermal)
                .into_iter()
                .filter_map(|(name, k)| {
                    let c = k - 273.15;
                    if (-20.0..=150.0).contains(&c) {
                        Some((name, c as f32))
                    } else {
                        None
                    }
                })
                .max_by(|a, b| a.1.total_cmp(&b.1));
            (gpu, temperature)
        }
    }
}
impl Drop for Counters {
    fn drop(&mut self) {
        if self.query != 0 {
            unsafe {
                PdhCloseQuery(self.query);
            }
        }
    }
}
fn gpu_usage(rows: Vec<(String, f64)>) -> Option<f32> {
    let mut engines: BTreeMap<String, f64> = BTreeMap::new();
    for (name, value) in rows {
        if !(0.0..=100.0).contains(&value) {
            continue;
        }
        let Some(start) = name.find("luid_") else {
            continue;
        };
        let end = name.find("_engtype_").unwrap_or(name.len());
        if end <= start {
            continue;
        }
        let key = name[start..end].to_owned();
        *engines.entry(key).or_default() += value;
    }
    engines
        .values()
        .copied()
        .reduce(f64::max)
        .map(|v| v.clamp(0.0, 100.0) as f32)
}
struct Sampler {
    cpu: Cpu,
    traffic: Traffic,
    counters: Counters,
    history: VecDeque<Sample>,
}
impl Sampler {
    fn new() -> Self {
        Self {
            cpu: Cpu::default(),
            traffic: Traffic::default(),
            counters: Counters::new(),
            history: VecDeque::new(),
        }
    }
    fn reset(&mut self) {
        self.cpu = Cpu::default();
        self.traffic = Traffic::default();
        self.history.clear();
    }
    fn sample(&mut self) -> Snapshot {
        let mut snapshot = Snapshot::default();
        snapshot.cpu = self.cpu.sample(crate::reactions::cpu_snapshot());
        unsafe {
            let mut memory: MEMORYSTATUSEX = std::mem::zeroed();
            memory.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
            if GlobalMemoryStatusEx(&mut memory) != 0 && memory.ullTotalPhys > 0 {
                snapshot.ram_total = memory.ullTotalPhys;
                snapshot.ram_used = memory.ullTotalPhys.saturating_sub(memory.ullAvailPhys);
                snapshot.ram_percent =
                    Some((snapshot.ram_used as f64 / snapshot.ram_total as f64 * 100.0) as f32);
            }
        }
        let (gpu, temp) = self.counters.sample();
        snapshot.gpu = gpu;
        snapshot.gpu_status = if gpu.is_some() {
            "Busiest GPU engine"
        } else {
            "Driver counter unavailable"
        }
        .into();
        if let Some((name, c)) = temp {
            snapshot.temperature_c = Some(c);
            snapshot.temperature_label = format!(
                "Thermal zone · {}",
                name.chars().take(32).collect::<String>()
            );
        }
        let (up, down) = self.traffic.sample(network_counters(), Instant::now());
        snapshot.upload_bps = up;
        snapshot.download_bps = down;
        self.history.push_back(Sample {
            cpu: snapshot.cpu,
            gpu: snapshot.gpu,
            ram: snapshot.ram_percent,
        });
        while self.history.len() > HISTORY {
            self.history.pop_front();
        }
        snapshot.history = self.history.clone();
        snapshot
    }
}
pub fn percent(value: Option<f32>) -> String {
    value
        .filter(|v| v.is_finite())
        .map(|v| format!("{v:.0}%"))
        .unwrap_or_else(|| "—".into())
}
pub fn rate(value: Option<f64>) -> String {
    match value {
        Some(v) if v.is_finite() && v >= 0.0 => {
            if v >= 1024.0 * 1024.0 {
                format!("{:.1} MB/s", v / 1048576.0)
            } else if v >= 1024.0 {
                format!("{:.1} KB/s", v / 1024.0)
            } else {
                format!("{v:.0} B/s")
            }
        }
        _ => "—".into(),
    }
}
pub fn integration_check() -> Result<Vec<String>, String> {
    let mut s = Sampler::new();
    s.sample();
    thread::sleep(Duration::from_millis(1050));
    let data = s.sample();
    if data.cpu.is_none() || data.ram_percent.is_none() || data.ram_total == 0 {
        return Err("CPU/RAM native sampling failed".into());
    }
    let mut results =
        vec!["PASS native CPU and physical RAM metrics are bounded and readable".into()];
    results.push(
        if data.gpu.is_some() {
            "PASS GPU Engine counters return real utilization"
        } else {
            "SKIP GPU Engine counters unavailable on this driver"
        }
        .into(),
    );
    results.push(
        if data.temperature_c.is_some() {
            "PASS available Windows thermal zone reports a validated Celsius value"
        } else {
            "SKIP temperature sensor not exposed by this device"
        }
        .into(),
    );
    if data.upload_bps.is_some() && data.download_bps.is_some() {
        results.push("PASS active adapter byte deltas produce upload/download rates".into());
    } else {
        results.push("SKIP network rate awaiting a stable hardware-adapter baseline".into());
    }
    Ok(results)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cpu_deltas_reject_resets_and_empty_samples() {
        let mut c = Cpu::default();
        assert_eq!(c.sample(Some((100, 300, 200))), None);
        assert_eq!(c.sample(Some((150, 400, 300))), Some(75.0));
        assert_eq!(c.sample(Some((0, 0, 0))), None);
        assert_eq!(c.sample(None), None);
    }
    #[test]
    fn traffic_uses_elapsed_time_and_ignores_new_or_reset_adapters() {
        let mut t = Traffic::default();
        let n = Instant::now();
        assert_eq!(
            t.sample(Some(BTreeMap::from([(1, (100, 200))])), n),
            (None, None)
        );
        assert_eq!(
            t.sample(
                Some(BTreeMap::from([(1, (500, 400)), (2, (10000, 20000))])),
                n + Duration::from_secs(2)
            ),
            (Some(100.0), Some(200.0))
        );
        assert_eq!(
            t.sample(
                Some(BTreeMap::from([(1, (0, 0))])),
                n + Duration::from_secs(3)
            ),
            (None, None)
        );
    }
    #[test]
    fn gpu_uses_busiest_engine_instead_of_adding_engine_percentages() {
        assert_eq!(
            gpu_usage(vec![
                ("pid_1_luid_a_phys_0_eng_0_engtype_3D".into(), 40.0),
                ("pid_2_luid_a_phys_0_eng_0_engtype_3D".into(), 25.0),
                ("pid_1_luid_a_phys_0_eng_1_engtype_Copy".into(), 50.0)
            ]),
            Some(65.0)
        );
        assert_eq!(gpu_usage(Vec::new()), None);
        assert_eq!(rate(None), "—");
    }
}
