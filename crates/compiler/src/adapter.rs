//! Deterministic WASI HTTP (`wasi:http/incoming-handler@0.2.0`) and WASI CLI
//! (`wasi:cli/run@0.2.0`) multi-route & typed adapter composition (`WI-036` / `WI-040` / `ADR-023`).
//!
//! Composes a pure Semantic IR business component with pre-verified `#![no_std]`
//! WASI adapter core modules using `wasmparser`, `wasm-encoder`, and `wit-component` —
//! completely offline, without `rustc`/`cargo`, and with bit-for-bit deterministic SHA-256.

use wasm_encoder::{
    BlockType, CodeSection, ExportKind, ExportSection, Function, FunctionSection, Instruction,
    Module, RawSection, TypeSection, ValType,
};
use wasmparser::{ExternalKind, Parser, Payload, ValType as ParserValType};

/// Pre-verified `#![no_std]` WASI HTTP Preview 2 (`wasi:http/incoming-handler@0.2.0`) core adapter.
const WASI_HTTP_ADAPTER_CORE: &[u8] = include_bytes!("../adapters/wasi_http_adapter.core.wasm");

/// Pre-verified `#![no_std]` WASI CLI Preview 2 (`wasi:cli/run@0.2.0`) core adapter.
const WASI_CLI_ADAPTER_CORE: &[u8] = include_bytes!("../adapters/wasi_cli_adapter.core.wasm");

/// Supported scalar types for deterministic `#![no_std]` WASI adapters (`ADR-023`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterScalarType {
    I32,
    I64,
    Bool,
}

impl AdapterScalarType {
    /// Parses a manifest type name into an [`AdapterScalarType`].
    ///
    /// # Errors
    ///
    /// Fails explicitly on unsupported types (no silent fallback).
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim() {
            "i32" => Ok(Self::I32),
            "i64" => Ok(Self::I64),
            "bool" => Ok(Self::Bool),
            other => Err(format!(
                "unsupported WASI adapter scalar type '{other}'; supported adapter types are i32, i64, bool"
            )),
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::Bool => "bool",
        }
    }

    #[must_use]
    const fn core_val_type(self) -> ValType {
        match self {
            Self::I32 | Self::Bool => ValType::I32,
            Self::I64 => ValType::I64,
        }
    }
}

/// Input binding descriptor for a declarative HTTP adapter route (`WI-040`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpAdapterInput {
    /// Source: `"body"`, `"path"`, `"query"`, or `"header"`.
    pub source: String,
    /// Parameter / field name.
    pub name: String,
    /// Scalar type (`i32`, `i64`, `bool`).
    pub ty: AdapterScalarType,
}

/// Declarative HTTP route descriptor compiled into the deterministic WASI HTTP adapter (`WI-040`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpAdapterRoute {
    /// Uppercase HTTP method (`GET`, `POST`, ...) or `"*"` for legacy wildcard.
    pub method: String,
    /// Path template (e.g. `/orders/{id}/discount`) or `"*"` for legacy wildcard.
    pub path: String,
    /// Exported business function name.
    pub function: String,
    /// Explicit parameter bindings (empty = legacy positional extraction).
    pub inputs: Vec<HttpAdapterInput>,
    /// Expected scalar return type (`None` = inferred from core WASM signature).
    pub return_type: Option<AdapterScalarType>,
    /// HTTP status code on success (default `200`).
    pub status: u16,
    /// Response `Content-Type` header (default `application/json`).
    pub content_type: String,
    /// Reject unexpected extra JSON object fields when `true`.
    pub strict_body: bool,
}

/// CLI argument descriptor for a declarative CLI adapter command (`WI-040`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliAdapterArg {
    pub is_option: bool,
    pub name: String,
    pub ty: AdapterScalarType,
    pub required: bool,
    pub default: Option<String>,
}

/// Declarative CLI subcommand descriptor compiled into the deterministic WASI CLI adapter (`WI-040`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliAdapterCommand {
    /// Subcommand name (e.g. `discount`) or `"*"` for legacy single-function mode.
    pub name: String,
    /// Short help description.
    pub description: String,
    /// Exported business function name.
    pub function: String,
    /// Typed positional arguments and named options.
    pub args: Vec<CliAdapterArg>,
    /// Expected scalar return type (`None` = inferred from core WASM signature).
    pub return_type: Option<AdapterScalarType>,
}

