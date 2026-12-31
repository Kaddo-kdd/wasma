//! Static inspection of WebAssembly Component Model and Core WASM artifacts.
//!
//! Inspection reads metadata directly from Wasmtime's compiled type tables
//! without instantiating the artifact or executing any guest code.

use serde::Serialize;
use wasmtime::component::types::{ComponentFunc, ComponentItem, Type};
use wasmtime::{ExternType, ValType};

use crate::engine::{Component, Payload};

/// Schema version for [`ComponentInspection`] machine-readable output.
pub const INSPECTION_SCHEMA_VERSION: &str = "1.0";

/// Classification of a loaded WebAssembly artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArtifactType {
    /// WebAssembly Component Model artifact with WIT interfaces.
    ComponentModel,
    /// Core WebAssembly module.
    CoreWasm,
}

impl std::fmt::Display for ArtifactType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ComponentModel => write!(f, "component-model"),
            Self::CoreWasm => write!(f, "core-wasm"),
        }
    }
}

/// A typed parameter of an exported or imported function.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParamDescriptor {
    /// Parameter name (from WIT contract or positional `argN` for Core WASM).
    pub name: String,
    /// Canonical type string (e.g. `s32`, `bool`, `string`, `record { ... }`).
    #[serde(rename = "type")]
    pub type_name: String,
}

/// Signature of a callable function discovered in an artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FunctionSignature {
    /// Full callable name accepted by `Component::invoke` and `wasma run --function`.
    /// For WIT interface exports this is `interface#function`; for top-level exports it is `function`.
    pub full_name: String,
    /// Local function name.
    pub name: String,
    /// Enclosing WIT interface name, if exported inside a WIT interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interface: Option<String>,
    /// Ordered function parameters.
    pub params: Vec<ParamDescriptor>,
    /// Ordered return types (empty for void functions).
    pub results: Vec<String>,
}

/// A declared import of a WebAssembly artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportDescriptor {
    /// Import identifier (WIT interface/item name or Core WASM `module::name`).
    pub name: String,
    /// Import kind (`instance`, `func`, `type`, `resource`, `memory`, `table`, `global`, etc.).
    pub kind: String,
    /// For Core WASM imports, the imported module name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
    /// Functions declared inside an imported WIT interface, if applicable.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub functions: Vec<FunctionSignature>,
}

/// A declared export of a WebAssembly artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportDescriptor {
    /// Export identifier (WIT interface name or top-level export name).
    pub name: String,
    /// Export kind (`instance`, `func`, `type`, `resource`, `memory`, `table`, `global`, etc.).
    pub kind: String,
    /// Functions exported inside a WIT interface, if applicable.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub functions: Vec<FunctionSignature>,
}

/// Complete static inspection report for a WebAssembly artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComponentInspection {
    /// Schema version of this inspection payload.
    pub schema_version: String,
    /// Artifact format (`component-model` or `core-wasm`).
    pub artifact_type: ArtifactType,
    /// All declared imports in deterministic order.
    pub imports: Vec<ImportDescriptor>,
    /// All declared exports in deterministic order.
    pub exports: Vec<ExportDescriptor>,
    /// Flattened list of all callable exported functions in deterministic order.
    pub functions: Vec<FunctionSignature>,
}

impl Component {
    /// Statically inspects the loaded WebAssembly artifact without instantiating
    /// it or executing any guest code.
    #[must_use]
    pub fn inspect(&self) -> ComponentInspection {
        match &self.payload {
            Payload::Component(component) => inspect_component(&self.engine, component),
            Payload::Module(module) => inspect_core_module(module),
        }
    }
}

