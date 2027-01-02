//! Externally compiled pure `wasi:http/proxy` fixture that performs outbound HTTP requests
//! via `wasi:http/outgoing-handler@0.2.2` (`WI-033`).
//!
//! Reads the target URL from incoming header `x-target-url` (and optional call count from
//! `x-call-count`), calls `wasi:http/outgoing-handler::handle`, and returns the upstream
//! status and body (or HTTP 502 with error detail if outgoing request was denied/failed).

#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use wasi::http::outgoing_handler;
use wasi::http::types::{
    Fields, IncomingRequest, Method, OutgoingBody, OutgoingRequest, OutgoingResponse,
    ResponseOutparam, Scheme,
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

struct OutboundHandler;

wasi::http::proxy::export!(OutboundHandler);

fn parse_url(url: &str) -> (Scheme, String, String) {
    let (scheme, rest) = if let Some(r) = url.strip_prefix("https://") {
        (Scheme::Https, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (Scheme::Http, r)
    } else {
        (Scheme::Http, url)
    };
    match rest.find('/') {
        Some(idx) => (scheme, String::from(&rest[..idx]), String::from(&rest[idx..])),
        None => (scheme, String::from(rest), String::from("/")),
    }
}

fn respond(response_out: ResponseOutparam, status: u16, body_text: &str) {
    let headers = Fields::new();
    let _ = headers.append(&String::from("content-type"), &b"application/json".to_vec());
    let resp = OutgoingResponse::new(headers);
    let _ = resp.set_status_code(status);
    let out_body = resp.body().expect("outgoing body");
    ResponseOutparam::set(response_out, Ok(resp));
    if let Ok(stream) = out_body.write() {
        let _ = stream.blocking_write_and_flush(body_text.as_bytes());
        drop(stream);
    }
    let _ = OutgoingBody::finish(out_body, None);
}

impl wasi::exports::http::incoming_handler::Guest for OutboundHandler {
    fn handle(request: IncomingRequest, response_out: ResponseOutparam) {
        let target_url = request
            .headers()
            .get(&String::from("x-target-url"))
            .into_iter()
            .next()
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_default();

        let call_count: u32 = request
            .headers()
            .get(&String::from("x-call-count"))
            .into_iter()
            .next()
            .and_then(|b| String::from_utf8(b).ok())
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);

        let (scheme, authority, path_with_query) = parse_url(&target_url);

        let mut last_status: u16 = 0;
        let mut last_body = String::new();

        for _ in 0..call_count {
            let out_headers = Fields::new();
            let out_req = OutgoingRequest::new(out_headers);
            let _ = out_req.set_method(&Method::Get);
            let _ = out_req.set_scheme(Some(&scheme));
            let _ = out_req.set_authority(Some(&authority));
            let _ = out_req.set_path_with_query(Some(&path_with_query));

            let future_resp = match outgoing_handler::handle(out_req, None) {
                Ok(f) => f,
                Err(err) => {
                    respond(
                        response_out,
                        502,
                        &format!("{{\"error\":\"outgoing_denied\",\"detail\":\"{err:?}\"}}"),
                    );
                    return;
                }
            };

            let pollable = future_resp.subscribe();
            pollable.block();
            drop(pollable);

            let incoming_resp = match future_resp.get() {
                Some(Ok(Ok(r))) => r,
                Some(Ok(Err(err))) => {
                    respond(
                        response_out,
                        502,
                        &format!("{{\"error\":\"outgoing_failed\",\"detail\":\"{err:?}\"}}"),
                    );
                    return;
                }
                _ => {
                    respond(response_out, 502, "{\"error\":\"outgoing_empty\"}");
                    return;
                }
            };

            last_status = incoming_resp.status();
            let mut body_bytes = Vec::new();
            if let Ok(in_body) = incoming_resp.consume() {
                if let Ok(stream) = in_body.stream() {
                    while let Ok(chunk) = stream.blocking_read(4096) {
                        if chunk.is_empty() {
                            break;
                        }
                        body_bytes.extend_from_slice(&chunk);
                    }
                    drop(stream);
                }
                let _ = wasi::http::types::IncomingBody::finish(in_body);
            }
            last_body = String::from_utf8_lossy(&body_bytes)
                .to_string()
                .replace('"', "'");
        }

        respond(
            response_out,
            200,
            &format!(
                "{{\"upstream_status\":{last_status},\"upstream_body\":\"{last_body}\",\"calls\":{call_count}}}"
            ),
        );
    }
}
