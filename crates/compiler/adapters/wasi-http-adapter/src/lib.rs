//! Deterministic `#![no_std]` WASI HTTP Preview 2 (`wasi:http/incoming-handler@0.2.0`)
//! multi-route typed adapter template for Wasma (`WI-036` / `WI-040` / `ADR-023`).
//!
//! Imports ONLY `wasi:http/types`, `wasi:io/*`, and the composed `wasma_business` pure business
//! core module (`eval_route`, `config_len`, `config_byte`). Zero filesystem, zero env, zero sockets.

#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use wasi::http::types::{
    Fields, IncomingRequest, Method, OutgoingBody, OutgoingResponse, ResponseOutparam,
};

#[global_allocator]
static ALLOC: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}

#[link(wasm_import_module = "wasma_business")]
extern "C" {
    fn eval_route(route_id: i32, a0: i64, a1: i64, a2: i64, a3: i64) -> i64;
    fn config_len() -> i32;
    fn config_byte(idx: i32) -> i32;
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScalarTy {
    I32,
    I64,
    Bool,
}

impl ScalarTy {
    fn parse_name(s: &str) -> Self {
        match s {
            "i64" => Self::I64,
            "bool" => Self::Bool,
            _ => Self::I32,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::Bool => "bool",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InputSrc {
    Body,
    Path,
    Query,
    Header,
}

struct InputDef<'a> {
    src: InputSrc,
    name: &'a str,
    ty: ScalarTy,
}

struct RouteDef<'a> {
    id: i32,
    method: &'a str,
    path: &'a str,
    arity: usize,
    ret_ty: ScalarTy,
    status: u16,
    content_type: &'a str,
    strict_body: bool,
    inputs: Vec<InputDef<'a>>,
}

fn read_config_string() -> String {
    let len = unsafe { config_len() }.max(0) as usize;
    let mut buf = Vec::with_capacity(len);
    for i in 0..len {
        let b = unsafe { config_byte(i as i32) };
        if b >= 0 {
            buf.push(b as u8);
        }
    }
    String::from_utf8(buf).unwrap_or_default()
}

fn parse_routes(cfg: &str) -> Vec<RouteDef<'_>> {
    let mut out = Vec::new();
    for (idx, line) in cfg.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split('|');
        let method = parts.next().unwrap_or("*");
        let path = parts.next().unwrap_or("*");
        let arity = parts.next().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
        let ret_ty = ScalarTy::parse_name(parts.next().unwrap_or("i32"));
        let status = parts.next().and_then(|s| s.parse::<u16>().ok()).unwrap_or(200);
        let content_type = parts.next().unwrap_or("application/json");
        let strict_body = parts.next().unwrap_or("1") != "0";
        let inputs_raw = parts.next().unwrap_or("");
        let mut inputs = Vec::new();
        if !inputs_raw.is_empty() {
            for item in inputs_raw.split(',') {
                let mut ip = item.split(':');
                let src_s = ip.next().unwrap_or("body");
                let name = ip.next().unwrap_or("");
                let ty_s = ip.next().unwrap_or("i32");
                let src = match src_s {
                    "path" => InputSrc::Path,
                    "query" => InputSrc::Query,
                    "header" => InputSrc::Header,
                    _ => InputSrc::Body,
                };
                if !name.is_empty() {
                    inputs.push(InputDef {
                        src,
                        name,
                        ty: ScalarTy::parse_name(ty_s),
                    });
                }
            }
        }
        out.push(RouteDef {
            id: idx as i32,
            method,
            path,
            arity,
            ret_ty,
            status,
            content_type,
            strict_body,
            inputs,
        });
    }
    out
}

fn method_to_str(m: &Method) -> String {
    match m {
        Method::Get => String::from("GET"),
        Method::Head => String::from("HEAD"),
        Method::Post => String::from("POST"),
        Method::Put => String::from("PUT"),
        Method::Delete => String::from("DELETE"),
        Method::Connect => String::from("CONNECT"),
        Method::Options => String::from("OPTIONS"),
        Method::Trace => String::from("TRACE"),
        Method::Patch => String::from("PATCH"),
        Method::Other(s) => s.to_ascii_uppercase(),
    }
}

