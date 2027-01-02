#!/usr/bin/env node
// Reproducible Cross-Runtime Performance, Equivalence, Saturation & Soak Harness (WI-042).
// Compares:
//   1. Wasma Function-based HTTP (`wasma serve --mode function`)
//   2. Wasma Native WASI HTTP (`wasma serve --mode wasi-http`)
//   3. Wasmtime standalone (`wasmtime serve`, when installed)
//   4. Node.js (Fastify / native HTTP)
//   5. Rust + Axum (when built in benchmarks/cross-runtime/rust-axum)

import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { performance } from 'node:perf_hooks';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '..', '..');

const args = process.argv.slice(2);
const getArg = (flag, def) => {
  const i = args.indexOf(flag);
  return i >= 0 && args[i + 1] ? args[i + 1] : def;
};

const WASMA_BIN = getArg(
  '--wasma-bin',
  path.join(REPO_ROOT, 'target', 'release', process.platform === 'win32' ? 'wasma.exe' : 'wasma')
);
const WARMUP_REQS = Number(getArg('--warmup', '30'));
const MEASURED_REQS = Number(getArg('--requests', '150'));
const REPETITIONS = Number(getArg('--reps', '3'));
const CONCURRENCY = Number(getArg('--concurrency', '8'));
const SOAK_SECONDS = Number(getArg('--soak-seconds', '5'));
const OUT_JSON = getArg(
  '--out-json',
  path.join(REPO_ROOT, 'docs', 'benchmarks', 'cross-runtime-results.json')
);

function quantile(sorted, q) {
  if (!sorted.length) return 0;
  const idx = Math.min(sorted.length - 1, Math.max(0, Math.floor((sorted.length - 1) * q)));
  return Number(sorted[idx].toFixed(3));
}

async function waitForReady(baseUrl, timeoutMs = 10000) {
  const t0 = performance.now();
  while (performance.now() - t0 < timeoutMs) {
    try {
      const res = await fetch(`${baseUrl}/healthz`);
      if (res.ok) return Number((performance.now() - t0).toFixed(2));
    } catch {
      // retry
    }
    await new Promise((r) => setTimeout(r, 20));
  }
  throw new Error(`Server at ${baseUrl} did not become ready within ${timeoutMs}ms`);
}

async function verifyEquivalence(baseUrl, mode) {
  const checks = [];
  // 1. POST /discount (all 5 modes support array or object JSON)
  const body1 = mode === 'wasma-function' ? '[2000,150]' : JSON.stringify({ subtotal: 2000, discount: 150 });
  const r1 = await fetch(`${baseUrl}/discount`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: body1,
  });
  const j1 = await r1.json();
  const v1 = j1.result ?? j1.results?.[0];
  if (r1.status !== 200 || Number(v1) !== 1850) {
    throw new Error(`Equivalence failed on POST /discount (${mode}): status=${r1.status} body=${JSON.stringify(j1)}`);
  }
  checks.push({ endpoint: 'POST /discount', status: r1.status, value: Number(v1), pass: true });

  if (mode !== 'wasma-function') {
    const r2 = await fetch(`${baseUrl}/tax/50000?rate=10`);
    const j2 = await r2.json();
    if (r2.status !== 200 || Number(j2.result) !== 5000) {
      throw new Error(`Equivalence failed on GET /tax/50000?rate=10 (${mode}): status=${r2.status} body=${JSON.stringify(j2)}`);
    }
    checks.push({ endpoint: 'GET /tax/50000?rate=10', status: r2.status, value: Number(j2.result), pass: true });

    const r3 = await fetch(`${baseUrl}/vip`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'x-orders': '7' },
      body: JSON.stringify({ active: true }),
    });
    const j3 = await r3.json();
    if (r3.status !== 200 || j3.result !== true) {
      throw new Error(`Equivalence failed on POST /vip (${mode}): status=${r3.status} body=${JSON.stringify(j3)}`);
    }
    checks.push({ endpoint: 'POST /vip', status: r3.status, value: j3.result, pass: true });
  }
  return checks;
}

