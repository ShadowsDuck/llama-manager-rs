use std::sync::{Arc, Mutex};
use std::time::Duration;

use sysinfo::System;

#[cfg(windows)]
use super::gpu_monitor::GpuSampler;

#[derive(Clone, Debug, Default)]
pub struct HardwareLive {
    pub cpu_percent: Option<f32>,
    pub ram_used: Option<u64>,
    pub ram_total: Option<u64>,
    pub gpu_percent: Option<f32>,
    pub vram_used: Option<u64>,
    pub llama_vram: Option<u64>,
}

pub fn start(llama_pids: Arc<Mutex<Vec<u32>>>) -> Arc<Mutex<HardwareLive>> {
    let live = Arc::new(Mutex::new(HardwareLive::default()));
    let output = live.clone();

    std::thread::spawn(move || {
        let mut system = System::new();
        system.refresh_cpu_usage();
        system.refresh_memory();

        #[cfg(windows)]
        let gpu = GpuSampler::new();

        loop {
            std::thread::sleep(Duration::from_secs(1));
            system.refresh_cpu_usage();
            system.refresh_memory();

            let pids = llama_pids
                .lock()
                .map(|pids| pids.clone())
                .unwrap_or_default();

            #[cfg(windows)]
            let gpu_sample = gpu.sample(&pids);
            #[cfg(not(windows))]
            let gpu_sample = ();

            if let Ok(mut slot) = output.lock() {
                slot.cpu_percent = Some(system.global_cpu_usage());
                slot.ram_used = Some(system.used_memory());
                slot.ram_total = Some(system.total_memory());
                #[cfg(windows)]
                {
                    slot.gpu_percent = gpu_sample.util_percent;
                    slot.vram_used = gpu_sample.vram_used;
                    slot.llama_vram = gpu_sample.process_vram;
                }
                #[cfg(not(windows))]
                {
                    let _ = gpu_sample;
                    slot.gpu_percent = None;
                    slot.vram_used = None;
                    slot.llama_vram = None;
                }
            }
        }
    });

    live
}