/// Composes a pure Semantic IR `.wasm` component with the deterministic WASI HTTP adapter
/// for a single exported function (backward-compatible API).
///
/// # Errors
///
/// Returns an actionable error string if the business component cannot be parsed, the target
/// function is missing or has an unsupported adapter signature, or component encoding fails.
pub fn compose_wasi_http_adapter(
    business_wasm: &[u8],
    function_name: &str,
) -> Result<Vec<u8>, String> {
    let route = HttpAdapterRoute {
        method: "*".to_string(),
        path: "*".to_string(),
        function: function_name.to_string(),
        inputs: Vec::new(),
        return_type: None,
        status: 200,
        content_type: "application/json".to_string(),
        strict_body: false,
    };
    compose_wasi_http_routes_adapter(business_wasm, &[route])
}

/// Composes a pure Semantic IR `.wasm` component with the deterministic multi-route WASI HTTP
/// adapter (`WI-040` / `ADR-023`), producing a self-contained WebAssembly Component exporting
/// `wasi:http/incoming-handler@0.2.0`.
///
/// # Errors
///
/// Fails explicitly if `routes` is empty, any target function is missing, any signature is
/// outside the supported scalar profile, or component encoding fails.
pub fn compose_wasi_http_routes_adapter(
    business_wasm: &[u8],
    routes: &[HttpAdapterRoute],
) -> Result<Vec<u8>, String> {
    if routes.is_empty() {
        return Err("at least one HTTP route is required to compose WASI HTTP adapter".to_string());
    }
    let business_core = extract_core_module(business_wasm)?;
    let parsed = parse_core_module(&business_core)?;

    let mut target_specs = Vec::with_capacity(routes.len());
    let mut config_lines = Vec::with_capacity(routes.len());

    for route in routes {
        let (func_idx, sig) = resolve_target_function(&parsed, &route.function)?;
        let ret_ty = match route.return_type {
            Some(explicit) => {
                if sig.results != vec![explicit.core_val_type()] {
                    return Err(format!(
                        "route '{} {}' expects return type {} but '{}' returns {:?}",
                        route.method,
                        route.path,
                        explicit.as_str(),
                        route.function,
                        sig.results
                    ));
                }
                explicit
            }
            None => infer_scalar_return(&sig, &route.function)?,
        };
        if !route.inputs.is_empty() && route.inputs.len() != sig.params.len() {
            return Err(format!(
                "route '{} {}' declares {} input binding(s) but function '{}' expects {} parameter(s)",
                route.method,
                route.path,
                route.inputs.len(),
                route.function,
                sig.params.len()
            ));
        }
        for (idx, inp) in route.inputs.iter().enumerate() {
            if sig.params[idx] != inp.ty.core_val_type() {
                return Err(format!(
                    "route '{} {}' input '{}' has type {} incompatible with parameter {idx} ({:?}) of '{}'",
                    route.method,
                    route.path,
                    inp.name,
                    inp.ty.as_str(),
                    sig.params[idx],
                    route.function
                ));
            }
        }

        let inputs_csv = route
            .inputs
            .iter()
            .map(|inp| {
                format!(
                    "{}:{}:{}",
                    sanitize_wire(&inp.source),
                    sanitize_wire(&inp.name),
                    inp.ty.as_str()
                )
            })
            .collect::<Vec<_>>()
            .join(",");

        let line = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}",
            sanitize_wire(&route.method.to_ascii_uppercase()),
            sanitize_wire(&route.path),
            sig.params.len(),
            ret_ty.as_str(),
            route.status,
            sanitize_wire(&route.content_type),
            if route.strict_body { "1" } else { "0" },
            inputs_csv
        );
        config_lines.push(line);
        target_specs.push((func_idx, sig));
    }

    let config_bytes = config_lines.join("\n").into_bytes();
    let bridge_core = build_business_bridge_core_multi(&parsed, &target_specs, &config_bytes)?;
    encode_adapter_component(WASI_HTTP_ADAPTER_CORE, &bridge_core)
}

/// Composes a pure Semantic IR `.wasm` component with the deterministic WASI CLI adapter
/// for a single exported function (backward-compatible API).
///
/// # Errors
///
/// Returns an actionable error string if the business component cannot be parsed, the target
/// function is missing or has an unsupported adapter signature, or component encoding fails.
pub fn compose_wasi_cli_adapter(
    business_wasm: &[u8],
    function_name: &str,
) -> Result<Vec<u8>, String> {
    let cmd = CliAdapterCommand {
        name: "*".to_string(),
        description: String::new(),
        function: function_name.to_string(),
        args: Vec::new(),
        return_type: None,
    };
    compose_wasi_cli_commands_adapter(business_wasm, &[cmd])
}

