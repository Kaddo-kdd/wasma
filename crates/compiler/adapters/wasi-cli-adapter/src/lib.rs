//! Deterministic `#![no_std]` WASI CLI Preview 2 (`wasi:cli/run@0.2.0`) multi-command
//! typed adapter template for Wasma (`WI-036` / `WI-040` / `ADR-023`).
//!
//! Imports ONLY `wasi:cli/environment`, `wasi:cli/stdout`, `wasi:cli/stderr`, `wasi:io/streams`,
//! and the composed `wasma_business` pure business core module (`eval_route`, `config_len`, `config_byte`).

#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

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

struct ArgDef<'a> {
    is_option: bool,
    name: &'a str,
    ty: ScalarTy,
    required: bool,
    default_val: &'a str,
}

struct CmdDef<'a> {
    id: i32,
    name: &'a str,
    arity: usize,
    ret_ty: ScalarTy,
    desc: &'a str,
    args: Vec<ArgDef<'a>>,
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

fn parse_commands(cfg: &str) -> Vec<CmdDef<'_>> {
    let mut out = Vec::new();
    for (idx, line) in cfg.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split('|');
        let name = parts.next().unwrap_or("*");
        let arity = parts.next().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
        let ret_ty = ScalarTy::parse_name(parts.next().unwrap_or("i32"));
        let desc = parts.next().unwrap_or("");
        let args_raw = parts.next().unwrap_or("");
        let mut args = Vec::new();
        if !args_raw.is_empty() {
            for item in args_raw.split(',') {
                let mut ap = item.split(':');
                let kind = ap.next().unwrap_or("pos");
                let arg_name = ap.next().unwrap_or("");
                let ty = ScalarTy::parse_name(ap.next().unwrap_or("i32"));
                let required = ap.next().unwrap_or("1") != "0";
                let default_val = ap.next().unwrap_or("");
                if !arg_name.is_empty() {
                    args.push(ArgDef {
                        is_option: kind == "opt",
                        name: arg_name,
                        ty,
                        required,
                        default_val,
                    });
                }
            }
        }
        out.push(CmdDef {
            id: idx as i32,
            name,
            arity,
            ret_ty,
            desc,
            args,
        });
    }
    out
}