fn inspect_component(
    engine: &wasmtime::Engine,
    component: &wasmtime::component::Component,
) -> ComponentInspection {
    let ty = component.component_type();

    let mut imports = Vec::new();
    for (name, item) in ty.imports(engine) {
        let kind = component_item_kind(&item).to_string();
        let functions = match &item {
            ComponentItem::ComponentInstance(inst) => {
                let mut fns = Vec::new();
                for (op_name, op_item) in inst.exports(engine) {
                    if let ComponentItem::ComponentFunc(func) = op_item {
                        fns.push(describe_component_func(Some(name), op_name, &func));
                    }
                }
                fns.sort_by(|a, b| a.full_name.cmp(&b.full_name));
                fns
            }
            ComponentItem::ComponentFunc(func) => {
                vec![describe_component_func(None, name, func)]
            }
            _ => Vec::new(),
        };
        imports.push(ImportDescriptor {
            name: name.to_string(),
            kind,
            module: None,
            functions,
        });
    }
    imports.sort_by(|a, b| a.name.cmp(&b.name));

    let mut exports = Vec::new();
    let mut functions = Vec::new();
    for (name, item) in ty.exports(engine) {
        let kind = component_item_kind(&item).to_string();
        let iface_fns = match &item {
            ComponentItem::ComponentInstance(inst) => {
                let mut fns = Vec::new();
                for (op_name, op_item) in inst.exports(engine) {
                    if let ComponentItem::ComponentFunc(func) = op_item {
                        let sig = describe_component_func(Some(name), op_name, &func);
                        functions.push(sig.clone());
                        fns.push(sig);
                    }
                }
                fns.sort_by(|a, b| a.full_name.cmp(&b.full_name));
                fns
            }
            ComponentItem::ComponentFunc(func) => {
                let sig = describe_component_func(None, name, func);
                functions.push(sig.clone());
                vec![sig]
            }
            _ => Vec::new(),
        };
        exports.push(ExportDescriptor {
            name: name.to_string(),
            kind,
            functions: iface_fns,
        });
    }
    exports.sort_by(|a, b| a.name.cmp(&b.name));
    functions.sort_by(|a, b| a.full_name.cmp(&b.full_name));

    ComponentInspection {
        schema_version: INSPECTION_SCHEMA_VERSION.to_string(),
        artifact_type: ArtifactType::ComponentModel,
        imports,
        exports,
        functions,
    }
}

fn inspect_core_module(module: &wasmtime::Module) -> ComponentInspection {
    let mut imports = Vec::new();
    for imp in module.imports() {
        let kind = extern_type_kind(&imp.ty()).to_string();
        let full_name = format!("{}::{}", imp.module(), imp.name());
        let functions = match imp.ty() {
            ExternType::Func(func_ty) => {
                vec![describe_core_func(&full_name, imp.name(), &func_ty)]
            }
            _ => Vec::new(),
        };
        imports.push(ImportDescriptor {
            name: full_name,
            kind,
            module: Some(imp.module().to_string()),
            functions,
        });
    }
    imports.sort_by(|a, b| a.name.cmp(&b.name));

    let mut exports = Vec::new();
    let mut functions = Vec::new();
    for exp in module.exports() {
        let kind = extern_type_kind(&exp.ty()).to_string();
        let exp_fns = match exp.ty() {
            ExternType::Func(func_ty) => {
                let sig = describe_core_func(exp.name(), exp.name(), &func_ty);
                functions.push(sig.clone());
                vec![sig]
            }
            _ => Vec::new(),
        };
        exports.push(ExportDescriptor {
            name: exp.name().to_string(),
            kind,
            functions: exp_fns,
        });
    }
    exports.sort_by(|a, b| a.name.cmp(&b.name));
    functions.sort_by(|a, b| a.full_name.cmp(&b.full_name));

    ComponentInspection {
        schema_version: INSPECTION_SCHEMA_VERSION.to_string(),
        artifact_type: ArtifactType::CoreWasm,
        imports,
        exports,
        functions,
    }
}

fn describe_component_func(
    interface: Option<&str>,
    name: &str,
    func: &ComponentFunc,
) -> FunctionSignature {
    let full_name = match interface {
        Some(iface) => format!("{iface}#{name}"),
        None => name.to_string(),
    };
    let params = func
        .params()
        .map(|(param_name, param_ty)| ParamDescriptor {
            name: param_name.to_string(),
            type_name: format_component_type(&param_ty),
        })
        .collect();
    let results = func
        .results()
        .map(|res_ty| format_component_type(&res_ty))
        .collect();
    FunctionSignature {
        full_name,
        name: name.to_string(),
        interface: interface.map(ToString::to_string),
        params,
        results,
    }
}

