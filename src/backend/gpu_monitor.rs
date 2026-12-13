use std::mem::size_of;
use std::ptr;

use windows_sys::Win32::System::Performance::{
    PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY,
    PDH_INSUFFICIENT_BUFFER, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery,
    PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};

#[derive(Clone, Copy, Debug, Default)]
pub struct GpuSample {
    pub util_percent: Option<f32>,
    pub vram_used: Option<u64>,
    pub process_vram: Option<u64>,
}

struct Counter {
    handle: PDH_HCOUNTER,
    available: bool,
}

impl Counter {
    fn add(query: PDH_HQUERY, path: &str) -> Self {
        let wide = wide_str(path);
        let mut handle: PDH_HCOUNTER = ptr::null_mut();
        let status = unsafe { PdhAddEnglishCounterW(query, wide.as_ptr(), 0, &mut handle) };
        Self {
            handle,
            available: status == 0 && !handle.is_null(),
        }
    }

    fn values(&self) -> Vec<(String, f64)> {
        if !self.available {
            return Vec::new();
        }
        let mut size = 0u32;
        let mut count = 0u32;
        let status = unsafe {
            PdhGetFormattedCounterArrayW(
                self.handle,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                ptr::null_mut(),
            )
        };
        if status != PDH_MORE_DATA && status != PDH_INSUFFICIENT_BUFFER {
            return Vec::new();
        }
        if size == 0 {
            return Vec::new();
        }

        let capacity = (size as usize / size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>()) + 1;
        let mut items = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); capacity];
        let status = unsafe {
            PdhGetFormattedCounterArrayW(
                self.handle,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                items.as_mut_ptr(),
            )
        };
        if status != 0 {
            return Vec::new();
        }

        items.truncate((count as usize).min(items.len()));
        let mut out = Vec::with_capacity(items.len());
        for item in items {
            if item.FmtValue.CStatus != PDH_CSTATUS_VALID_DATA {
                continue;
            }
            let value = unsafe { item.FmtValue.Anonymous.doubleValue };
            out.push((pwstr_to_string(item.szName), value));
        }
        out
    }
}

pub struct GpuSampler {
    query: PDH_HQUERY,
    util: Counter,
    adapter_memory: Counter,
    process_memory: Counter,
}

impl GpuSampler {
    pub fn new() -> Self {
        let mut query: PDH_HQUERY = ptr::null_mut();
        let status = unsafe { PdhOpenQueryW(ptr::null(), 0, &mut query) };
        if status != 0 || query.is_null() {
            return Self {
                query: ptr::null_mut(),
                util: Counter {
                    handle: ptr::null_mut(),
                    available: false,
                },
                adapter_memory: Counter {
                    handle: ptr::null_mut(),
                    available: false,
                },
                process_memory: Counter {
                    handle: ptr::null_mut(),
                    available: false,
                },
            };
        }

        let sampler = Self {
            query,
            util: Counter::add(query, r"\GPU Engine(*)\Utilization Percentage"),
            adapter_memory: Counter::add(query, r"\GPU Adapter Memory(*)\Dedicated Usage"),
            process_memory: Counter::add(query, r"\GPU Process Memory(*)\Dedicated Usage"),
        };
        // PDH rate counters need an initial collection before the first read.
        unsafe {
            PdhCollectQueryData(query);
        }
        sampler
    }

    pub fn sample(&self, process_ids: &[u32]) -> GpuSample {
        if self.query.is_null() {
            return GpuSample::default();
        }
        unsafe {
            PdhCollectQueryData(self.query);
        }

        let mut util_sum = 0.0f64;
        let mut util_seen = false;
        for (name, value) in self.util.values() {
            if name.to_ascii_lowercase().contains("engtype_3d") {
                util_sum += value.max(0.0);
                util_seen = true;
            }
        }
        let util_percent = util_seen.then(|| util_sum.clamp(0.0, 100.0) as f32);

        let vram_used = sum_values(self.adapter_memory.values()).map(|bytes| bytes as u64);

        let process_vram = if process_ids.is_empty() {
            None
        } else {
            let needles: Vec<String> = process_ids
                .iter()
                .map(|pid| format!("pid_{pid}_"))
                .collect();
            let matched: Vec<(String, f64)> = self
                .process_memory
                .values()
                .into_iter()
                .filter(|(name, _)| needles.iter().any(|needle| name.contains(needle)))
                .collect();
            sum_values(matched).map(|bytes| bytes as u64)
        };

        GpuSample {
            util_percent,
            vram_used,
            process_vram,
        }
    }
}

impl Drop for GpuSampler {
    fn drop(&mut self) {
        if !self.query.is_null() {
            unsafe {
                PdhCloseQuery(self.query);
            }
        }
    }
}

fn sum_values(values: Vec<(String, f64)>) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    Some(values.into_iter().map(|(_, v)| v.max(0.0)).sum())
}

fn wide_str(value: &str) -> Vec<u16> {
    let mut wide: Vec<u16> = value.encode_utf16().collect();
    wide.push(0);
    wide
}

fn pwstr_to_string(value: *mut u16) -> String {
    if value.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    unsafe {
        while *value.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(value, len))
    }
}
