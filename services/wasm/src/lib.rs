//! Browser build of Rustorizer.
//!
//! A tiny dependency-free C ABI (no wasm-bindgen, so no extra CLI/glue is
//! required and the `.wasm` can be inlined into a single HTML file).
//!
//! Protocol, all strings are UTF-8 JSON:
//! 1. `alloc(len)` a buffer in wasm memory and copy the input into it.
//! 2. Call `vectorize` / `palettes` / `version`. They return the status
//!    (0 = ok, 1 = error); the payload is then at `result_ptr()`/`result_len()`.
//!    On error the payload is `{"error": "..."}`.
//! 3. `dealloc` the input buffers.
//!
//! JSON shapes are identical to the HTTP API (`/v1/vectorize`, `/v1/palettes`).

use std::cell::RefCell;

use serde::Deserialize;
use vector_core::color::Rgb8;
use vector_core::config::VectorizeConfig;
use vector_core::{suggest_palette_candidates_bytes, vectorize_bytes};

thread_local! {
    static RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn set_result(bytes: Vec<u8>) {
    RESULT.with(|r| *r.borrow_mut() = bytes);
}

fn fail(msg: impl std::fmt::Display) -> u32 {
    set_result(serde_json::json!({ "error": msg.to_string() }).to_string().into_bytes());
    1
}

fn ok(bytes: Vec<u8>) -> u32 {
    set_result(bytes);
    0
}

/// # Safety
/// `ptr..ptr+len` must be a buffer previously returned by `alloc`.
unsafe fn input<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(ptr, len)
    }
}

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let ptr = v.as_mut_ptr();
    std::mem::forget(v);
    ptr
}

/// # Safety
/// `ptr`/`len` must match a previous `alloc(len)` call.
#[no_mangle]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(ptr, 0, len.max(1)));
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    RESULT.with(|r| r.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn result_len() -> usize {
    RESULT.with(|r| r.borrow().len())
}

#[no_mangle]
pub extern "C" fn version() -> u32 {
    ok(env!("CARGO_PKG_VERSION").as_bytes().to_vec())
}

/// Options object: same fields as the API (`VectorizeConfig`), extra keys such
/// as `format` are ignored.
///
/// # Safety
/// Pointers must come from `alloc` with at least the given lengths.
#[no_mangle]
pub unsafe extern "C" fn vectorize(img_ptr: *const u8, img_len: usize, opt_ptr: *const u8, opt_len: usize) -> u32 {
    let opts = input(opt_ptr, opt_len);
    let cfg: VectorizeConfig = if opts.is_empty() {
        VectorizeConfig::default()
    } else {
        match serde_json::from_slice(opts) {
            Ok(c) => c,
            Err(e) => return fail(format!("invalid options JSON: {e}")),
        }
    };
    match vectorize_bytes(input(img_ptr, img_len), &cfg) {
        Ok(res) => match serde_json::to_vec(&res) {
            Ok(b) => ok(b),
            Err(e) => fail(e),
        },
        Err(e) => fail(e),
    }
}

#[derive(Deserialize)]
struct Counts(Vec<usize>);

/// `counts_json` is a JSON array like `[2,4,8]`; returns `{"palettes": [[Rgb8...]...]}`.
///
/// # Safety
/// Pointers must come from `alloc` with at least the given lengths.
#[no_mangle]
pub unsafe extern "C" fn palettes(img_ptr: *const u8, img_len: usize, cnt_ptr: *const u8, cnt_len: usize) -> u32 {
    let counts: Vec<usize> = match serde_json::from_slice::<Counts>(input(cnt_ptr, cnt_len)) {
        Ok(c) => c.0,
        Err(e) => return fail(format!("invalid counts JSON: {e}")),
    };
    let res: Result<Vec<Vec<Rgb8>>, _> = suggest_palette_candidates_bytes(input(img_ptr, img_len), &counts);
    match res {
        Ok(p) => ok(serde_json::json!({ "palettes": p }).to_string().into_bytes()),
        Err(e) => fail(e),
    }
}