async function runLoad(baseUrl, mode, totalRequests, concurrency) {
  const body = mode === 'wasma-function' ? '[2000,150]' : JSON.stringify({ subtotal: 2000, discount: 150 });
  const latencies = [];
  let ok = 0;
  let errors = 0;
  let status503 = 0;
  let nextIdx = 0;

  const tStart = performance.now();
  async function worker() {
    while (true) {
      const idx = nextIdx++;
      if (idx >= totalRequests) break;
      const t0 = performance.now();
      try {
        const res = await fetch(`${baseUrl}/discount`, {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body,
        });
        await res.arrayBuffer();
        const dt = performance.now() - t0;
        latencies.push(dt);
        if (res.status === 200) ok++;
        else if (res.status === 503) status503++;
        else errors++;
      } catch {
        errors++;
      }
    }
  }
  await Promise.all(Array.from({ length: concurrency }, () => worker()));
  const elapsedSec = (performance.now() - tStart) / 1000;
  latencies.sort((a, b) => a - b);
  return {
    requests: totalRequests,
    concurrency,
    ok,
    status_503: status503,
    errors,
    elapsed_ms: Number((elapsedSec * 1000).toFixed(2)),
    throughput_rps: Number((ok / Math.max(elapsedSec, 0.001)).toFixed(2)),
    p50_ms: quantile(latencies, 0.5),
    p95_ms: quantile(latencies, 0.95),
    p99_ms: quantile(latencies, 0.99),
  };
}

async function runSoak(baseUrl, mode, durationSec, concurrency) {
  const body = mode === 'wasma-function' ? '[2000,150]' : JSON.stringify({ subtotal: 2000, discount: 150 });
  const deadline = performance.now() + durationSec * 1000;
  const latencies = [];
  let ok = 0;
  let errors = 0;
  const tStart = performance.now();

  async function worker() {
    while (performance.now() < deadline) {
      const t0 = performance.now();
      try {
        const res = await fetch(`${baseUrl}/discount`, {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body,
        });
        await res.arrayBuffer();
        latencies.push(performance.now() - t0);
        if (res.status === 200) ok++;
        else errors++;
      } catch {
        errors++;
      }
    }
  }
  await Promise.all(Array.from({ length: concurrency }, () => worker()));
  const elapsedSec = (performance.now() - tStart) / 1000;
  latencies.sort((a, b) => a - b);
  return {
    duration_s: Number(elapsedSec.toFixed(2)),
    concurrency,
    ok,
    errors,
    throughput_rps: Number((ok / Math.max(elapsedSec, 0.001)).toFixed(2)),
    p50_ms: quantile(latencies, 0.5),
    p95_ms: quantile(latencies, 0.95),
    p99_ms: quantile(latencies, 0.99),
  };
}

async function benchmarkTarget(spec) {
  console.log(`==> Benchmarking ${spec.name} on port ${spec.port}...`);
  const baseUrl = `http://127.0.0.1:${spec.port}`;
  const child = spawn(spec.cmd, spec.args, {
    cwd: spec.cwd,
    env: { ...process.env, ...(spec.env || {}) },
    stdio: ['ignore', 'ignore', 'ignore'],
  });

  try {
    const coldStartMs = await waitForReady(baseUrl);
    const equivalence = await verifyEquivalence(baseUrl, spec.name);
    // Warm-up phase (explicitly separated from measurement)
    await runLoad(baseUrl, spec.name, WARMUP_REQS, 4);

    const reps = [];
    for (let r = 0; r < REPETITIONS; r++) {
      reps.push(await runLoad(baseUrl, spec.name, MEASURED_REQS, CONCURRENCY));
    }

    const soak = await runSoak(baseUrl, spec.name, SOAK_SECONDS, Math.min(CONCURRENCY, 4));

    // Post-load recovery check
    const recovery = await verifyEquivalence(baseUrl, spec.name);

    const rpsVals = reps.map((x) => x.throughput_rps).sort((a, b) => a - b);
    const p50Vals = reps.map((x) => x.p50_ms).sort((a, b) => a - b);
    const p95Vals = reps.map((x) => x.p95_ms).sort((a, b) => a - b);
    const p99Vals = reps.map((x) => x.p99_ms).sort((a, b) => a - b);

    return {
      name: spec.name,
      status: 'measured',
      isolation_model: spec.isolation,
      artifact_bytes: spec.artifactPath && fs.existsSync(spec.artifactPath) ? fs.statSync(spec.artifactPath).size : null,
      cold_start_ms: coldStartMs,
      equivalence_passed: equivalence.every((c) => c.pass),
      equivalence_checks: equivalence,
      median_throughput_rps: quantile(rpsVals, 0.5),
      median_p50_ms: quantile(p50Vals, 0.5),
      median_p95_ms: quantile(p95Vals, 0.5),
      median_p99_ms: quantile(p99Vals, 0.5),
      repetitions: reps,
      soak,
      post_load_recovery_ok: recovery.every((c) => c.pass),
    };
  } finally {
    child.kill('SIGTERM');
    await new Promise((r) => setTimeout(r, 150));
    if (!child.killed) child.kill('SIGKILL');
  }
}