fn parse_scalar(raw: &str, ty: ScalarTy) -> Result<i64, String> {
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

fn write_stdout(msg: &str) {
    let out_stream = wasi::cli::stdout::get_stdout();
    let _ = out_stream.blocking_write_and_flush(msg.as_bytes());
}

fn write_stderr(msg: &str) {
    let err_stream = wasi::cli::stderr::get_stderr();
    let _ = err_stream.blocking_write_and_flush(msg.as_bytes());
}

fn render_help(cmds: &[CmdDef<'_>]) -> String {
    let mut s = String::from("Usage:\n");
    for cmd in cmds {
        if cmd.name == "*" {
            s.push_str("  <app> [args...] [--json]\n");
        } else {
            s.push_str(&format!("  <app> {}", cmd.name));
            for a in &cmd.args {
                if a.is_option {
                    s.push_str(&format!(" [--{} <{}>]", a.name, a.ty.as_str()));
                } else {
                    s.push_str(&format!(" <{}:{}>", a.name, a.ty.as_str()));
                }
            }
            s.push_str(" [--json]");
            if !cmd.desc.is_empty() {
                s.push_str(&format!("  - {}", cmd.desc));
            }
            s.push('\n');
        }
    }
    s
}

struct WasmaCliAdapter;

wasi::cli::command::export!(WasmaCliAdapter);

impl wasi::exports::cli::run::Guest for WasmaCliAdapter {
    fn run() -> Result<(), ()> {
        let raw_args = wasi::cli::environment::get_arguments();
        let user_args: Vec<&str> = raw_args.iter().skip(1).map(String::as_str).collect();

        let cfg = read_config_string();
        let cmds = parse_commands(&cfg);
        if cmds.is_empty() {
            write_stderr("error: adapter has no configured commands\n");
            return Err(());
        }

        if user_args.iter().any(|a| *a == "--help" || *a == "-h") {
            write_stdout(&render_help(&cmds));
            return Ok(());
        }

        let is_legacy = cmds.len() == 1 && cmds[0].name == "*";
        let (cmd, rest): (&CmdDef<'_>, &[&str]) = if is_legacy {
            (&cmds[0], &user_args)
        } else {
            let Some(sub) = user_args.first().copied() else {
                write_stderr(&format!(
                    "error: missing subcommand\n{}",
                    render_help(&cmds)
                ));
                return Err(());
            };
            let Some(found) = cmds.iter().find(|c| c.name == sub) else {
                write_stderr(&format!(
                    "error: unknown subcommand '{sub}'\n{}",
                    render_help(&cmds)
                ));
                return Err(());
            };
            (found, &user_args[1..])
        };

        let mut json_output = false;
        let mut positional = Vec::new();
        let mut options: Vec<(&str, &str)> = Vec::new();
        let mut i = 0;
        while i < rest.len() {
            let tok = rest[i];
            if tok == "--json" {
                json_output = true;
                i += 1;
                continue;
            }
            if let Some(flag_part) = tok.strip_prefix("--") {
                if let Some((k, v)) = flag_part.split_once('=') {
                    options.push((k, v));
                    i += 1;
                } else {
                    let is_bool_opt = cmd
                        .args
                        .iter()
                        .any(|a| a.is_option && a.name == flag_part && a.ty == ScalarTy::Bool);
                    if i + 1 < rest.len() && !rest[i + 1].starts_with("--") {
                        options.push((flag_part, rest[i + 1]));
                        i += 2;
                    } else if is_bool_opt {
                        options.push((flag_part, "true"));
                        i += 1;
                    } else {
                        write_stderr(&format!("error: option '--{flag_part}' requires a value\n"));
                        return Err(());
                    }
                }
            } else {
                positional.push(tok);
                i += 1;
            }
        }

        let mut vals = [0i64; 4];
        if cmd.args.is_empty() {
            let mut parsed = Vec::new();
            for p in &positional {
                if let Ok(n) = p.trim().parse::<i64>() {
                    parsed.push(n);
                }
            }
            if parsed.len() < cmd.arity {
                write_stderr(&format!(
                    "error: expected {} integer argument(s), got {}\n",
                    cmd.arity,
                    parsed.len()
                ));
                return Err(());
            }
            for (idx, v) in parsed.iter().take(4).enumerate() {
                vals[idx] = *v;
            }
        } else {
            // Reject unknown options explicitly (no silent ignore).
            for (k, _) in &options {
                let known = cmd.args.iter().any(|a| a.is_option && a.name == *k);
                if !known {
                    write_stderr(&format!("error: unknown option '--{k}'\n"));
                    return Err(());
                }
            }

            let mut pos_idx = 0usize;
            for (idx, arg) in cmd.args.iter().take(4).enumerate() {
                let raw_val = if arg.is_option {
                    options
                        .iter()
                        .rev()
                        .find(|(k, _)| *k == arg.name)
                        .map(|(_, v)| *v)
                        .or_else(|| {
                            if !arg.default_val.is_empty() {
                                Some(arg.default_val)
                            } else {
                                None
                            }
                        })
                } else {
                    let v = positional.get(pos_idx).copied();
                    pos_idx += 1;
                    v.or_else(|| {
                        if !arg.default_val.is_empty() {
                            Some(arg.default_val)
                        } else {
                            None
                        }
                    })
                };

                let Some(raw) = raw_val else {
                    if arg.required {
                        write_stderr(&format!(
                            "error: missing required {} '{}'\n",
                            if arg.is_option { "option" } else { "argument" },
                            arg.name
                        ));
                        return Err(());
                    }
                    vals[idx] = 0;
                    continue;
                };

                match parse_scalar(raw, arg.ty) {
                    Ok(v) => vals[idx] = v,
                    Err(msg) => {
                        write_stderr(&format!("error: invalid value for '{}': {msg}\n", arg.name));
                        return Err(());
                    }
                }
            }
        }

        let raw_res = unsafe { eval_route(cmd.id, vals[0], vals[1], vals[2], vals[3]) };
        let formatted_val = match cmd.ret_ty {
            ScalarTy::Bool => String::from(if raw_res != 0 { "true" } else { "false" }),
            ScalarTy::I32 => format!("{}", raw_res as i32),
            ScalarTy::I64 => format!("{raw_res}"),
        };

        if json_output {
            let line = format!("{{\"command\":\"{}\",\"result\":{formatted_val}}}\n", cmd.name);
            write_stdout(&line);
        } else {
            let line = format!("{formatted_val}\n");
            write_stdout(&line);
        }
        Ok(())
    }
}
