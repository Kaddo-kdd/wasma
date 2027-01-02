//! Deterministic WASI HTTP (`wasi:http/incoming-handler@0.2.0`) and WASI CLI
//! (`wasi:cli/run@0.2.0`) adapter composition (`WI-035` / `WI-036`).
//!
//! Composes a pure Semantic IR business component with a pre-verified `#![no_std]`
//! WASI adapter core module using `wasmparser`, `wasm-encoder`, and `wit-component` —
//! completely offline, without `rustc`/`cargo`, and with bit-for-bit deterministic SHA-256.

use wasm_encoder::{
    CodeSection, ExportKind, ExportSection, Function, FunctionSection, Instruction, Module,
    RawSection, TypeSection, ValType,
};
use wasmparser::{ExternalKind, Parser, Payload, ValType as ParserValType};

/// Pre-verified `#![no_std]` WASI HTTP Preview 2 (`wasi:http/incoming-handler@0.2.0`) core adapter.
const WASI_HTTP_ADAPTER_CORE: &[u8] = include_bytes!("../adapters/wasi_http_adapter.core.wasm");

/// Pre-verified `#![no_std]` WASI CLI Preview 2 (`wasi:cli/run@0.2.0`) core adapter.
const WASI_CLI_ADAPTER_CORE: &[u8] = include_bytes!("../adapters/wasi_cli_adapter.core.wasm");

/// Composes a pure Semantic IR `.wasm` component with the deterministic WASI HTTP adapter,
/// producing a self-contained WebAssembly Component exporting `wasi:http/incoming-handler@0.2.0`.
///
/// # Errors
///
/// Returns an actionable error string if the business component cannot be parsed, the target
/// function is missing or has an unsupported adapter signature, or component encoding fails.
pub fn compose_wasi_http_adapter(
    business_wasm: &[u8],
    function_name: &str,
) -> Result<Vec<u8>, String> {
    compose_with_adapter(WASI_HTTP_ADAPTER_CORE, business_wasm, function_name)
}

/// Composes a pure Semantic IR `.wasm` component with the deterministic WASI CLI adapter,
/// producing a self-contained WebAssembly Component exporting `wasi:cli/run@0.2.0`.
///
/// # Errors
///
/// Returns an actionable error string if the business component cannot be parsed, the target
/// function is missing or has an unsupported adapter signature, or component encoding fails.
pub fn compose_wasi_cli_adapter(
    business_wasm: &[u8],
    function_name: &str,
) -> Result<Vec<u8>, String> {
    compose_with_adapter(WASI_CLI_ADAPTER_CORE, business_wasm, function_name)
}

