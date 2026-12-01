//! Untraced cost of the same prepared transition called by ordinary V4 chat.
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    error::Error,
    fs,
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};

struct Allocator;
static CALLS: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static ALLOCATOR: Allocator = Allocator;
unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        CALLS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, size) }
    }
}

#[derive(Deserialize)]
struct Trace {
    prefix: Vec<u16>,
    emitted: Vec<u16>,
}
#[derive(Deserialize)]
struct Fixture {
    case: String,
    physical: Trace,
}
fn pinned(path: &str, expected: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let bytes = fs::read(path)?;
    if format!("{:x}", Sha256::digest(&bytes)) != expected {
        return Err("input hash mismatch".into());
    }
    Ok(bytes)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [checkpoint, traces, case] = args.as_slice() else {
        return Err("usage: v4-serving-cost CHECKPOINT ENGINEERING_TRACES CASE".into());
    };
    if !matches!(case.as_str(), "single.cap8" | "history.cap8") {
        return Err("unregistered serving-cost fixture".into());
    }
    let fixtures: Vec<Fixture> = serde_json::from_slice(&pinned(
        traces,
        "657ff50a3bd1a63e52070e3acbed7d6ef38bb4ed6c2d83fa3846f1e6390269cd",
    )?)?;
    let trace = fixtures
        .into_iter()
        .find(|r| r.case == *case)
        .ok_or("missing fixture")?
        .physical;
    let start = Instant::now();
    let bytes = pinned(
        checkpoint,
        "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8",
    )?;
    let model = ButterflyV4Model::from_bytes(&bytes)?;
    let prepared = ButterflyV4Prepared::from_model(&model)?;
    drop(model);
    drop(bytes);
    let load_ns = start.elapsed().as_nanos();
    let mut session = prepared.new_session();
    let start = Instant::now();
    let mut next = 0;
    for &id in &trace.prefix {
        next = prepared.step_greedy(id, &mut session)?;
    }
    let prefill_ns = start.elapsed().as_nanos();
    let mut content = [0u16; 128];
    let mut committed = 0;
    let start = Instant::now();
    let before = CALLS.load(Ordering::Relaxed);
    while next > 1 && committed < content.len() {
        content[committed] = next;
        committed += 1;
        next = prepared.step_greedy(next, &mut session)?;
    }
    let allocation_calls = CALLS.load(Ordering::Relaxed) - before;
    let decode_ns = start.elapsed().as_nanos();
    if trace.emitted.len() != 8 || !content[..committed].starts_with(&trace.emitted) {
        return Err("first eight tokens differ from physical fixture".into());
    }
    let stop = if committed == content.len() {
        "cap"
    } else if next == 1 {
        "eos"
    } else {
        "invalid_bos"
    };
    println!(
        "{}",
        json!({
            "case":case,"prefix_tokens":trace.prefix.len(),"committed":committed,"stop":stop,
            "load_prepare_ns":load_ns,"prefill_ns":prefill_ns,"decode_ns":decode_ns,
            "steady_alloc_and_realloc_calls":allocation_calls,"verified_physical_ids":8
        })
    );
    Ok(())
}
