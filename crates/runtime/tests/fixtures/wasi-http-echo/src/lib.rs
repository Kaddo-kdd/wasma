//! Externally compiled pure `wasi:http/proxy` (`wasi:http/incoming-handler@0.2.x`) fixture (`WI-032`).
//!
//! Built `#![no_std]` on `wasm32-wasip2` so it imports ONLY `wasi:http/types` and `wasi:io/*`
//! (zero `wasi:filesystem/*`, zero `wasi:cli/environment`, zero `wasi:sockets/*`).

#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU32, Ordering};

use wasi::http::types::{
    Fields, IncomingRequest, Method, OutgoingBody, OutgoingResponse, ResponseOutparam,
};

#[global_allocator]
static ALLOC: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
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

static INVOCATION_COUNTER: AtomicU32 = AtomicU32::new(0);

struct EchoHandler;

wasi::http::proxy::export!(EchoHandler);

impl wasi::exports::http::incoming_handler::Guest for EchoHandler {
    fn handle(request: IncomingRequest, response_out: ResponseOutparam) {
        let count = INVOCATION_COUNTER.fetch_add(1, Ordering::SeqCst) + 1;

        let method = match request.method() {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Patch => "PATCH",
            Method::Delete => "DELETE",
            Method::Head => "HEAD",
            Method::Options => "OPTIONS",
            Method::Connect => "CONNECT",
            Method::Trace => "TRACE",
            Method::Other(_) => "OTHER",
        };
        let path = request
            .path_with_query()
            .unwrap_or_else(|| String::from("/"));

        let tag = request
            .headers()
            .get(&String::from("x-client-tag"))
            .into_iter()
            .next()
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_else(|| String::from("none"));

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
        let body_str = String::from_utf8_lossy(&req_body).replace('"', "'");

        let status: u16 = if path.starts_with("/created") {
            201
        } else if path.starts_with("/not-found") {
            404
        } else {
            200
        };

        let resp_headers = Fields::new();
        let _ = resp_headers.append(&String::from("content-type"), &b"application/json".to_vec());
        let _ = resp_headers.append(
            &String::from("x-wasma-guest"),
            &b"native-wasi-http".to_vec(),
        );
        let _ = resp_headers.append(
            &String::from("x-guest-counter"),
            &count.to_string().into_bytes(),
        );

        let response = OutgoingResponse::new(resp_headers);
        let _ = response.set_status_code(status);

        let outgoing_body = response.body().expect("outgoing body");
        ResponseOutparam::set(response_out, Ok(response));

        let payload = format!(
            "{{\"method\":\"{method}\",\"path\":\"{path}\",\"tag\":\"{tag}\",\"body\":\"{body_str}\",\"counter\":{count}}}"
        );
        if let Ok(stream) = outgoing_body.write() {
            let _ = stream.blocking_write_and_flush(payload.as_bytes());
            drop(stream);
        }
        let _ = OutgoingBody::finish(outgoing_body, None);
    }
}