/// Composes a pure Semantic IR `.wasm` component with the deterministic multi-command WASI CLI
/// adapter (`WI-040` / `ADR-023`), producing a self-contained WebAssembly Component exporting
/// `wasi:cli/run@0.2.0`.
///
/// # Errors
///
/// Fails explicitly if `commands` is empty, any target function is missing, any signature is
/// outside the supported scalar profile, or component encoding fails.
pub fn compose_wasi_cli_commands_adapter(
    business_wasm: &[u8],
    commands: &[CliAdapterCommand],
) -> Result<Vec<u8>, String> {
    if commands.is_empty() {
        return Err("at least one CLI command is required to compose WASI CLI adapter".to_string());
    }
    let business_core = extract_core_module(business_wasm)?;
    let parsed = parse_core_module(&business_core)?;

    let mut target_specs = Vec::with_capacity(commands.len());
    let mut config_lines = Vec::with_capacity(commands.len());

    for cmd in commands {
        let (func_idx, sig) = resolve_target_function(&parsed, &cmd.function)?;
        let ret_ty = match cmd.return_type {
            Some(explicit) => {
                if sig.results != vec![explicit.core_val_type()] {
                    return Err(format!(
                        "CLI command '{}' expects return type {} but '{}' returns {:?}",
                        cmd.name,
                        explicit.as_str(),
                        cmd.function,
                        sig.results
                    ));
                }
                explicit
            }
            None => infer_scalar_return(&sig, &cmd.function)?,
        };
        if !cmd.args.is_empty() && cmd.args.len() != sig.params.len() {
            return Err(format!(
                "CLI command '{}' declares {} arg(s) but function '{}' expects {} parameter(s)",
                cmd.name,
                cmd.args.len(),
                cmd.function,
                sig.params.len()
            ));
        }
        for (idx, arg) in cmd.args.iter().enumerate() {
            if sig.params[idx] != arg.ty.core_val_type() {
                return Err(format!(
                    "CLI command '{}' arg '{}' has type {} incompatible with parameter {idx} ({:?}) of '{}'",
                    cmd.name,
                    arg.name,
                    arg.ty.as_str(),
                    sig.params[idx],
                    cmd.function
                ));
            }
        }

        let args_csv = cmd
            .args
            .iter()
            .map(|a| {
                format!(
                    "{}:{}:{}:{}:{}",
                    if a.is_option { "opt" } else { "pos" },
                    sanitize_wire(&a.name),
                    a.ty.as_str(),
                    if a.required { "1" } else { "0" },
                    sanitize_wire(a.default.as_deref().unwrap_or(""))
                )
            })
            .collect::<Vec<_>>()
            .join(",");

        let line = format!(
            "{}|{}|{}|{}|{}",
            sanitize_wire(&cmd.name),
            sig.params.len(),
            ret_ty.as_str(),
            sanitize_wire(&cmd.description),
            args_csv
        );
        config_lines.push(line);
        target_specs.push((func_idx, sig));
    }

    let config_bytes = config_lines.join("\n").into_bytes();
    let bridge_core = build_business_bridge_core_multi(&parsed, &target_specs, &config_bytes)?;
    encode_adapter_component(WASI_CLI_ADAPTER_CORE, &bridge_core)
}

fn sanitize_wire(s: &str) -> String {
    s.replace(['|', '\n', '\r'], " ")
}

fn encode_adapter_component(adapter_core: &[u8], bridge_core: &[u8]) -> Result<Vec<u8>, String> {
    wit_component::ComponentEncoder::default()
        .module(adapter_core)
        .map_err(|e| format!("failed to load WASI adapter core module: {e}"))?
        .adapter("wasma_business", bridge_core)
        .map_err(|e| format!("failed to wire pure business core into WASI adapter: {e}"))?
        .validate(true)
        .encode()
        .map_err(|e| {
            let chain = e
                .chain()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" -> ");
            format!("failed to encode composed WASI component: {chain}")
        })
}

