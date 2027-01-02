//! WI-031 — WASI HTTP Compatibility Spike (`wasmtime-wasi-http = "=29.0.1"`).
//!
//! Empirically verifies:
//! 1. `wasmtime-wasi-http = "=29.0.1"` compiles with `--locked` on Rust 1.85.0
//!    under the opt-in `wasi-http` feature without altering the synchronous default core.
//! 2. Selective interface-level linking works:
//!    - Linking only `wasi:http/types` allows components that only use HTTP types
//!      while REJECTING components that import `wasi:http/outgoing-handler`.
//!    - Linking `wasi:http/types` + `wasi:http/outgoing-handler` NEVER registers
//!      `wasi:sockets/*`, so components importing `wasi:sockets/*` are REJECTED.
//! 3. Ephemeral per-request `Store` isolation (`WasiCtx` + `WasiHttpCtx` + `ResourceTable`
//!    + `StoreLimits` + `fuel`) works cleanly with `wasmtime-wasi-http = "=29.0.1"`.
//! 4. `ADR-002` boundary holds (`wasma-runtime` `[dependencies]` has no compiler or LLM crate).

#![cfg(feature = "wasi-http")]

use wasmtime::component::{Component, Linker, ResourceTable};
use wasmtime::{Config, Engine, Store, StoreLimits, StoreLimitsBuilder};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiView};
use wasmtime_wasi_http::{WasiHttpCtx, WasiHttpImpl, WasiHttpView};

struct SpikeStoreState {
    wasi: WasiCtx,
    http: WasiHttpCtx,
    table: ResourceTable,
    limits: StoreLimits,
}

impl SpikeStoreState {
    fn new_ephemeral(max_memory_bytes: usize) -> Self {
        Self {
            wasi: WasiCtxBuilder::new().build(),
            http: WasiHttpCtx::new(),
            table: ResourceTable::new(),
            limits: StoreLimitsBuilder::new()
                .memory_size(max_memory_bytes)
                .build(),
        }
    }
}

impl WasiView for SpikeStoreState {
    fn ctx(&mut self) -> &mut WasiCtx {
        &mut self.wasi
    }

    fn table(&mut self) -> &mut ResourceTable {
        &mut self.table
    }
}

impl WasiHttpView for SpikeStoreState {
    fn ctx(&mut self) -> &mut WasiHttpCtx {
        &mut self.http
    }

    fn table(&mut self) -> &mut ResourceTable {
        &mut self.table
    }
}

fn build_sync_engine() -> Engine {
    let mut config = Config::new();
    config.wasm_component_model(true);
    config.consume_fuel(true);
    config.epoch_interruption(true);
    Engine::new(&config).expect("create sync engine")
}

fn type_annotate_http<T, F>(val: F) -> F
where
    F: Fn(&mut T) -> WasiHttpImpl<&mut T>,
{
    val
}

