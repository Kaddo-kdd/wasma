use wasm_encoder::{
    CodeSection, EntityType, ExportKind, ExportSection, Function, FunctionSection, ImportSection,
    Instruction, Module, TypeSection, ValType,
};
use wasma_runtime::{ArtifactType, Engine, INSPECTION_SCHEMA_VERSION};

fn build_core_wasm_with_import_and_export() -> Vec<u8> {
    let mut module = Module::new();

    let mut types = TypeSection::new();
    // type 0: (i32) -> (i32)
    types.ty().function([ValType::I32], [ValType::I32]);
    // type 1: (i32, i32) -> (i32)
    types
        .ty()
        .function([ValType::I32, ValType::I32], [ValType::I32]);
    module.section(&types);

    // Import an unlinked host function; inspection must succeed without instantiating.
    let mut imports = ImportSection::new();
    imports.import("env", "host_audit", EntityType::Function(0));
    module.section(&imports);

    let mut funcs = FunctionSection::new();
    funcs.function(1);
    module.section(&funcs);

    let mut exports = ExportSection::new();
    exports.export("add_two", ExportKind::Func, 1);
    module.section(&exports);

    let mut code = CodeSection::new();
    let mut body = Function::new([]);
    body.instruction(&Instruction::LocalGet(0));
    body.instruction(&Instruction::LocalGet(1));
    body.instruction(&Instruction::I32Add);
    body.instruction(&Instruction::End);
    code.function(&body);
    module.section(&code);

    module.finish()
}

#[test]
fn inspect_core_wasm_discovers_imports_and_exports_without_executing() {
    let wasm = build_core_wasm_with_import_and_export();
    let engine = Engine::new().expect("engine");
    let component = engine.load_component(&wasm).expect("load core wasm");

    let report = component.inspect();
    assert_eq!(report.schema_version, INSPECTION_SCHEMA_VERSION);
    assert_eq!(report.artifact_type, ArtifactType::CoreWasm);

    assert_eq!(report.imports.len(), 1);
    assert_eq!(report.imports[0].name, "env::host_audit");
    assert_eq!(report.imports[0].kind, "func");
    assert_eq!(report.imports[0].module.as_deref(), Some("env"));
    assert_eq!(report.imports[0].functions.len(), 1);
    assert_eq!(report.imports[0].functions[0].params.len(), 1);
    assert_eq!(report.imports[0].functions[0].params[0].type_name, "i32");
    assert_eq!(report.imports[0].functions[0].results, vec!["i32"]);

    assert_eq!(report.functions.len(), 1);
    assert_eq!(report.functions[0].full_name, "add_two");
    assert_eq!(report.functions[0].interface, None);
    assert_eq!(report.functions[0].params.len(), 2);
    assert_eq!(report.functions[0].params[0].name, "arg0");
    assert_eq!(report.functions[0].params[0].type_name, "i32");
    assert_eq!(report.functions[0].results, vec!["i32"]);
}

#[test]
fn inspect_component_model_discovers_wit_interfaces_and_record_signatures() {
    let wasm_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/business-rules/discount_rules.wasm");
    let wasm = std::fs::read(&wasm_path).expect("read discount_rules.wasm");

    let engine = Engine::new().expect("engine");
    let component = engine.load_component(&wasm).expect("load component");

    let report = component.inspect();
    assert_eq!(report.schema_version, INSPECTION_SCHEMA_VERSION);
    assert_eq!(report.artifact_type, ArtifactType::ComponentModel);
    assert!(report.imports.is_empty());

    assert!(
        report
            .exports
            .iter()
            .any(|e| e.name == "wasma:examples/rules@0.1.0" && e.kind == "instance"),
        "expected exported WIT interface in {:?}",
        report.exports
    );

    let eval_fn = report
        .functions
        .iter()
        .find(|f| f.full_name == "wasma:examples/rules@0.1.0#evaluate-discount")
        .expect("evaluate-discount function");
    assert_eq!(
        eval_fn.interface.as_deref(),
        Some("wasma:examples/rules@0.1.0")
    );
    assert_eq!(eval_fn.name, "evaluate-discount");
    assert_eq!(eval_fn.params.len(), 3);
    assert_eq!(eval_fn.params[0].name, "order-amount-cents");
    assert_eq!(eval_fn.params[0].type_name, "s32");
    assert_eq!(eval_fn.results.len(), 1);
    assert!(
        eval_fn.results[0].starts_with("record {")
            && eval_fn.results[0].contains("status-code: s32"),
        "unexpected return type: {}",
        eval_fn.results[0]
    );

    let elig_fn = report
        .functions
        .iter()
        .find(|f| f.full_name == "wasma:examples/rules@0.1.0#is-eligible-for-tier")
        .expect("is-eligible-for-tier function");
    assert_eq!(elig_fn.params.len(), 2);
    assert_eq!(elig_fn.results, vec!["bool"]);
}
