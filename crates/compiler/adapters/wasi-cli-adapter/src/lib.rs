//! Deterministic `#![no_std]` WASI CLI Preview 2 (`wasi:cli/run@0.2.0`) adapter template
//! for Wasma (`WI-036`).
//!
//! Imports ONLY `wasi:cli/environment`, `wasi:cli/stdout`, `wasi:io/streams`, and the composed
//! `wasma_business` pure business core module (`eval`, `arity`).

#![no_std]

extern crate alloc;

use alloc::format;
use alloc::vec::Vec;

#[global_allocator]
static ALLOC: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}

#[link(wasm_import_module = "wasma_business")]
extern "C" {
    fn eval(arity: i32, a0: i32, a1: i32, a2: i32, a3: i32) -> i32;
    fn arity() -> i32;
}

#[no_mangle]
pub unsafe extern "C" fn memcpy(dest: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    let mut i = 0;
    while i < n {
        *dest.add(i) = *src.add(i);
        i += 1;
    }
    dest
}

#[no_mangle]
pub unsafe extern "C" fn memmove(dest: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    if (dest as usize) < (src as usize) {
        let mut i = 0;
        while i < n {
            *dest.add(i) = *src.add(i);
            i += 1;
        }
    } else {
        let mut i = n;
        while i > 0 {
            i -= 1;
            *dest.add(i) = *src.add(i);
        }
    }
    dest
}

#[no_mangle]
pub unsafe extern "C" fn memset(dest: *mut u8, c: i32, n: usize) -> *mut u8 {
    let mut i = 0;
    while i < n {
        *dest.add(i) = c as u8;
        i += 1;
    }
    dest
}

#[no_mangle]
pub unsafe extern "C" fn memcmp(s1: *const u8, s2: *const u8, n: usize) -> i32 {
    let mut i = 0;
    while i < n {
        let a = *s1.add(i);
        let b = *s2.add(i);
        if a != b {
            return i32::from(a) - i32::from(b);
        }
        i += 1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn bcmp(s1: *const u8, s2: *const u8, n: usize) -> i32 {
    memcmp(s1, s2, n)
}

#[no_mangle]
pub unsafe extern "C" fn cabi_realloc(
    old_ptr: *mut u8,
    old_len: usize,
    align: usize,
    new_len: usize,
) -> *mut u8 {
    if new_len == 0 {
        return align as *mut u8;
    }
    let ptr = if old_len == 0 {
        let layout = core::alloc::Layout::from_size_align_unchecked(new_len, align);
        alloc::alloc::alloc(layout)
    } else {
        let old_layout = core::alloc::Layout::from_size_align_unchecked(old_len, align);
        alloc::alloc::realloc(old_ptr, old_layout, new_len)
    };
    if ptr.is_null() {
        core::arch::wasm32::unreachable();
    }
    ptr
}

struct WasmaCliAdapter;

wasi::cli::command::export!(WasmaCliAdapter);

impl wasi::exports::cli::run::Guest for WasmaCliAdapter {
    fn run() -> Result<(), ()> {
        let raw_args = wasi::cli::environment::get_arguments();
        let expected = unsafe { arity() }.max(0) as usize;
        let mut parsed = Vec::new();
        for arg in raw_args.iter().skip(1) {
            if let Ok(n) = arg.trim().parse::<i32>() {
                parsed.push(n);
            }
        }
        if parsed.len() < expected {
            let err_stream = wasi::cli::stderr::get_stderr();
            let msg = format!(
                "error: expected {} integer argument(s), got {}\n",
                expected,
                parsed.len()
            );
            let _ = err_stream.blocking_write_and_flush(msg.as_bytes());
            return Err(());
        }
        let a0 = parsed.first().copied().unwrap_or(0);
        let a1 = parsed.get(1).copied().unwrap_or(0);
        let a2 = parsed.get(2).copied().unwrap_or(0);
        let a3 = parsed.get(3).copied().unwrap_or(0);
        let result = unsafe { eval(expected as i32, a0, a1, a2, a3) };
        let out_stream = wasi::cli::stdout::get_stdout();
        let line = format!("{result}\n");
        let _ = out_stream.blocking_write_and_flush(line.as_bytes());
        Ok(())
    }
}