/// Extracts the inner core WebAssembly module from a Component Model `.wasm`,
/// or returns `wasm` directly if it is already a core module.
fn extract_core_module(wasm: &[u8]) -> Result<Vec<u8>, String> {
    if wasm.len() < 8 || &wasm[0..4] != b"\0asm" {
        return Err("input bytes are not a valid WebAssembly binary".to_string());
    }
    if &wasm[4..8] == b"\x01\x00\x00\x00" {
        return Ok(wasm.to_vec());
    }

    for payload in Parser::new(0).parse_all(wasm) {
        let payload = payload.map_err(|e| format!("failed to parse component WASM: {e}"))?;
        if let Payload::ModuleSection {
            unchecked_range, ..
        } = payload
        {
            return Ok(wasm[unchecked_range].to_vec());
        }
    }
    Err("no core WebAssembly module found inside business component".to_string())
}

#[derive(Clone)]
struct CoreFuncSig {
    params: Vec<ValType>,
    results: Vec<ValType>,
}

struct ParsedCoreModule {
    types: Vec<CoreFuncSig>,
    imported_func_types: Vec<u32>,
    defined_func_types: Vec<u32>,
    exports: Vec<(String, ExportKind, u32)>,
    code_bodies: Vec<Vec<u8>>,
    other_sections: Vec<(u8, Vec<u8>)>,
}

fn convert_val_type(ty: ParserValType) -> Result<ValType, String> {
    match ty {
        ParserValType::I32 => Ok(ValType::I32),
        ParserValType::I64 => Ok(ValType::I64),
        ParserValType::F32 => Ok(ValType::F32),
        ParserValType::F64 => Ok(ValType::F64),
        other => Err(format!("unsupported core WASM value type: {other:?}")),
    }
}

fn matches_export_name(export_name: &str, target: &str) -> bool {
    let target_kebab = target.replace('_', "-");
    export_name == target
        || export_name == target_kebab
        || export_name.ends_with(&format!("#{target}"))
        || export_name.ends_with(&format!("#{target_kebab}"))
}

fn infer_scalar_return(sig: &CoreFuncSig, fn_name: &str) -> Result<AdapterScalarType, String> {
    match sig.results.as_slice() {
        [ValType::I32] => Ok(AdapterScalarType::I32),
        [ValType::I64] => Ok(AdapterScalarType::I64),
        other => Err(format!(
            "deterministic WASI adapter supports functions returning i32, i64, or bool; '{fn_name}' returns {other:?}"
        )),
    }
}

fn resolve_target_function(
    parsed: &ParsedCoreModule,
    function_name: &str,
) -> Result<(u32, CoreFuncSig), String> {
    let target_func_idx = parsed
        .exports
        .iter()
        .find(|(name, kind, _)| {
            *kind == ExportKind::Func && matches_export_name(name, function_name)
        })
        .map(|(_, _, idx)| *idx)
        .ok_or_else(|| {
            format!("exported function '{function_name}' not found in business core module")
        })?;

    let num_imports = parsed.imported_func_types.len();
    let target_ty_idx = if (target_func_idx as usize) < num_imports {
        parsed.imported_func_types[target_func_idx as usize]
    } else {
        *parsed
            .defined_func_types
            .get(target_func_idx as usize - num_imports)
            .ok_or_else(|| format!("invalid function index {target_func_idx}"))?
    };

    let target_sig = parsed
        .types
        .get(target_ty_idx as usize)
        .ok_or_else(|| format!("invalid function type index {target_ty_idx}"))?
        .clone();

    let params_ok = target_sig.params.len() <= 4
        && target_sig
            .params
            .iter()
            .all(|t| matches!(*t, ValType::I32 | ValType::I64));
    let results_ok = target_sig.results.len() == 1
        && matches!(target_sig.results[0], ValType::I32 | ValType::I64);

    if !params_ok || !results_ok {
        return Err(format!(
            "deterministic WASI adapter supports 0..=4 i32/i64/bool params returning i32/i64/bool; '{}' has {:?} -> {:?}",
            function_name, target_sig.params, target_sig.results
        ));
    }

    Ok((target_func_idx, target_sig))
}