fn match_path<'a>(template: &'a str, actual: &'a str) -> Option<Vec<(&'a str, &'a str)>> {
    if template == "*" {
        return Some(Vec::new());
    }
    let t_segs: Vec<&str> = template.trim_matches('/').split('/').collect();
    let a_segs: Vec<&str> = actual.trim_matches('/').split('/').collect();
    if t_segs.len() != a_segs.len() {
        return None;
    }
    let mut params = Vec::new();
    for (t, a) in t_segs.iter().zip(a_segs.iter()) {
        if t.starts_with('{') && t.ends_with('}') && t.len() > 2 {
            params.push((&t[1..t.len() - 1], *a));
        } else if let Some(name) = t.strip_prefix(':') {
            params.push((name, *a));
        } else if t != a {
            return None;
        }
    }
    Some(params)
}

fn parse_scalar_text(raw: &str, ty: ScalarTy) -> Result<i64, String> {
    let trimmed = raw.trim();
    match ty {
        ScalarTy::I32 => trimmed
            .parse::<i32>()
            .map(i64::from)
            .map_err(|_| format!("expected i32, got '{trimmed}'")),
        ScalarTy::I64 => trimmed
            .parse::<i64>()
            .map_err(|_| format!("expected i64, got '{trimmed}'")),
        ScalarTy::Bool => match trimmed {
            "true" | "1" => Ok(1),
            "false" | "0" => Ok(0),
            _ => Err(format!("expected bool, got '{trimmed}'")),
        },
    }
}

#[derive(Clone)]
enum JsonVal {
    Int(i64),
    Bool(bool),
    Other,
}

fn skip_ws(b: &[u8], i: &mut usize) {
    while *i < b.len() && matches!(b[*i], b' ' | b'\t' | b'\r' | b'\n') {
        *i += 1;
    }
}

fn parse_json_string(b: &[u8], i: &mut usize) -> Result<String, &'static str> {
    if *i >= b.len() || b[*i] != b'"' {
        return Err("expected '\"'");
    }
    *i += 1;
    let mut out = Vec::new();
    while *i < b.len() {
        let ch = b[*i];
        *i += 1;
        if ch == b'"' {
            return String::from_utf8(out).map_err(|_| "invalid utf-8 string");
        }
        if ch == b'\\' {
            if *i >= b.len() {
                return Err("unterminated escape");
            }
            let esc = b[*i];
            *i += 1;
            match esc {
                b'"' | b'\\' | b'/' => out.push(esc),
                b'n' => out.push(b'\n'),
                b'r' => out.push(b'\r'),
                b't' => out.push(b'\t'),
                _ => out.push(esc),
            }
        } else {
            out.push(ch);
        }
    }
    Err("unterminated string")
}

fn parse_json_value(b: &[u8], i: &mut usize) -> Result<JsonVal, &'static str> {
    skip_ws(b, i);
    if *i >= b.len() {
        return Err("unexpected end of JSON");
    }
    match b[*i] {
        b'"' => {
            let _ = parse_json_string(b, i)?;
            Ok(JsonVal::Other)
        }
        b't' => {
            if b[*i..].starts_with(b"true") {
                *i += 4;
                Ok(JsonVal::Bool(true))
            } else {
                Err("invalid literal")
            }
        }
        b'f' => {
            if b[*i..].starts_with(b"false") {
                *i += 5;
                Ok(JsonVal::Bool(false))
            } else {
                Err("invalid literal")
            }
        }
        b'n' => {
            if b[*i..].starts_with(b"null") {
                *i += 4;
                Ok(JsonVal::Other)
            } else {
                Err("invalid literal")
            }
        }
        b'-' | b'0'..=b'9' => {
            let start = *i;
            if b[*i] == b'-' {
                *i += 1;
            }
            let digits_start = *i;
            while *i < b.len() && b[*i].is_ascii_digit() {
                *i += 1;
            }
            if *i == digits_start {
                return Err("invalid number");
            }
            if *i < b.len() && (b[*i] == b'.' || b[*i] == b'e' || b[*i] == b'E') {
                while *i < b.len()
                    && (b[*i].is_ascii_alphanumeric()
                        || b[*i] == b'.'
                        || b[*i] == b'+'
                        || b[*i] == b'-')
                {
                    *i += 1;
                }
                return Ok(JsonVal::Other);
            }
            let s = core::str::from_utf8(&b[start..*i]).map_err(|_| "invalid utf8")?;
            let n = s.parse::<i64>().map_err(|_| "integer overflow")?;
            Ok(JsonVal::Int(n))
        }
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut in_str = false;
            while *i < b.len() {
                let ch = b[*i];
                *i += 1;
                if in_str {
                    if ch == b'\\' && *i < b.len() {
                        *i += 1;
                    } else if ch == b'"' {
                        in_str = false;
                    }
                    continue;
                }
                match ch {
                    b'"' => in_str = true,
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            return Ok(JsonVal::Other);
                        }
                    }
                    _ => {}
                }
            }
            Err("unterminated composite JSON")
        }
        _ => Err("unexpected token"),
    }
}

