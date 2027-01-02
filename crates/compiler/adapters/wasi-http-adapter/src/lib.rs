//! Deterministic `#![no_std]` WASI HTTP Preview 2 (`wasi:http/incoming-handler@0.2.0`) adapter
//! template for Wasma (`WI-036`).
//!
//! Imports ONLY `wasi:http/types`, `wasi:io/*`, and the composed `wasma_business` pure business
//! core module (`eval`, `arity`). Zero filesystem, zero env, zero sockets, zero LLM.

#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use wasi::http::types::{
    Fields, IncomingRequest, OutgoingBody, OutgoingResponse, ResponseOutparam,
};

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

/// Extracts up to 4 signed 32-bit integers from JSON body (`[2000, 5]` or `{"a": 2000, "b": 5}`),
/// query string (`?a=2000&b=5`), or numeric path segments (`/discount/2000/5`).
fn extract_i32_args(body: &[u8], path_with_query: &str) -> Vec<i32> {
    let mut out = Vec::new();
    if !body.is_empty() {
        parse_ints_from_json(body, &mut out);
        if !out.is_empty() {
            return out;
        }
    }
    if let Some((_, qs)) = path_with_query.split_once('?') {
        for pair in qs.split('&') {
            if let Some((_, val)) = pair.split_once('=') {
                if let Ok(n) = val.trim().parse::<i32>() {
                    out.push(n);
                }
            }
        }
        if !out.is_empty() {
            return out;
        }
    }
    let clean_path = path_with_query.split('?').next().unwrap_or(path_with_query);
    for seg in clean_path.split('/') {
        if let Ok(n) = seg.trim().parse::<i32>() {
            out.push(n);
        }
    }
    out
}

fn parse_ints_from_json(bytes: &[u8], out: &mut Vec<i32>) {
    let mut i = 0;
    let mut in_string = false;
    while i < bytes.len() && out.len() < 4 {
        let b = bytes[i];
        if b == b'"' {
            in_string = !in_string;
            i += 1;
            continue;
        }
        if in_string {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        if b == b'-' || b.is_ascii_digit() {
            let start = i;
            if b == b'-' {
                i += 1;
            }
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if let Ok(s) = core::str::from_utf8(&bytes[start..i]) {
                if let Ok(n) = s.parse::<i32>() {
                    out.push(n);
                }
            }
            continue;
        }
        i += 1;
    }
}

struct WasmaHttpAdapter;

wasi::http::proxy::export!(WasmaHttpAdapter);

impl wasi::exports::http::incoming_handler::Guest for WasmaHttpAdapter {
    fn handle(request: IncomingRequest, response_out: ResponseOutparam) {
        let path_with_query = request
            .path_with_query()
            .unwrap_or_else(|| String::from("/"));

        let mut req_body = Vec::new();
        if let Ok(incoming_body) = request.consume() {
            if let Ok(stream) = incoming_body.stream() {
                while let Ok(chunk) = stream.blocking_read(4096) {
                    if chunk.is_empty() {
                        break;
                    }
                    req_body.extend_from_slice(&chunk);
                }
                drop(stream);
            }
            let _ = wasi::http::types::IncomingBody::finish(incoming_body);
        }

        let expected = unsafe { arity() }.max(0) as usize;
        let args = extract_i32_args(&req_body, &path_with_query);

        let (status, payload) = if args.len() < expected {
            (
                400u16,
                format!(
                    "{{\"error\":\"E_INVALID_REQUEST_ARGS\",\"expected\":{expected},\"got\":{}}}",
                    args.len()
                ),
            )
        } else {
            let a0 = args.first().copied().unwrap_or(0);
            let a1 = args.get(1).copied().unwrap_or(0);
            let a2 = args.get(2).copied().unwrap_or(0);
            let a3 = args.get(3).copied().unwrap_or(0);
            let result = unsafe { eval(expected as i32, a0, a1, a2, a3) };
            (200u16, format!("{{\"result\":{result}}}"))
        };

        let resp_headers = Fields::new();
        let _ = resp_headers.append(&String::from("content-type"), &b"application/json".to_vec());
        let _ = resp_headers.append(&String::from("x-wasma-adapter"), &b"wasi-http".to_vec());

        let response = OutgoingResponse::new(resp_headers);
        let _ = response.set_status_code(status);

        let outgoing_body = response.body().expect("outgoing body");
        ResponseOutparam::set(response_out, Ok(response));

        if let Ok(stream) = outgoing_body.write() {
            let _ = stream.blocking_write_and_flush(payload.as_bytes());
            drop(stream);
        }
        let _ = OutgoingBody::finish(outgoing_body, None);
    }
}