async function main() {
  const distDir = path.join(__dirname, 'dist');
  const buildRes = spawnSync(WASMA_BIN, ['build', path.join(__dirname, 'wasma.app.yaml'), '--output', distDir], {
    encoding: 'utf8',
  });
  if (buildRes.status !== 0) {
    throw new Error(`wasma build failed: ${buildRes.stdout}\n${buildRes.stderr}`);
  }

  const wasmaVer = spawnSync(WASMA_BIN, ['--version'], { encoding: 'utf8' }).stdout.trim();
  const wasmtimeCheck = spawnSync('wasmtime', ['--version'], { encoding: 'utf8' });
  const axumBin = path.join(
    __dirname,
    'rust-axum',
    'target',
    'release',
    process.platform === 'win32' ? 'wasma-bench-rust-axum.exe' : 'wasma-bench-rust-axum'
  );

  const targets = [
    {
      name: 'wasma-function',
      port: 18181,
      cmd: WASMA_BIN,
      args: [
        'serve',
        path.join(distDir, 'app.wasm'),
        '--mode',
        'function',
        '--route',
        'POST:/discount=compute-discount',
        '--bind',
        '127.0.0.1:18181',
        '--fuel',
        '500000',
        '--max-concurrency',
        '16',
      ],
      cwd: __dirname,
      artifactPath: path.join(distDir, 'app.wasm'),
      isolation: 'Per-request ephemeral Wasmtime Store + fuel + linear memory cap + deny-by-default',
    },
    {
      name: 'wasma-wasi-http',
      port: 18182,
      cmd: WASMA_BIN,
      args: [
        'serve',
        path.join(__dirname, 'wasma.app.yaml'),
        '--mode',
        'wasi-http',
        '--strict',
        '--bind',
        '127.0.0.1:18182',
        '--max-concurrency',
        '16',
      ],
      cwd: __dirname,
      artifactPath: path.join(distDir, 'bench-commerce.wasi-http.wasm'),
      isolation: 'Per-request ephemeral Wasmtime Store + WASI HTTP P2 ResourceTable + strict SHA-256 + fuel + epoch cancel',
    },
    {
      name: 'node-fastify',
      port: 18184,
      cmd: process.execPath,
      args: [path.join(__dirname, 'node-fastify', 'server.mjs')],
      cwd: path.join(__dirname, 'node-fastify'),
      env: { PORT: '18184', HOST: '127.0.0.1' },
      artifactPath: path.join(__dirname, 'node-fastify', 'server.mjs'),
      isolation: 'Shared V8 isolate (no per-request sandbox, no fuel, no deny-by-default host policy)',
    },
  ];

  const results = [];
  for (const t of targets) {
    results.push(await benchmarkTarget(t));
  }

  if (wasmtimeCheck.status === 0) {
    results.push({
      name: 'wasmtime-standalone',
      status: 'available_cli',
      version: wasmtimeCheck.stdout.trim(),
      note: 'Run: wasmtime serve benchmarks/cross-runtime/dist/bench-commerce.wasi-http.wasm',
    });
  } else {
    results.push({
      name: 'wasmtime-standalone',
      status: 'skipped_not_installed',
      reason: 'wasmtime CLI binary not installed on benchmark host',
    });
  }

  if (fs.existsSync(axumBin)) {
    results.push(
      await benchmarkTarget({
        name: 'rust-axum',
        port: 18185,
        cmd: axumBin,
        args: [],
        cwd: path.join(__dirname, 'rust-axum'),
        env: { PORT: '18185' },
        artifactPath: axumBin,
        isolation: 'Native Rust process (no per-request sandbox, no fuel, no capability boundary)',
      })
    );
  } else {
    results.push({
      name: 'rust-axum',
      status: 'skipped_not_built',
      reason: 'Build with: cargo build --manifest-path benchmarks/cross-runtime/rust-axum/Cargo.toml --release',
    });
  }

  const report = {
    schema_version: '1.0',
    work_item: 'WI-042',
    generated_at: new Date().toISOString(),
    environment: {
      os: `${os.platform()} ${os.release()} (${os.arch()})`,
      cpus: os.cpus().length,
      cpu_model: os.cpus()[0]?.model || 'unknown',
      total_memory_mb: Math.round(os.totalmem() / (1024 * 1024)),
      node_version: process.version,
      wasma_version: wasmaVer,
    },
    methodology: {
      warmup_requests: WARMUP_REQS,
      measured_requests_per_rep: MEASURED_REQS,
      repetitions: REPETITIONS,
      concurrency: CONCURRENCY,
      soak_seconds: SOAK_SECONDS,
    },
    results,
  };

  fs.mkdirSync(path.dirname(OUT_JSON), { recursive: true });
  fs.writeFileSync(OUT_JSON, JSON.stringify(report, null, 2));
  console.log(`\nBenchmark results written to ${OUT_JSON}`);
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