enum ParsedBody {
    Empty,
    Object(Vec<(String, JsonVal)>),
    Array(Vec<JsonVal>),
}

fn parse_json_body(bytes: &[u8]) -> Result<ParsedBody, &'static str> {
    let mut i = 0;
    skip_ws(bytes, &mut i);
    if i >= bytes.len() {
        return Ok(ParsedBody::Empty);
    }
    if bytes[i] == b'{' {
        i += 1;
        let mut fields = Vec::new();
        skip_ws(bytes, &mut i);
        if i < bytes.len() && bytes[i] == b'}' {
            i += 1;
            skip_ws(bytes, &mut i);
            if i != bytes.len() {
                return Err("trailing characters after JSON object");
            }
            return Ok(ParsedBody::Object(fields));
        }
        loop {
            skip_ws(bytes, &mut i);
            let key = parse_json_string(bytes, &mut i)?;
            skip_ws(bytes, &mut i);
            if i >= bytes.len() || bytes[i] != b':' {
                return Err("expected ':' after object key");
            }
            i += 1;
            let val = parse_json_value(bytes, &mut i)?;
            fields.push((key, val));
            skip_ws(bytes, &mut i);
            if i >= bytes.len() {
                return Err("unterminated JSON object");
            }
            if bytes[i] == b',' {
                i += 1;
                continue;
            }
            if bytes[i] == b'}' {
                i += 1;
                break;
            }
            return Err("expected ',' or '}' in JSON object");
        }
        skip_ws(bytes, &mut i);
        if i != bytes.len() {
            return Err("trailing characters after JSON object");
        }
        Ok(ParsedBody::Object(fields))
    } else if bytes[i] == b'[' {
        i += 1;
        let mut items = Vec::new();
        skip_ws(bytes, &mut i);
        if i < bytes.len() && bytes[i] == b']' {
            i += 1;
            skip_ws(bytes, &mut i);
            if i != bytes.len() {
                return Err("trailing characters after JSON array");
            }
            return Ok(ParsedBody::Array(items));
        }
        loop {
            let val = parse_json_value(bytes, &mut i)?;
            items.push(val);
            skip_ws(bytes, &mut i);
            if i >= bytes.len() {
                return Err("unterminated JSON array");
            }
            if bytes[i] == b',' {
                i += 1;
                continue;
            }
            if bytes[i] == b']' {
                i += 1;
                break;
            }
            return Err("expected ',' or ']' in JSON array");
        }
        skip_ws(bytes, &mut i);
        if i != bytes.len() {
            return Err("trailing characters after JSON array");
        }
        Ok(ParsedBody::Array(items))
    } else {
        Err("JSON body must be an object or array")
    }
}

fn coerce_json_val(v: &JsonVal, ty: ScalarTy, field: &str) -> Result<i64, String> {
    match (v, ty) {
        (JsonVal::Int(n), ScalarTy::I32) => i32::try_from(*n)
            .map(i64::from)
            .map_err(|_| format!("field '{field}' overflows i32")),
        (JsonVal::Int(n), ScalarTy::I64) => Ok(*n),
        (JsonVal::Bool(b), ScalarTy::Bool) => Ok(if *b { 1 } else { 0 }),
        _ => Err(format!("field '{field}' must be of type {}", ty.as_str())),
    }
}

fn find_query_param<'a>(qs: &'a str, key: &str) -> Option<&'a str> {
    for pair in qs.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(v);
            }
        }
    }
    None
}