fn describe_core_func(
    full_name: &str,
    name: &str,
    func_ty: &wasmtime::FuncType,
) -> FunctionSignature {
    let params = func_ty
        .params()
        .enumerate()
        .map(|(idx, ty)| ParamDescriptor {
            name: format!("arg{idx}"),
            type_name: format_core_val_type(&ty).to_string(),
        })
        .collect();
    let results = func_ty
        .results()
        .map(|ty| format_core_val_type(&ty).to_string())
        .collect();
    FunctionSignature {
        full_name: full_name.to_string(),
        name: name.to_string(),
        interface: None,
        params,
        results,
    }
}

fn component_item_kind(item: &ComponentItem) -> &'static str {
    match item {
        ComponentItem::ComponentFunc(_) => "func",
        ComponentItem::CoreFunc(_) => "core-func",
        ComponentItem::Module(_) => "module",
        ComponentItem::Component(_) => "component",
        ComponentItem::ComponentInstance(_) => "instance",
        ComponentItem::Type(_) => "type",
        ComponentItem::Resource(_) => "resource",
    }
}

fn extern_type_kind(ty: &ExternType) -> &'static str {
    match ty {
        ExternType::Func(_) => "func",
        ExternType::Global(_) => "global",
        ExternType::Table(_) => "table",
        ExternType::Memory(_) => "memory",
    }
}

fn format_core_val_type(ty: &ValType) -> &'static str {
    match ty {
        ValType::I32 => "i32",
        ValType::I64 => "i64",
        ValType::F32 => "f32",
        ValType::F64 => "f64",
        ValType::V128 => "v128",
        ValType::Ref(_) => "ref",
    }
}

fn format_component_type(ty: &Type) -> String {
    match ty {
        Type::Bool => "bool".to_string(),
        Type::S8 => "s8".to_string(),
        Type::U8 => "u8".to_string(),
        Type::S16 => "s16".to_string(),
        Type::U16 => "u16".to_string(),
        Type::S32 => "s32".to_string(),
        Type::U32 => "u32".to_string(),
        Type::S64 => "s64".to_string(),
        Type::U64 => "u64".to_string(),
        Type::Float32 => "f32".to_string(),
        Type::Float64 => "f64".to_string(),
        Type::Char => "char".to_string(),
        Type::String => "string".to_string(),
        Type::List(list) => format!("list<{}>", format_component_type(&list.ty())),
        Type::Record(record) => {
            let fields: Vec<String> = record
                .fields()
                .map(|field| format!("{}: {}", field.name, format_component_type(&field.ty)))
                .collect();
            format!("record {{ {} }}", fields.join(", "))
        }
        Type::Tuple(tuple) => {
            let elems: Vec<String> = tuple.types().map(|t| format_component_type(&t)).collect();
            format!("tuple<{}>", elems.join(", "))
        }
        Type::Variant(variant) => {
            let cases: Vec<String> = variant
                .cases()
                .map(|c| match c.ty {
                    Some(t) => format!("{}({})", c.name, format_component_type(&t)),
                    None => c.name.to_string(),
                })
                .collect();
            format!("variant {{ {} }}", cases.join(", "))
        }
        Type::Enum(en) => {
            let names: Vec<&str> = en.names().collect();
            format!("enum {{ {} }}", names.join(", "))
        }
        Type::Option(opt) => format!("option<{}>", format_component_type(&opt.ty())),
        Type::Result(res) => match (res.ok(), res.err()) {
            (Some(ok), Some(err)) => format!(
                "result<{}, {}>",
                format_component_type(&ok),
                format_component_type(&err)
            ),
            (Some(ok), None) => format!("result<{}>", format_component_type(&ok)),
            (None, Some(err)) => format!("result<_, {}>", format_component_type(&err)),
            (None, None) => "result".to_string(),
        },
        Type::Flags(flags) => {
            let names: Vec<&str> = flags.names().collect();
            format!("flags {{ {} }}", names.join(", "))
        }
        Type::Own(_) => "own<resource>".to_string(),
        Type::Borrow(_) => "borrow<resource>".to_string(),
    }
}