#[allow(clippy::too_many_lines)]
fn parse_core_module(core_wasm: &[u8]) -> Result<ParsedCoreModule, String> {
    let mut types: Vec<CoreFuncSig> = Vec::new();
    let mut imported_func_types: Vec<u32> = Vec::new();
    let mut defined_func_types: Vec<u32> = Vec::new();
    let mut exports: Vec<(String, ExportKind, u32)> = Vec::new();
    let mut code_bodies: Vec<Vec<u8>> = Vec::new();
    let mut other_sections: Vec<(u8, Vec<u8>)> = Vec::new();

    for payload in Parser::new(0).parse_all(core_wasm) {
        let payload = payload.map_err(|e| format!("failed to parse business core module: {e}"))?;
        match payload {
            Payload::TypeSection(reader) => {
                for rec_group in reader {
                    let rec_group = rec_group.map_err(|e| format!("type section error: {e}"))?;
                    for sub_ty in rec_group.into_types() {
                        if let wasmparser::CompositeInnerType::Func(func_ty) =
                            sub_ty.composite_type.inner
                        {
                            let params = func_ty
                                .params()
                                .iter()
                                .copied()
                                .map(convert_val_type)
                                .collect::<Result<Vec<_>, _>>()?;
                            let results = func_ty
                                .results()
                                .iter()
                                .copied()
                                .map(convert_val_type)
                                .collect::<Result<Vec<_>, _>>()?;
                            types.push(CoreFuncSig { params, results });
                        }
                    }
                }
            }
            Payload::ImportSection(reader) => {
                let raw = core_wasm[reader.range()].to_vec();
                for imp in reader {
                    let imp = imp.map_err(|e| format!("import section error: {e}"))?;
                    if let wasmparser::TypeRef::Func(ty_idx) = imp.ty {
                        imported_func_types.push(ty_idx);
                    }
                }
                other_sections.push((wasm_encoder::SectionId::Import as u8, raw));
            }
            Payload::FunctionSection(reader) => {
                for ty_idx in reader {
                    defined_func_types
                        .push(ty_idx.map_err(|e| format!("function section error: {e}"))?);
                }
            }
            Payload::ExportSection(reader) => {
                for exp in reader {
                    let exp = exp.map_err(|e| format!("export section error: {e}"))?;
                    let kind = match exp.kind {
                        ExternalKind::Func => ExportKind::Func,
                        ExternalKind::Table => ExportKind::Table,
                        ExternalKind::Memory => ExportKind::Memory,
                        ExternalKind::Global => ExportKind::Global,
                        ExternalKind::Tag => ExportKind::Tag,
                    };
                    exports.push((exp.name.to_string(), kind, exp.index));
                }
            }
            Payload::CodeSectionEntry(body) => {
                let range = body.range();
                code_bodies.push(core_wasm[range].to_vec());
            }
            Payload::TableSection(r) => {
                other_sections.push((
                    wasm_encoder::SectionId::Table as u8,
                    core_wasm[r.range()].to_vec(),
                ));
            }
            Payload::MemorySection(r) => {
                other_sections.push((
                    wasm_encoder::SectionId::Memory as u8,
                    core_wasm[r.range()].to_vec(),
                ));
            }
            Payload::GlobalSection(r) => {
                other_sections.push((
                    wasm_encoder::SectionId::Global as u8,
                    core_wasm[r.range()].to_vec(),
                ));
            }
            Payload::ElementSection(r) => {
                other_sections.push((
                    wasm_encoder::SectionId::Element as u8,
                    core_wasm[r.range()].to_vec(),
                ));
            }
            Payload::DataSection(r) => {
                other_sections.push((
                    wasm_encoder::SectionId::Data as u8,
                    core_wasm[r.range()].to_vec(),
                ));
            }
            _ => {}
        }
    }

    Ok(ParsedCoreModule {
        types,
        imported_func_types,
        defined_func_types,
        exports,
        code_bodies,
        other_sections,
    })
}