fn extract_legacy_i64_args(body: &[u8], path_with_query: &str) -> Vec<i64> {
    let mut out = Vec::new();
    if let Ok(parsed) = parse_json_body(body) {
        match parsed {
            ParsedBody::Array(items) => {
                for item in items {
                    match item {
                        JsonVal::Int(n) => out.push(n),
                        JsonVal::Bool(b) => out.push(if b { 1 } else { 0 }),
                        JsonVal::Other => {}
                    }
                }
                if !out.is_empty() {
                    return out;
                }
            }
            ParsedBody::Object(fields) => {
                for (_, val) in fields {
                    match val {
                        JsonVal::Int(n) => out.push(n),
                        JsonVal::Bool(b) => out.push(if b { 1 } else { 0 }),
                        JsonVal::Other => {}
                    }
                }
                if !out.is_empty() {
                    return out;
                }
            }
            ParsedBody::Empty => {}
        }
    }
    if let Some((_, qs)) = path_with_query.split_once('?') {
        for pair in qs.split('&') {
            if let Some((_, val)) = pair.split_once('=') {
                if let Ok(n) = val.trim().parse::<i64>() {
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
        if let Ok(n) = seg.trim().parse::<i64>() {
            out.push(n);
        }
    }
    out
}

fn bind_route_args(
    route: &RouteDef<'_>,
    path_params: &[(&str, &str)],
    query_str: &str,
    headers: &[(String, String)],
    req_body: &[u8],
    path_with_query: &str,
) -> Result<[i64; 4], (u16, String)> {
    let mut vals = [0i64; 4];
    if route.inputs.is_empty() {
        let legacy = extract_legacy_i64_args(req_body, path_with_query);
        if legacy.len() < route.arity {
            return Err((
                400,
                format!(
                    "{{\"error\":\"E_INVALID_REQUEST_ARGS\",\"expected\":{},\"got\":{}}}",
                    route.arity,
                    legacy.len()
                ),
            ));
        }
        for (i, v) in legacy.iter().take(4).enumerate() {
            vals[i] = *v;
        }
        return Ok(vals);
    }

    let needs_body = route.inputs.iter().any(|inp| inp.src == InputSrc::Body);
    let parsed_body = if needs_body {
        match parse_json_body(req_body) {
            Ok(pb) => pb,
            Err(msg) => {
                return Err((
                    400,
                    format!("{{\"error\":\"E_INVALID_JSON\",\"message\":\"{msg}\"}}"),
                ));
            }
        }
    } else {
        ParsedBody::Empty
    };

    if let ParsedBody::Object(ref fields) = parsed_body {
        if route.strict_body {
            for (k, _) in fields {
                let declared = route
                    .inputs
                    .iter()
                    .any(|inp| inp.src == InputSrc::Body && inp.name == k.as_str());
                if !declared {
                    return Err((
                        400,
                        format!(
                            "{{\"error\":\"E_UNEXPECTED_FIELD\",\"field\":\"{k}\"}}"
                        ),
                    ));
                }
            }
        }
    }

    let mut body_array_idx = 0usize;
    for (idx, inp) in route.inputs.iter().take(4).enumerate() {
        let val = match inp.src {
            InputSrc::Path => {
                let Some((_, raw)) = path_params.iter().find(|(k, _)| *k == inp.name) else {
                    return Err((
                        400,
                        format!(
                            "{{\"error\":\"E_MISSING_PATH_PARAM\",\"field\":\"{}\"}}",
                            inp.name
                        ),
                    ));
                };
                parse_scalar_text(raw, inp.ty).map_err(|m| {
                    (
                        400,
                        format!(
                            "{{\"error\":\"E_TYPE_MISMATCH\",\"field\":\"{}\",\"message\":\"{m}\"}}",
                            inp.name
                        ),
                    )
                })?
            }
            InputSrc::Query => {
                let Some(raw) = find_query_param(query_str, inp.name) else {
                    return Err((
                        400,
                        format!(
                            "{{\"error\":\"E_MISSING_QUERY_PARAM\",\"field\":\"{}\"}}",
                            inp.name
                        ),
                    ));
                };
                parse_scalar_text(raw, inp.ty).map_err(|m| {
                    (
                        400,
                        format!(
                            "{{\"error\":\"E_TYPE_MISMATCH\",\"field\":\"{}\",\"message\":\"{m}\"}}",
                            inp.name
                        ),
                    )
                })?
            }
            InputSrc::Header => {
                let target = inp.name.to_ascii_lowercase();
                let Some((_, raw)) = headers.iter().find(|(k, _)| *k == target) else {
                    return Err((
                        400,
                        format!(
                            "{{\"error\":\"E_MISSING_HEADER\",\"field\":\"{}\"}}",
                            inp.name
                        ),
                    ));
                };
                parse_scalar_text(raw, inp.ty).map_err(|m| {
                    (
                        400,
                        format!(
                            "{{\"error\":\"E_TYPE_MISMATCH\",\"field\":\"{}\",\"message\":\"{m}\"}}",
                            inp.name
                        ),
                    )
                })?
            }
            InputSrc::Body => match parsed_body {
                ParsedBody::Object(ref fields) => {
                    let Some((_, jv)) = fields.iter().find(|(k, _)| k == inp.name) else {
                        return Err((
                            400,
                            format!(
                                "{{\"error\":\"E_MISSING_FIELD\",\"field\":\"{}\"}}",
                                inp.name
                            ),
                        ));
                    };
                    coerce_json_val(jv, inp.ty, inp.name).map_err(|m| {
                        (
                            400,
                            format!(
                                "{{\"error\":\"E_TYPE_MISMATCH\",\"field\":\"{}\",\"message\":\"{m}\"}}",
                                inp.name
                            ),
                        )
                    })?
                }
                ParsedBody::Array(ref items) => {
                    let Some(jv) = items.get(body_array_idx) else {
                        return Err((
                            400,
                            format!(
                                "{{\"error\":\"E_INVALID_REQUEST_ARGS\",\"field\":\"{}\"}}",
                                inp.name
                            ),
                        ));
                    };
                    body_array_idx += 1;
                    coerce_json_val(jv, inp.ty, inp.name).map_err(|m| {
                        (
                            400,
                            format!(
                                "{{\"error\":\"E_TYPE_MISMATCH\",\"field\":\"{}\",\"message\":\"{m}\"}}",
                                inp.name
                            ),
                        )
                    })?
                }
                ParsedBody::Empty => {
                    return Err((
                        400,
                        format!(
                            "{{\"error\":\"E_MISSING_FIELD\",\"field\":\"{}\"}}",
                            inp.name
                        ),
                    ));
                }
            },
        };
        vals[idx] = val;
    }
    Ok(vals)
}

struct WasmaHttpAdapter;

wasi::http::proxy::export!(WasmaHttpAdapter);

impl wasi::exports::http::incoming_handler::Guest for WasmaHttpAdapter {
    fn handle(request: IncomingRequest, response_out: ResponseOutparam) {
        let method_str = method_to_str(&request.method());
        let path_with_query = request
            .path_with_query()
            .unwrap_or_else(|| String::from("/"));
        let (clean_path, query_str) = match path_with_query.split_once('?') {
            Some((p, q)) => (p, q),
            None => (path_with_query.as_str(), ""),
        };

        let mut req_headers = Vec::new();
        for (k, v) in request.headers().entries() {
            if let Ok(val) = String::from_utf8(v) {
                req_headers.push((k.to_ascii_lowercase(), val));
            }
        }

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

        let cfg = read_config_string();
        let routes = parse_routes(&cfg);

        let mut matched: Option<(&RouteDef<'_>, Vec<(&str, &str)>)> = None;
        let mut path_matched_other_method = false;

        for route in &routes {
            if let Some(params) = match_path(route.path, clean_path) {
                if route.method == "*" || route.method == method_str {
                    matched = Some((route, params));
                    break;
                }
                path_matched_other_method = true;
            }
        }

        let (status, content_type, payload) = match matched {
            Some((route, path_params)) => {
                match bind_route_args(
                    route,
                    &path_params,
                    query_str,
                    &req_headers,
                    &req_body,
                    &path_with_query,
                ) {
                    Ok(args) => {
                        let raw =
                            unsafe { eval_route(route.id, args[0], args[1], args[2], args[3]) };
                        let json_res = match route.ret_ty {
                            ScalarTy::Bool => {
                                format!("{{\"result\":{}}}", if raw != 0 { "true" } else { "false" })
                            }
                            ScalarTy::I32 => format!("{{\"result\":{}}}", raw as i32),
                            ScalarTy::I64 => format!("{{\"result\":{raw}}}"),
                        };
                        (route.status, route.content_type.to_string(), json_res)
                    }
                    Err((code, err_json)) => (code, String::from("application/json"), err_json),
                }
            }
            None if path_matched_other_method => (
                405,
                String::from("application/json"),
                format!(
                    "{{\"error\":\"E_METHOD_NOT_ALLOWED\",\"method\":\"{method_str}\",\"path\":\"{clean_path}\"}}"
                ),
            ),
            None => (
                404,
                String::from("application/json"),
                format!(
                    "{{\"error\":\"E_ROUTE_NOT_FOUND\",\"method\":\"{method_str}\",\"path\":\"{clean_path}\"}}"
                ),
            ),
        };

        let resp_headers = Fields::new();
        let _ = resp_headers.append(&String::from("content-type"), &content_type.into_bytes());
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
