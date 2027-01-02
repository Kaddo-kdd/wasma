# Cross-Runtime Performance & Scalability Benchmarks (`WI-042`)

Reproducible benchmark suite comparing equivalent 3-route commerce business logic across:

1. **Wasma Function-based HTTP** (`wasma serve --mode function`)
2. **Wasma Native WASI HTTP** (`wasma serve --mode wasi-http --strict`)
3. **Wasmtime standalone** (`wasmtime serve dist/bench-commerce.wasi-http.wasm`)
4. **Node.js + Fastify** (`node-fastify/server.mjs`)
5. **Rust + Axum** (`rust-axum/`)

## Running Locally

```bash
# 1. Build release wasma binary
cargo build --release -p wasma-cli

# 2. (Optional) Build Rust + Axum baseline
cargo build --release --manifest-path benchmarks/cross-runtime/rust-axum/Cargo.toml

# 3. (Optional) Install Fastify for Node.js baseline
npm --prefix benchmarks/cross-runtime/node-fastify install

# 4. Run functional equivalence checks + warm-up + 3 measured reps + soak test
node benchmarks/cross-runtime/run_benchmarks.mjs \
  --warmup 30 \
  --requests 150 \
  --reps 3 \
  --concurrency 8 \
  --soak-seconds 5
```

Raw output is saved to `docs/benchmarks/cross-runtime-results.json` and analyzed in `docs/benchmarks/cross-runtime-baseline.md`.
