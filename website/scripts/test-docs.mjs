import { readFileSync, writeFileSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import assert from "node:assert/strict";

const envBin = process.env.WASMA_BIN || process.env.AGENT_NATIVE_BIN;
const executable = envBin
  ? resolve(envBin)
  : resolve(
      "../target/release/wasma" +
        (process.platform === "win32" ? ".exe" : ""),
    );
console.log(`Using executable: ${executable}`);
const tutorial = readFileSync(
  "src/content/docs/docs/first-component.md",
  "utf8",
);
const blocks = [...tutorial.matchAll(/```(\w+)([^\n]*)\n([\s\S]*?)```/g)];
const dir = mkdtempSync(join(tmpdir(), "wasma-docs-"));
try {
  for (const [, language, meta, body] of blocks) {
    const name = meta.match(/title="(identity\.(?:json|yaml))"/)?.[1];
    if (name) writeFileSync(join(dir, name), body);
    if (language !== "sh") continue;
    for (const command of body.trim().split("\n")) {
      assert.ok(
        command.startsWith("wasma "),
        "Only CLI tutorial commands are executable",
      );
      const args = command.slice("wasma ".length).trim().split(/\s+/);
      const result = spawnSync(executable, args, {
        cwd: dir,
        encoding: "utf8",
      });
      if (result.error) throw result.error;
      const expected = args.includes("missing") ? 1 : 0;
      assert.equal(
        result.status,
        expected,
        `${command}\n${result.stdout}\n${result.stderr}`,
      );
      if (args[0] === "run" && expected === 0)
        assert.match(result.stdout, /42/);
      console.log(`PASS (exit ${expected}): ${command}`);
    }
  }
  const result = spawnSync(
    executable,
    [
      "--format",
      "json",
      "run",
      "--component",
      "identity.wasm",
      "--function",
      "identity",
      "--fuel",
      "100000",
      "42",
    ],
    { cwd: dir, encoding: "utf8" },
  );
  assert.equal(result.status, 0);
  const json = JSON.parse(result.stdout);
  assert.equal(json.success, true);
  assert.equal(json.function_name, "identity");
  assert.deepEqual(json.results, [42]);
  console.log(
    "Tutorial executed directly from published Markdown; JSON output parsed.",
  );
} finally {
  rmSync(dir, { recursive: true, force: true });
}

// Validate examples/specification-to-wasm end-to-end (AN-081 / WI-001)
const exampleDir = resolve("../examples/specification-to-wasm");
const tmpOut = mkdtempSync(join(tmpdir(), "wasma-spec-to-wasm-"));
const outWasm = join(tmpOut, "discount-calculator.wasm");
try {
  const broken = spawnSync(
    executable,
    ["verify", "recovery/broken-specification.json"],
    { cwd: exampleDir, encoding: "utf8" },
  );
  assert.equal(broken.status, 1, "broken-specification.json must fail verify");
  assert.match(broken.stdout + broken.stderr, /E_IF_BRANCH_TYPE/);

  const valid = spawnSync(
    executable,
    ["verify", "generated/specification.json"],
    { cwd: exampleDir, encoding: "utf8" },
  );
  assert.equal(valid.status, 0, valid.stdout + valid.stderr);

  const built = spawnSync(
    executable,
    ["build", "generated/specification.json", "--output", outWasm],
    { cwd: exampleDir, encoding: "utf8" },
  );
  assert.equal(built.status, 0, built.stdout + built.stderr);

  const tested = spawnSync(
    executable,
    [
      "test",
      "--suite",
      "generated/tests/discount-calculator.yaml",
      "--component",
      outWasm,
    ],
    { cwd: exampleDir, encoding: "utf8" },
  );
  assert.equal(tested.status, 0, tested.stdout + tested.stderr);
  assert.match(tested.stdout, /16 passed/);

  const runOk = spawnSync(
    executable,
    [
      "--format",
      "json",
      "run",
      "--component",
      outWasm,
      "--function",
      "wasma:pricing/calculator@0.1.0#calculate-quote",
      "--fuel",
      "100000",
      "12000",
      "true",
    ],
    { cwd: exampleDir, encoding: "utf8" },
  );
  assert.equal(runOk.status, 0, runOk.stdout + runOk.stderr);
  const okJson = JSON.parse(runOk.stdout);
  assert.equal(okJson.success, true);
  assert.equal(okJson.results[0]["final-cents"], 9600);
  assert.ok(okJson.fuel_consumed > 0);

  const runBoundary = spawnSync(
    executable,
    [
      "--format",
      "json",
      "run",
      "--component",
      outWasm,
      "--function",
      "wasma:pricing/calculator@0.1.0#calculate-quote",
      "--fuel",
      "100000",
      "107374183",
      "true",
    ],
    { cwd: exampleDir, encoding: "utf8" },
  );
  assert.equal(runBoundary.status, 0, runBoundary.stdout + runBoundary.stderr);
  const boundaryJson = JSON.parse(runBoundary.stdout);
  assert.equal(boundaryJson.success, true);
  assert.equal(boundaryJson.results[0]["discount-cents"], 21474836);
  assert.equal(boundaryJson.results[0]["final-cents"], 85899347);

  const runExhausted = spawnSync(
    executable,
    [
      "--format",
      "json",
      "run",
      "--component",
      outWasm,
      "--function",
      "wasma:pricing/calculator@0.1.0#calculate-quote",
      "--fuel",
      "1",
      "12000",
      "true",
    ],
    { cwd: exampleDir, encoding: "utf8" },
  );
  assert.equal(runExhausted.status, 1, "fuel=1 must exhaust fuel");
  assert.match(runExhausted.stdout + runExhausted.stderr, /fuel exhausted/i);

  // Validate wasma --version, inspect, profile, --args-json (array & object), and typed error cases (WI-020 / AC-08)
  const ver = spawnSync(executable, ["--version"], { encoding: "utf8" });
  assert.equal(ver.status, 0, ver.stdout + ver.stderr);
  assert.match(ver.stdout, /^wasma \d+\.\d+\.\d+/);

  const inspected = spawnSync(
    executable,
    ["--format", "json", "inspect", outWasm],
    { cwd: exampleDir, encoding: "utf8" },
  );
  assert.equal(inspected.status, 0, inspected.stdout + inspected.stderr);
  const inspectJson = JSON.parse(inspected.stdout);
  assert.equal(inspectJson.success, true);
  assert.equal(inspectJson.artifact_type, "component-model");
  const calcFn = inspectJson.functions.find(
    (f) => f.full_name === "wasma:pricing/calculator@0.1.0#calculate-quote",
  );
  assert.ok(calcFn, "inspect must discover calculate-quote");
  assert.deepEqual(
    calcFn.params.map((p) => `${p.name}:${p.type}`),
    ["subtotal-cents:s32", "is-member:bool"],
  );

  const profiled = spawnSync(
    executable,
    [
      "--format",
      "json",
      "profile",
      "--component",
      outWasm,
      "--suite",
      "generated/tests/discount-calculator.yaml",
      "--safety-margin",
      "3.0",
    ],
    { cwd: exampleDir, encoding: "utf8" },
  );
  assert.equal(profiled.status, 0, profiled.stdout + profiled.stderr);
  const profileJson = JSON.parse(profiled.stdout);
  assert.equal(profileJson.success, true);
  assert.ok(profileJson.functions.length >= 1);
  assert.ok(profileJson.functions[0].max_fuel > 0);
  assert.ok(
    profileJson.functions[0].recommended_budget >=
      profileJson.functions[0].max_fuel,
  );

  for (const argsPayload of [
    "[12000, true]",
    '{"subtotal-cents": 12000, "is-member": true}',
  ]) {
    const runJson = spawnSync(
      executable,
      [
        "--format",
        "json",
        "run",
        "--component",
        outWasm,
        "--function",
        "wasma:pricing/calculator@0.1.0#calculate-quote",
        "--fuel",
        "100000",
        "--args-json",
        argsPayload,
      ],
      { cwd: exampleDir, encoding: "utf8" },
    );
    assert.equal(runJson.status, 0, runJson.stdout + runJson.stderr);
    const parsed = JSON.parse(runJson.stdout);
    assert.equal(parsed.success, true);
    assert.equal(parsed.results[0]["final-cents"], 9600);
  }

  const missingFn = spawnSync(
    executable,
    [
      "--format",
      "json",
      "run",
      "--component",
      outWasm,
      "--function",
      "nonexistent-fn",
      "--fuel",
      "1000",
    ],
    { cwd: exampleDir, encoding: "utf8" },
  );
  assert.notEqual(missingFn.status, 0, "missing function must fail");

  console.log(
    "PASS: examples/specification-to-wasm verified (--version, broken recovery, verify, build, 16 tests, inspect, profile, --args-json array/object, overflow boundary, missing fn, fuel exhaustion).",
  );
} finally {
  rmSync(tmpOut, { recursive: true, force: true });
}

// Validate examples/node-ts-integration end-to-end (INI-022 / INI-024)
const nodeExampleDir = resolve("../examples/node-ts-integration");
const nodeTest = spawnSync(
  process.execPath,
  ["--experimental-strip-types", "--test", "tests/integration.test.mjs"],
  {
    cwd: nodeExampleDir,
    encoding: "utf8",
    env: { ...process.env, WASMA_BIN: executable },
  },
);
assert.equal(nodeTest.status, 0, nodeTest.stdout + nodeTest.stderr);
console.log("PASS: examples/node-ts-integration verified (3/3 integration tests).");