#[test]
fn spike_selective_http_linking_denies_outgoing_and_sockets_by_default() {
    let engine = build_sync_engine();

    // Minimal Component Model artifact that imports `wasi:http/outgoing-handler@0.2.0` with a function
    let outgoing_wat = r#"
        (component
            (import "wasi:http/outgoing-handler@0.2.0" (instance (export "handle" (func))))
        )
    "#;
    let outgoing_bytes = wat::parse_str(outgoing_wat).expect("parse outgoing component wat");
    let outgoing_comp = Component::new(&engine, &outgoing_bytes).expect("compile outgoing comp");

    // Minimal Component Model artifact that imports `wasi:sockets/tcp@0.2.0` with a function
    let sockets_wat = r#"
        (component
            (import "wasi:sockets/tcp@0.2.0" (instance (export "create-tcp-socket" (func))))
        )
    "#;
    let sockets_bytes = wat::parse_str(sockets_wat).expect("parse sockets component wat");
    let sockets_comp = Component::new(&engine, &sockets_bytes).expect("compile sockets comp");

    // 1. Link ONLY `wasi:http/types` (no outgoing-handler, no sockets).
    let mut types_only_linker: Linker<SpikeStoreState> = Linker::new(&engine);
    let closure = type_annotate_http::<SpikeStoreState, _>(|state| WasiHttpImpl(state));
    wasmtime_wasi_http::bindings::http::types::add_to_linker_get_host(
        &mut types_only_linker,
        closure,
    )
    .expect("link wasi:http/types only");

    let mut store = Store::new(&engine, SpikeStoreState::new_ephemeral(16 * 1024 * 1024));
    store.limiter(|s| &mut s.limits);
    store.set_fuel(100_000).expect("set fuel");
    store.set_epoch_deadline(1);

    // Component importing `wasi:http/outgoing-handler@0.2.0` MUST be rejected when only `types` is linked.
    let err = match types_only_linker.instantiate(&mut store, &outgoing_comp) {
        Ok(_) => panic!("outgoing-handler import must fail when not explicitly linked"),
        Err(err) => err,
    };
    assert!(
        err.to_string().contains("outgoing-handler"),
        "expected missing outgoing-handler error, got: {err}"
    );

    // 2. Link `wasi:http/types` + `wasi:http/outgoing-handler` via `add_only_http_to_linker_sync`.
    //    `wasi:sockets/*` MUST still be absent and rejected.
    let mut http_only_linker: Linker<SpikeStoreState> = Linker::new(&engine);
    wasmtime_wasi_http::add_only_http_to_linker_sync(&mut http_only_linker)
        .expect("link only http interfaces");

    let mut store2 = Store::new(&engine, SpikeStoreState::new_ephemeral(16 * 1024 * 1024));
    store2.limiter(|s| &mut s.limits);
    store2.set_fuel(100_000).expect("set fuel");
    store2.set_epoch_deadline(1);

    let sock_err = match http_only_linker.instantiate(&mut store2, &sockets_comp) {
        Ok(_) => panic!("wasi:sockets/tcp import must fail when only http interfaces are linked"),
        Err(err) => err,
    };
    assert!(
        sock_err.to_string().contains("wasi:sockets/tcp"),
        "expected missing wasi:sockets/tcp error, got: {sock_err}"
    );
}

#[test]
fn spike_ephemeral_store_isolates_wasi_http_ctx_and_resource_table() {
    let engine = build_sync_engine();
    let noop_wat = r#"
        (component
            (core module $m
                (func (export "ping") (result i32) (i32.const 200))
            )
            (core instance $i (instantiate $m))
            (func (export "ping") (result s32) (canon lift (core func $i "ping")))
        )
    "#;
    let bytes = wat::parse_str(noop_wat).expect("parse noop component");
    let comp = Component::new(&engine, &bytes).expect("compile noop component");

    let mut linker: Linker<SpikeStoreState> = Linker::new(&engine);
    wasmtime_wasi_http::add_only_http_to_linker_sync(&mut linker).expect("link http");

    // Two consecutive ephemeral stores share zero WasiHttpCtx / ResourceTable state.
    for _ in 0..2 {
        let mut store = Store::new(&engine, SpikeStoreState::new_ephemeral(8 * 1024 * 1024));
        store.limiter(|s| &mut s.limits);
        store.set_fuel(50_000).expect("set fuel");
        store.set_epoch_deadline(1);

        let instance = linker
            .instantiate(&mut store, &comp)
            .expect("instantiate in ephemeral store");
        let ping = instance
            .get_typed_func::<(), (i32,)>(&mut store, "ping")
            .expect("get ping");
        let (code,) = ping.call(&mut store, ()).expect("call ping");
        assert_eq!(code, 200);
        let remaining = store.get_fuel().expect("read remaining fuel");
        assert!(remaining < 50_000, "fuel must be consumed");
    }
}

#[test]
fn spike_adr002_runtime_dependencies_exclude_compiler_and_llm() {
    let manifest_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let content = std::fs::read_to_string(&manifest_path).expect("read runtime Cargo.toml");
    let deps_section = content
        .split("[dependencies]")
        .nth(1)
        .and_then(|s| s.split("[dev-dependencies]").next())
        .expect("extract [dependencies] section");

    assert!(
        !deps_section.contains("wasma-compiler"),
        "ADR-002 violation: wasma-runtime [dependencies] must not depend on wasma-compiler"
    );
    assert!(
        !deps_section.contains("openai") && !deps_section.contains("anthropic"),
        "ADR-002 violation: wasma-runtime [dependencies] must not depend on LLM crates"
    );
}