fn compose_with_adapter(
    adapter_core: &[u8],
    business_wasm: &[u8],
    function_name: &str,
) -> Result<Vec<u8>, String> {
    let business_core = extract_core_module(business_wasm)?;
    let bridge_core = build_business_bridge_core(&business_core, function_name)?;

    wit_component::ComponentEncoder::default()
        .module(adapter_core)
        .map_err(|e| format!("failed to load WASI adapter core module: {e}"))?
        .adapter("wasma_business", &bridge_core)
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
    // Core WASM header: \0asm \x01\x00\x00\x00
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

/// Re-encodes the pure business core module adding canonical `eval(n, a0, a1, a2, a3) -> i32`
/// and `arity() -> i32` wrapper exports pointing directly to `function_name`.
#[allow(clippy::too_many_lines)]
fn build_business_bridge_core(core_wasm: &[u8], function_name: &str) -> Result<Vec<u8>, String> {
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
            // Skip version/end/code-start/data-count/custom sections (strips `component-type:*`
            // so `wit-component` treats the business bridge strictly as a core adapter module).
            _ => {}
        }
    }

    let target_func_idx = exports
        .iter()
        .find(|(name, kind, _)| {
            *kind == ExportKind::Func && matches_export_name(name, function_name)
        })
        .map(|(_, _, idx)| *idx)
        .ok_or_else(|| {
            format!("exported function '{function_name}' not found in business core module")
        })?;

    let num_imports = imported_func_types.len();
    let target_ty_idx = if (target_func_idx as usize) < num_imports {
        imported_func_types[target_func_idx as usize]
    } else {
        *defined_func_types
            .get(target_func_idx as usize - num_imports)
            .ok_or_else(|| format!("invalid function index {target_func_idx}"))?
    };

    let target_sig = types
        .get(target_ty_idx as usize)
        .ok_or_else(|| format!("invalid function type index {target_ty_idx}"))?
        .clone();

    if target_sig.params.len() > 4
        || target_sig.params.iter().any(|t| *t != ValType::I32)
        || target_sig.results != vec![ValType::I32]
    {
        return Err(format!(
            "deterministic WASI adapter currently supports functions with 0..=4 i32 params returning i32; '{}' has {:?} -> {:?}",
            function_name, target_sig.params, target_sig.results
        ));
    }

    let arity = u32::try_from(target_sig.params.len())
        .map_err(|_| "parameter count overflow".to_string())?;
    let arity_i32 = i32::try_from(arity).map_err(|_| "parameter count overflow".to_string())?;

    // Add types for `eval(i32, i32, i32, i32, i32) -> i32` and `arity() -> i32`.
    let eval_ty_idx =
        u32::try_from(types.len()).map_err(|_| "type section overflow".to_string())?;
    let arity_ty_idx = eval_ty_idx + 1;

    let mut type_sec = TypeSection::new();
    for sig in &types {
        type_sec
            .ty()
            .function(sig.params.iter().copied(), sig.results.iter().copied());
    }
    type_sec.ty().function(
        [
            ValType::I32,
            ValType::I32,
            ValType::I32,
            ValType::I32,
            ValType::I32,
        ],
        [ValType::I32],
    );
    type_sec.ty().function([], [ValType::I32]);

    let eval_func_idx = u32::try_from(num_imports + defined_func_types.len())
        .map_err(|_| "function index overflow".to_string())?;
    let arity_func_idx = eval_func_idx + 1;

    let mut func_sec = FunctionSection::new();
    for ty_idx in &defined_func_types {
        func_sec.function(*ty_idx);
    }
    func_sec.function(eval_ty_idx);
    func_sec.function(arity_ty_idx);

    let mut export_sec = ExportSection::new();
    for (name, kind, idx) in &exports {
        if name != "eval" && name != "arity" {
            export_sec.export(name, *kind, *idx);
        }
    }
    export_sec.export("eval", ExportKind::Func, eval_func_idx);
    export_sec.export("arity", ExportKind::Func, arity_func_idx);

    let mut code_sec = CodeSection::new();
    for raw_body in &code_bodies {
        code_sec.raw(raw_body);
    }

    let mut eval_fn = Function::new([]);
    for i in 0..arity {
        eval_fn.instruction(&Instruction::LocalGet(i + 1));
    }
    eval_fn.instruction(&Instruction::Call(target_func_idx));
    eval_fn.instruction(&Instruction::End);
    code_sec.function(&eval_fn);

    let mut arity_fn = Function::new([]);
    arity_fn.instruction(&Instruction::I32Const(arity_i32));
    arity_fn.instruction(&Instruction::End);
    code_sec.function(&arity_fn);

    // Emit sections in canonical WebAssembly binary order.
    let mut module = Module::new();
    module.section(&type_sec);
    for (id, data) in &other_sections {
        if *id == wasm_encoder::SectionId::Import as u8 {
            module.section(&RawSection { id: *id, data });
        }
    }
    module.section(&func_sec);
    for target_id in [
        wasm_encoder::SectionId::Table as u8,
        wasm_encoder::SectionId::Memory as u8,
        wasm_encoder::SectionId::Global as u8,
    ] {
        for (id, data) in &other_sections {
            if *id == target_id {
                module.section(&RawSection { id: *id, data });
            }
        }
    }
    module.section(&export_sec);
    for (id, data) in &other_sections {
        if *id == wasm_encoder::SectionId::Element as u8 {
            module.section(&RawSection { id: *id, data });
        }
    }
    module.section(&code_sec);
    for (id, data) in &other_sections {
        if *id == wasm_encoder::SectionId::Data as u8 {
            module.section(&RawSection { id: *id, data });
        }
    }

    Ok(module.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compile_ir_to_wasm, sha256_hex, validate_wasm_bytes};

    fn sample_business_component() -> Vec<u8> {
        let ir: serde_json::Value = serde_json::json!({
            "ir_version": "0.1",
            "spec_version": 1,
            "functions": [{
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
            }]
        });
        compile_ir_to_wasm(&ir).expect("compile sample business core")
    }

    #[test]
    fn wi036_wasi_http_adapter_composition_is_valid_and_deterministic() {
        let business = sample_business_component();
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
        let business = sample_business_component();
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
}
