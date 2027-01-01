//! Core IR data types for Semantic IR v0.5.
//!
//! Migrated verbatim from `_reference/poc-agent-native/crates/irtool/src/lib.rs`
//! (lines 23-108), per matriz de extracción C-01. Semantics are preserved
//! 1:1 with the POC; any evolution to v0.6 (see ADR-003) happens under
//! an explicit flag in a dedicated Work Item.

use std::collections::HashSet;

/// Primitive and user-defined types supported by Semantic IR (v0.5/v0.6 stable, v0.7 experimental).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IrType {
    /// 32-bit signed integer.
    I32,
    /// 64-bit signed integer (Semantic IR v0.7, experimental).
    I64,
    /// Boolean.
    Bool,
    /// UTF-8 string (Semantic IR v0.6+, stable per ADR-010).
    String,
    /// Typed flat result `result<ok, err>` (Semantic IR v0.6+, stable per ADR-010).
    Result {
        ok: Box<IrType>,
        err: Box<IrType>,
        repr: String,
    },
    /// Typed flat option `option<T>` (Semantic IR v0.7+, experimental).
    Option { inner: Box<IrType>, repr: String },
    /// Typed flat list `list<T>` (Semantic IR v0.8, experimental, ADR-012).
    List { elem: Box<IrType>, repr: String },
    /// A record type defined in the current IR document, identified by name.
    Record(String),
}

impl IrType {
    /// Constructs a canonical `result<ok, err>` IR type.
    #[must_use]
    pub fn result(ok: IrType, err: IrType) -> Self {
        let repr = format!("result<{}, {}>", ok.as_str(), err.as_str());
        Self::Result {
            ok: Box::new(ok),
            err: Box::new(err),
            repr,
        }
    }

    /// Constructs a canonical `option<inner>` IR type.
    #[must_use]
    pub fn option(inner: IrType) -> Self {
        let repr = format!("option<{}>", inner.as_str());
        Self::Option {
            inner: Box::new(inner),
            repr,
        }
    }

    /// Constructs a canonical `list<elem>` IR type.
    #[must_use]
    pub fn list(elem: IrType) -> Self {
        let repr = format!("list<{}>", elem.as_str());
        Self::List {
            elem: Box::new(elem),
            repr,
        }
    }

    /// Returns the canonical textual representation of the type.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            IrType::I32 => "i32",
            IrType::I64 => "i64",
            IrType::Bool => "bool",
            IrType::String => "string",
            IrType::Result { repr, .. }
            | IrType::Option { repr, .. }
            | IrType::List { repr, .. } => repr.as_str(),
            IrType::Record(name) => name.as_str(),
        }
    }

    /// Parses a type name against the set of record types known to the
    /// current v0.5 verification context. Returns `None` for unknown names.
    #[must_use]
    pub fn from_str(s: &str, known_records: &HashSet<String>) -> Option<Self> {
        Self::from_str_for_version(s, known_records, "0.5")
    }

    /// Parses a type name for a specific `ir_version`.
    ///
    /// - In `v0.1..=v0.5`, only `i32`, `bool`, and declared record names are accepted.
    /// - In `v0.6` (stable per ADR-010), `string` and flat `result<ok, err>` are also accepted.
    /// - In `v0.7` (`--experimental`), `i64` and flat `option<T>` are also accepted (and `i64` is allowed inside `result`/`option`).
    #[must_use]
    pub fn from_str_for_version(
        s: &str,
        known_records: &HashSet<String>,
        ir_version: &str,
    ) -> Option<Self> {
        let trimmed = s.trim();
        let is_v06_plus = matches!(ir_version, "0.6" | "0.7" | "0.8" | "0.9" | "1.0");
        let is_v07_plus = matches!(ir_version, "0.7" | "0.8" | "0.9" | "1.0");
        let is_v08_plus = matches!(ir_version, "0.8" | "0.9" | "1.0");
        match trimmed {
            "i32" => Some(IrType::I32),
            "i64" if is_v07_plus => Some(IrType::I64),
            "bool" => Some(IrType::Bool),
            "string" if is_v06_plus => Some(IrType::String),
            other if is_v06_plus && other.starts_with("result<") && other.ends_with('>') => {
                let inner = &other["result<".len()..other.len() - 1];
                let (ok_raw, err_raw) = inner.split_once(',')?;
                let ok_ty = Self::parse_payload_type(ok_raw.trim(), known_records, is_v07_plus)?;
                let err_ty = Self::parse_payload_type(err_raw.trim(), known_records, is_v07_plus)?;
                Some(IrType::result(ok_ty, err_ty))
            }
            other if is_v07_plus && other.starts_with("option<") && other.ends_with('>') => {
                let inner = &other["option<".len()..other.len() - 1];
                let inner_ty = Self::parse_payload_type(inner.trim(), known_records, true)?;
                Some(IrType::option(inner_ty))
            }
            other if is_v08_plus && other.starts_with("list<") && other.ends_with('>') => {
                let elem_raw = other["list<".len()..other.len() - 1].trim();
                let elem_ty = match elem_raw {
                    "i32" => IrType::I32,
                    "i64" => IrType::I64,
                    "bool" => IrType::Bool,
                    _ => return None,
                };
                Some(IrType::list(elem_ty))
            }
            other if known_records.contains(other) => Some(IrType::Record(other.to_string())),
            _ => None,
        }
    }

    fn parse_payload_type(
        s: &str,
        known_records: &HashSet<String>,
        allow_i64: bool,
    ) -> Option<Self> {
        match s {
            "i32" => Some(IrType::I32),
            "i64" if allow_i64 => Some(IrType::I64),
            "bool" => Some(IrType::Bool),
            "string" => Some(IrType::String),
            other if known_records.contains(other) => Some(IrType::Record(other.to_string())),
            _ => None,
        }
    }
}

/// Signature of a host import consumed by an IR module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportSignature {
    pub module: String,
    pub name: String,
    pub capability: String,
    pub wit_interface: Option<String>,
    pub params: Vec<(String, IrType)>,
    pub returns: IrType,
    pub index: u32,
}

/// A record (struct-like) type defined in the IR document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordDef {
    pub name: String,
    pub fields: Vec<(String, IrType)>,
}

/// WIT contract metadata declared by the IR document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WitContractDef {
    pub package: String,
    pub world: String,
    pub export_interface: String,
    pub import_interfaces: Vec<String>,
    pub wit_file: Option<String>,
}

/// Signature of a function declared in the IR document.
#[derive(Debug, Clone)]
pub struct FuncSignature {
    pub name: String,
    pub export: bool,
    pub wit_interface: Option<String>,
    pub params: Vec<(String, IrType)>,
    pub returns: IrType,
    pub index: u32,
}