/// Re-encodes the pure business core module adding canonical:
/// - `eval_route(route_id: i32, a0: i64, a1: i64, a2: i64, a3: i64) -> i64`
/// - `config_len() -> i32`
/// - `config_byte(idx: i32) -> i32`
///
/// Uses flat control flow (nesting depth 1) and zero linear memory, avoiding any collision
/// with the business module's own memory.
#[allow(clippy::too_many_lines)]
fn build_business_bridge_core_multi(
    parsed: &ParsedCoreModule,
    targets: &[(u32, CoreFuncSig)],
    config_bytes: &[u8],
) -> Result<Vec<u8>, String> {
    let eval_ty_idx =
        u32::try_from(parsed.types.len()).map_err(|_| "type section overflow".to_string())?;
    let cfg_len_ty_idx = eval_ty_idx + 1;
    let cfg_byte_ty_idx = eval_ty_idx + 2;

    let mut type_sec = TypeSection::new();
    for sig in &parsed.types {
        type_sec
            .ty()
            .function(sig.params.iter().copied(), sig.results.iter().copied());
    }
    type_sec.ty().function(
        [
            ValType::I32,
            ValType::I64,
            ValType::I64,
            ValType::I64,
            ValType::I64,
        ],
        [ValType::I64],
    );
    type_sec.ty().function([], [ValType::I32]);
    type_sec.ty().function([ValType::I32], [ValType::I32]);

    let num_imports = parsed.imported_func_types.len();
    let eval_func_idx = u32::try_from(num_imports + parsed.defined_func_types.len())
        .map_err(|_| "function index overflow".to_string())?;
    let cfg_len_func_idx = eval_func_idx + 1;
    let cfg_byte_func_idx = eval_func_idx + 2;

    let mut func_sec = FunctionSection::new();
    for ty_idx in &parsed.defined_func_types {
        func_sec.function(*ty_idx);
    }
    func_sec.function(eval_ty_idx);
    func_sec.function(cfg_len_ty_idx);
    func_sec.function(cfg_byte_ty_idx);

    let cabi_realloc_idx = parsed
        .exports
        .iter()
        .find(|(name, kind, _)| *kind == ExportKind::Func && name == "cabi_realloc")
        .map(|(_, _, idx)| *idx);

    let mut export_sec = ExportSection::new();
    for (name, kind, idx) in &parsed.exports {
        if *kind == ExportKind::Memory {
            continue;
        }
        if name != "eval_route"
            && name != "config_len"
            && name != "config_byte"
            && name != "cabi_realloc"
        {
            export_sec.export(name, *kind, *idx);
        }
    }
    export_sec.export("eval_route", ExportKind::Func, eval_func_idx);
    export_sec.export("config_len", ExportKind::Func, cfg_len_func_idx);
    export_sec.export("config_byte", ExportKind::Func, cfg_byte_func_idx);

    let mut code_sec = CodeSection::new();
    for (def_idx, raw_body) in parsed.code_bodies.iter().enumerate() {
        let abs_idx = u32::try_from(num_imports + def_idx).unwrap_or(u32::MAX);
        if cabi_realloc_idx == Some(abs_idx) {
            // Strip memory instructions from unused `cabi_realloc` so `wit-component` accepts
            // the scalar business bridge without a locally-defined memory.
            let mut stub = Function::new([]);
            stub.instruction(&Instruction::I32Const(0));
            stub.instruction(&Instruction::End);
            code_sec.function(&stub);
        } else {
            code_sec.raw(raw_body);
        }
    }

    // eval_route(route_id, a0, a1, a2, a3) -> i64
    let mut eval_fn = Function::new([]);
    for (route_id, (target_func_idx, sig)) in targets.iter().enumerate() {
        let rid = i32::try_from(route_id).map_err(|_| "route count overflow".to_string())?;
        eval_fn.instruction(&Instruction::LocalGet(0));
        eval_fn.instruction(&Instruction::I32Const(rid));
        eval_fn.instruction(&Instruction::I32Eq);
        eval_fn.instruction(&Instruction::If(BlockType::Empty));
        for (p_idx, p_ty) in sig.params.iter().enumerate() {
            let local_idx = u32::try_from(p_idx + 1).map_err(|_| "param overflow".to_string())?;
            eval_fn.instruction(&Instruction::LocalGet(local_idx));
            if *p_ty == ValType::I32 {
                eval_fn.instruction(&Instruction::I32WrapI64);
            }
        }
        eval_fn.instruction(&Instruction::Call(*target_func_idx));
        if sig.results[0] == ValType::I32 {
            eval_fn.instruction(&Instruction::I64ExtendI32S);
        }
        eval_fn.instruction(&Instruction::Return);
        eval_fn.instruction(&Instruction::End);
    }
    eval_fn.instruction(&Instruction::I64Const(0));
    eval_fn.instruction(&Instruction::End);
    code_sec.function(&eval_fn);

    // config_len() -> i32
    let cfg_len_i32 =
        i32::try_from(config_bytes.len()).map_err(|_| "adapter config length overflow")?;
    let mut cfg_len_fn = Function::new([]);
    cfg_len_fn.instruction(&Instruction::I32Const(cfg_len_i32));
    cfg_len_fn.instruction(&Instruction::End);
    code_sec.function(&cfg_len_fn);

    // config_byte(idx: i32) -> i32
    let mut cfg_byte_fn = Function::new([]);
    for (i, &b) in config_bytes.iter().enumerate() {
        let idx_i32 = i32::try_from(i).map_err(|_| "adapter config index overflow")?;
        cfg_byte_fn.instruction(&Instruction::LocalGet(0));
        cfg_byte_fn.instruction(&Instruction::I32Const(idx_i32));
        cfg_byte_fn.instruction(&Instruction::I32Eq);
        cfg_byte_fn.instruction(&Instruction::If(BlockType::Empty));
        cfg_byte_fn.instruction(&Instruction::I32Const(i32::from(b)));
        cfg_byte_fn.instruction(&Instruction::Return);
        cfg_byte_fn.instruction(&Instruction::End);
    }
    cfg_byte_fn.instruction(&Instruction::I32Const(-1));
    cfg_byte_fn.instruction(&Instruction::End);
    code_sec.function(&cfg_byte_fn);

    // Emit sections in canonical WebAssembly binary order.
    let mut module = Module::new();
    module.section(&type_sec);
    for (id, data) in &parsed.other_sections {
        if *id == wasm_encoder::SectionId::Import as u8 {
            module.section(&RawSection { id: *id, data });
        }
    }
    module.section(&func_sec);
    for target_id in [
        wasm_encoder::SectionId::Table as u8,
        wasm_encoder::SectionId::Global as u8,
    ] {
        for (id, data) in &parsed.other_sections {
            if *id == target_id {
                module.section(&RawSection { id: *id, data });
            }
        }
    }
    module.section(&export_sec);
    for (id, data) in &parsed.other_sections {
        if *id == wasm_encoder::SectionId::Element as u8 {
            module.section(&RawSection { id: *id, data });
        }
    }
    module.section(&code_sec);

    Ok(module.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compile_ir_to_wasm, sha256_hex, validate_wasm_bytes};

    fn sample_multi_function_business_component() -> Vec<u8> {
        let ir: serde_json::Value = serde_json::json!({
            "ir_version": "1.0",
            "spec_version": 1,
            "functions": [
                {
                    "name": "compute_discount",
                    "export": true,
                    "requirements": ["REQ-DISCOUNT-01"],
                    "params": [
                        { "name": "subtotal", "type": "i32" },
                        { "name": "discount", "type": "i32" }
                    ],
                    "returns": "i32",
                    "body": {
                        "op": "sub",
                        "left": { "op": "param", "name": "subtotal" },
                        "right": { "op": "param", "name": "discount" }
                    }
                },
                {
                    "name": "compute_tax",
                    "export": true,
                    "requirements": ["REQ-TAX-01"],
                    "params": [
                        { "name": "amount", "type": "i64" },
                        { "name": "rate_pct", "type": "i64" }
                    ],
                    "returns": "i64",
                    "body": {
                        "op": "div_s",
                        "left": {
                            "op": "mul",
                            "left": { "op": "param", "name": "amount" },
                            "right": { "op": "param", "name": "rate_pct" }
                        },
                        "right": { "op": "const", "type": "i64", "value": 100 }
                    }
                },
                {
                    "name": "is_vip_eligible",
                    "export": true,
                    "requirements": ["REQ-VIP-01"],
                    "params": [
                        { "name": "orders", "type": "i32" },
                        { "name": "active", "type": "bool" }
                    ],
                    "returns": "bool",
                    "body": {
                        "op": "and",
                        "left": {
                            "op": "gte_s",
                            "left": { "op": "param", "name": "orders" },
                            "right": { "op": "const", "type": "i32", "value": 5 }
                        },
                        "right": { "op": "param", "name": "active" }
                    }
                }
            ]
        });
        compile_ir_to_wasm(&ir).expect("compile sample multi-function business core")
    }

    #[test]
    fn wi036_wasi_http_adapter_composition_is_valid_and_deterministic() {
        let business = sample_multi_function_business_component();
        let a = compose_wasi_http_adapter(&business, "compute_discount")
            .expect("compose wasi-http adapter");
        let b = compose_wasi_http_adapter(&business, "compute_discount")
            .expect("compose wasi-http adapter second run");

        assert_eq!(
            sha256_hex(&a),
            sha256_hex(&b),
            "must be bit-for-bit deterministic"
        );
        validate_wasm_bytes(&a).expect("composed WASI HTTP component must validate");
    }

    #[test]
    fn wi036_wasi_cli_adapter_composition_is_valid_and_deterministic() {
        let business = sample_multi_function_business_component();
        let a = compose_wasi_cli_adapter(&business, "compute_discount")
            .expect("compose wasi-cli adapter");
        let b = compose_wasi_cli_adapter(&business, "compute_discount")
            .expect("compose wasi-cli adapter second run");

        assert_eq!(
            sha256_hex(&a),
            sha256_hex(&b),
            "must be bit-for-bit deterministic"
        );
        validate_wasm_bytes(&a).expect("composed WASI CLI component must validate");
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn wi040_multiroute_http_and_cli_adapters_are_valid_and_deterministic() {
        let business = sample_multi_function_business_component();
        let routes = vec![
            HttpAdapterRoute {
                method: "POST".to_string(),
                path: "/discount".to_string(),
                function: "compute_discount".to_string(),
                inputs: vec![
                    HttpAdapterInput {
                        source: "body".to_string(),
                        name: "subtotal".to_string(),
                        ty: AdapterScalarType::I32,
                    },
                    HttpAdapterInput {
                        source: "body".to_string(),
                        name: "discount".to_string(),
                        ty: AdapterScalarType::I32,
                    },
                ],
                return_type: Some(AdapterScalarType::I32),
                status: 200,
                content_type: "application/json".to_string(),
                strict_body: true,
            },
            HttpAdapterRoute {
                method: "GET".to_string(),
                path: "/tax/{amount}".to_string(),
                function: "compute_tax".to_string(),
                inputs: vec![
                    HttpAdapterInput {
                        source: "path".to_string(),
                        name: "amount".to_string(),
                        ty: AdapterScalarType::I64,
                    },
                    HttpAdapterInput {
                        source: "query".to_string(),
                        name: "rate".to_string(),
                        ty: AdapterScalarType::I64,
                    },
                ],
                return_type: Some(AdapterScalarType::I64),
                status: 200,
                content_type: "application/json".to_string(),
                strict_body: true,
            },
            HttpAdapterRoute {
                method: "POST".to_string(),
                path: "/vip".to_string(),
                function: "is_vip_eligible".to_string(),
                inputs: vec![
                    HttpAdapterInput {
                        source: "header".to_string(),
                        name: "x-orders".to_string(),
                        ty: AdapterScalarType::I32,
                    },
                    HttpAdapterInput {
                        source: "body".to_string(),
                        name: "active".to_string(),
                        ty: AdapterScalarType::Bool,
                    },
                ],
                return_type: Some(AdapterScalarType::Bool),
                status: 200,
                content_type: "application/json".to_string(),
                strict_body: true,
            },
        ];

        let http_a =
            compose_wasi_http_routes_adapter(&business, &routes).expect("compose multi-route http");
        let http_b = compose_wasi_http_routes_adapter(&business, &routes)
            .expect("compose multi-route http second run");
        assert_eq!(sha256_hex(&http_a), sha256_hex(&http_b));
        validate_wasm_bytes(&http_a).expect("composed multi-route WASI HTTP must validate");

        let cmds = vec![
            CliAdapterCommand {
                name: "discount".to_string(),
                description: "Compute net price".to_string(),
                function: "compute_discount".to_string(),
                args: vec![
                    CliAdapterArg {
                        is_option: false,
                        name: "subtotal".to_string(),
                        ty: AdapterScalarType::I32,
                        required: true,
                        default: None,
                    },
                    CliAdapterArg {
                        is_option: true,
                        name: "discount".to_string(),
                        ty: AdapterScalarType::I32,
                        required: false,
                        default: Some("0".to_string()),
                    },
                ],
                return_type: Some(AdapterScalarType::I32),
            },
            CliAdapterCommand {
                name: "vip".to_string(),
                description: "Check VIP eligibility".to_string(),
                function: "is_vip_eligible".to_string(),
                args: vec![
                    CliAdapterArg {
                        is_option: false,
                        name: "orders".to_string(),
                        ty: AdapterScalarType::I32,
                        required: true,
                        default: None,
                    },
                    CliAdapterArg {
                        is_option: true,
                        name: "active".to_string(),
                        ty: AdapterScalarType::Bool,
                        required: false,
                        default: Some("true".to_string()),
                    },
                ],
                return_type: Some(AdapterScalarType::Bool),
            },
        ];

        let cli_a =
            compose_wasi_cli_commands_adapter(&business, &cmds).expect("compose multi-command cli");
        let cli_b = compose_wasi_cli_commands_adapter(&business, &cmds)
            .expect("compose multi-command cli second run");
        assert_eq!(sha256_hex(&cli_a), sha256_hex(&cli_b));
        validate_wasm_bytes(&cli_a).expect("composed multi-command WASI CLI must validate");
    }
}
