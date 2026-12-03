//! Measurement primitives of the throwaway harness (docs/plans/0009):
//! a counting global allocator, the instruction counter of macOS, and the
//! statistics the report prints. Throwaway: never a dependency of the game.

pub mod world_setup;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// Counts every allocation of the process. Counts are process-wide: a
/// benchmark that measures one thread runs no other.
pub struct Counting;

static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
static ALLOCATED_BYTES: AtomicU64 = AtomicU64::new(0);
static LIVE_BYTES: AtomicI64 = AtomicI64::new(0);
static PEAK_LIVE_BYTES: AtomicI64 = AtomicI64::new(0);

fn grew(bytes: usize) {
    let bytes = bytes as i64;
    let live = LIVE_BYTES.fetch_add(bytes, Relaxed) + bytes;
    PEAK_LIVE_BYTES.fetch_max(live, Relaxed);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Relaxed);
        ALLOCATED_BYTES.fetch_add(layout.size() as u64, Relaxed);
        grew(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Relaxed);
        ALLOCATED_BYTES.fetch_add(layout.size() as u64, Relaxed);
        grew(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE_BYTES.fetch_sub(layout.size() as i64, Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Relaxed);
        ALLOCATED_BYTES.fetch_add(new_size as u64, Relaxed);
        LIVE_BYTES.fetch_sub(layout.size() as i64, Relaxed);
        grew(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Allocator counters at one moment.
#[derive(Clone, Copy, Debug, Default)]
pub struct Heap {
    pub allocations: u64,
    pub allocated_bytes: u64,
    pub live_bytes: i64,
}

pub fn heap() -> Heap {
    Heap {
        allocations: ALLOCATIONS.load(Relaxed),
        allocated_bytes: ALLOCATED_BYTES.load(Relaxed),
        live_bytes: LIVE_BYTES.load(Relaxed),
    }
}

/// Resets the peak of live bytes to the live bytes now.
pub fn reset_peak() {
    PEAK_LIVE_BYTES.store(LIVE_BYTES.load(Relaxed), Relaxed);
}

pub fn peak_live_bytes() -> i64 {
    PEAK_LIVE_BYTES.load(Relaxed)
}

#[repr(C)]
struct RusageInfoV4 {
    uuid: [u8; 16],
    /// `ri_user_time` to `ri_runnable_time` of `<sys/resource.h>`.
    fields: [u64; 35],
}

const RUSAGE_INFO_V4: i32 = 4;
const INSTRUCTIONS: usize = 29;
const CYCLES: usize = 30;
const PHYS_FOOTPRINT: usize = 7;

unsafe extern "C" {
    fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut RusageInfoV4) -> i32;
    fn getpid() -> i32;
}

/// Process counters of the kernel: retired instructions and cycles (Apple
/// Silicon PMCs, all threads of the process), and the physical footprint.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cpu {
    pub instructions: u64,
    pub cycles: u64,
    pub footprint: u64,
}

pub fn cpu() -> Cpu {
    let mut info = RusageInfoV4 {
        uuid: [0; 16],
        fields: [0; 35],
    };
    let status = unsafe { proc_pid_rusage(getpid(), RUSAGE_INFO_V4, &mut info) };
    assert_eq!(status, 0, "proc_pid_rusage failed");
    Cpu {
        instructions: info.fields[INSTRUCTIONS],
        cycles: info.fields[CYCLES],
        footprint: info.fields[PHYS_FOOTPRINT],
    }
}

/// What one measured section cost.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cost {
    pub nanos: u128,
    pub instructions: u64,
    pub cycles: u64,
    pub allocations: u64,
    pub allocated_bytes: u64,
}

/// Runs `section` once and returns its cost with its result.
pub fn measure<R>(section: impl FnOnce() -> R) -> (Cost, R) {
    let heap_before = heap();
    let cpu_before = cpu();
    let start = Instant::now();
    let result = std::hint::black_box(section());
    let nanos = start.elapsed().as_nanos();
    let cpu_after = cpu();
    let heap_after = heap();
    (
        Cost {
            nanos,
            instructions: cpu_after.instructions - cpu_before.instructions,
            cycles: cpu_after.cycles - cpu_before.cycles,
            allocations: heap_after.allocations - heap_before.allocations,
            allocated_bytes: heap_after.allocated_bytes - heap_before.allocated_bytes,
        },
        result,
    )
}

/// Median, minimum and maximum of `values`.
pub fn spread(values: &[f64]) -> (f64, f64, f64) {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    let median = if n % 2 == 1 {
        sorted[n / 2]
    } else {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    };
    (median, sorted[0], sorted[n - 1])
}

/// The least-squares slope of log(y) against log(x): the exponent `k` of
/// `y ~ x^k`.
pub fn growth_exponent(points: &[(f64, f64)]) -> f64 {
    let logs: Vec<(f64, f64)> = points.iter().map(|&(x, y)| (x.ln(), y.ln())).collect();
    let n = logs.len() as f64;
    let mean_x = logs.iter().map(|p| p.0).sum::<f64>() / n;
    let mean_y = logs.iter().map(|p| p.1).sum::<f64>() / n;
    let covariance: f64 = logs.iter().map(|p| (p.0 - mean_x) * (p.1 - mean_y)).sum();
    let variance: f64 = logs.iter().map(|p| (p.0 - mean_x).powi(2)).sum();
    covariance / variance
}

/// A deterministic generator for setups only (positions): never a draw of
/// the simulation.
pub struct SplitMix(pub u64);

impl SplitMix {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// The machine load, for the header of every result file.
pub fn load_average() -> String {
    std::process::Command::new("sysctl")
        .args(["-n", "vm.loadavg"])
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .unwrap_or_default()
}
