// CPU / RAM / Disk / GPU / network sampling for the System and Home tabs.
//
// Pull, not push: the frontend polls `get_system_stats` once a second
// only while a widget that shows these numbers is mounted (i.e. the panel
// is expanded on Home or System). When the island is collapsed nothing
// polls, so this module costs exactly zero CPU at idle — a push-based
// background sampler would have to run forever to be ready.
//
// GPU utilization comes from the same PDH counter Task Manager uses
// ("GPU Engine(*)\Utilization Percentage"), summed over 3D-engine
// instances. That counter is per-process-per-engine, so summing the 3D
// engine rows gives whole-GPU 3D load; it's an approximation on
// multi-GPU systems (both GPUs' 3D engines add up), capped at 100.

use serde::Serialize;
use std::sync::Mutex;
use std::time::Instant;
use sysinfo::{Disks, Networks, System};
use windows::core::w;
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_MORE_DATA,
};

struct GpuQuery {
    query: isize,
    counter: isize,
}

impl GpuQuery {
    fn open() -> Option<Self> {
        unsafe {
            let mut query = 0isize;
            if PdhOpenQueryW(None, 0, &mut query) != 0 {
                return None;
            }
            let mut counter = 0isize;
            if PdhAddEnglishCounterW(
                query,
                w!("\\GPU Engine(*)\\Utilization Percentage"),
                0,
                &mut counter,
            ) != 0
            {
                PdhCloseQuery(query);
                return None;
            }
            // Rate counters need two samples; prime the first one now.
            PdhCollectQueryData(query);
            Some(Self { query, counter })
        }
    }

    fn sample(&self) -> Option<f32> {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            let mut size = 0u32;
            let mut count = 0u32;
            let status = PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                None,
            );
            if status != PDH_MORE_DATA || size == 0 {
                return None;
            }
            // u64-aligned backing buffer: the items contain f64s.
            let mut buf = vec![0u64; (size as usize).div_ceil(8)];
            let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                Some(items),
            ) != 0
            {
                return None;
            }
            let items = std::slice::from_raw_parts(items, count as usize);
            let mut total = 0.0f64;
            for item in items {
                if item.FmtValue.CStatus != 0 {
                    continue;
                }
                let name = item.szName.to_string().unwrap_or_default();
                if name.contains("engtype_3D") {
                    total += item.FmtValue.Anonymous.doubleValue;
                }
            }
            Some(total.clamp(0.0, 100.0) as f32)
        }
    }
}

impl Drop for GpuQuery {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}

struct Inner {
    sys: System,
    disks: Disks,
    networks: Networks,
    gpu: Option<GpuQuery>,
    last_net: Instant,
}

// PDH handles are plain process-wide handles, safe to use from whichever
// thread holds the mutex.
unsafe impl Send for Inner {}

pub struct SystemMonitor(Mutex<Option<Inner>>);

impl SystemMonitor {
    pub fn new() -> Self {
        // Built lazily on the first poll so app startup doesn't pay for
        // enumerating disks/networks/PDH instances.
        Self(Mutex::new(None))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStats {
    cpu: f32,
    mem_used: u64,
    mem_total: u64,
    disk_used: u64,
    disk_total: u64,
    gpu: Option<f32>,
    net_rx: f64, // bytes per second
    net_tx: f64,
}

#[tauri::command]
pub fn get_system_stats(state: tauri::State<SystemMonitor>) -> SystemStats {
    let mut guard = state.0.lock().unwrap();
    let inner = guard.get_or_insert_with(|| {
        let mut sys = System::new();
        sys.refresh_cpu_usage();
        Inner {
            sys,
            disks: Disks::new_with_refreshed_list(),
            networks: Networks::new_with_refreshed_list(),
            gpu: GpuQuery::open(),
            last_net: Instant::now(),
        }
    });

    inner.sys.refresh_cpu_usage();
    inner.sys.refresh_memory();
    inner.disks.refresh(true);
    inner.networks.refresh(true);

    let elapsed = inner.last_net.elapsed().as_secs_f64().max(0.001);
    inner.last_net = Instant::now();
    let (rx, tx) = inner
        .networks
        .iter()
        .fold((0u64, 0u64), |(rx, tx), (_, n)| (rx + n.received(), tx + n.transmitted()));

    // System drive only: summing every mounted volume (USB sticks,
    // network shares) makes the "Disk" ring meaningless.
    let system_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    let (disk_used, disk_total) = inner
        .disks
        .iter()
        .find(|d| {
            d.mount_point()
                .to_string_lossy()
                .to_ascii_uppercase()
                .starts_with(&system_drive.to_ascii_uppercase())
        })
        .map(|d| (d.total_space() - d.available_space(), d.total_space()))
        .unwrap_or((0, 0));

    SystemStats {
        cpu: inner.sys.global_cpu_usage(),
        mem_used: inner.sys.used_memory(),
        mem_total: inner.sys.total_memory(),
        disk_used,
        disk_total,
        gpu: inner.gpu.as_ref().and_then(|g| g.sample()),
        net_rx: rx as f64 / elapsed,
        net_tx: tx as f64 / elapsed,
    }
}
