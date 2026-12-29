//! Single-instance scratch space. JS only holds views between synchronous
//! calls and copies the result out after all Rust allocations have finished.
use super::*;
use std::cell::RefCell;

#[derive(Default)]
struct Batch {
    xy: Vec<f64>,
    offsets: Vec<u32>,
    result: Vec<f64>,
}

thread_local! { static BATCH: RefCell<Batch> = RefCell::default(); }

#[no_mangle]
pub extern "C" fn prepare(coords: usize, offsets: usize) -> u32 {
    BATCH.with_borrow_mut(|b| {
        b.xy.clear();
        b.offsets.clear();
        b.result = Vec::new();
        if b.xy.try_reserve_exact(coords).is_err() || b.offsets.try_reserve_exact(offsets).is_err()
        {
            return AreaError::Capacity as u32;
        }
        b.xy.resize(coords, 0.0);
        b.offsets.resize(offsets, 0);
        0
    })
}

#[no_mangle]
pub extern "C" fn xy_ptr() -> *mut f64 {
    BATCH.with_borrow_mut(|b| b.xy.as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn offsets_ptr() -> *mut u32 {
    BATCH.with_borrow_mut(|b| b.offsets.as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const f64 {
    BATCH.with_borrow(|b| b.result.as_ptr())
}

#[no_mangle]
pub extern "C" fn areas() -> u32 {
    BATCH.with_borrow_mut(|b| match signed_double_areas(&b.xy, &b.offsets) {
        Ok(values) => {
            b.result = values;
            0
        }
        Err(e) => e as u32,
    })
}

#[no_mangle]
pub extern "C" fn round(x: f64) -> f64 {
    js_round(x)
}
#[no_mangle]
pub extern "C" fn min(a: f64, b: f64) -> f64 {
    js_min(a, b)
}
#[no_mangle]
pub extern "C" fn max(a: f64, b: f64) -> f64 {
    js_max(a, b)
}
#[no_mangle]
pub extern "C" fn hypot(x: f64, y: f64, z: f64) -> f64 {
    hypot3(x, y, z)
}
