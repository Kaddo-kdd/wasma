import test from "node:test";
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { WasmaClient, WasmaRuntimeError } from "../src/wasma-client.ts";

const wasmPath = resolve(
  import.meta.dirname,
  "../../business-rules/discount_rules.wasm",
);

const defaultBin =
  process.env.WASMA_BIN ??
  resolve(
    import.meta.dirname,
    "../../../target/debug/wasma" + (process.platform === "win32" ? ".exe" : ""),
  );

test("1. loads, inspects, and invokes component with named JSON args and integrity check", () => {
  const client = new WasmaClient({ binaryPath: defaultBin, defaultFuel: 100_000 });
  const component = client.loadComponent(wasmPath);

  assert.equal(component.metadata.artifact_type, "component-model");
  assert.equal(component.metadata.sha256.length, 64);
  assert.equal(component.metadata.functions.length, 2);

  const res = component.invoke(
    "wasma:examples/rules@0.1.0#evaluate-discount",
    {
      "order-amount-cents": 50_000,
      "customer-tier": 3,
      "loyalty-years": 6,
    },
    { fuel: 100_000 },
    { verify: true, expectedSha256: component.metadata.sha256 },
  );

  assert.equal(res.success, true);
  assert.equal(res.results[0]["status-code"], 200);
  assert.equal(res.results[0]["applied-rate"], 25);
  assert.equal(res.results[0]["final-amount-cents"], 37_500);
  assert.ok(res.fuel_consumed > 0);
});

test("2. reuses component handle across isolated invocations with array and negative args", () => {
  const client = new WasmaClient({ binaryPath: defaultBin });
  const component = client.loadComponent(wasmPath);

  const okRes = component.invoke("is-eligible-for-tier", [3, 200_000], {
    fuel: 50_000,
  });
  assert.equal(okRes.results[0], true);

  const negRes = component.invoke("evaluate-discount", [-100, 1, 1], {
    fuel: 50_000,
  });
  assert.equal(negRes.results[0]["status-code"], 400);
});

test("3. propagates typed FuelExhausted and type-mismatch errors without silent fallback", () => {
  const client = new WasmaClient({ binaryPath: defaultBin });
  const component = client.loadComponent(wasmPath);

  assert.throws(
    () =>
      component.invoke(
        "evaluate-discount",
        [50_000, 3, 6],
        { fuel: 1 },
      ),
    (err) => {
      assert.ok(err instanceof WasmaRuntimeError);
      assert.equal(err.exitCode, 1);
      assert.match(err.message, /fuel exhausted/i);
      return true;
    },
  );

  assert.throws(
    () =>
      component.invoke(
        "evaluate-discount",
        ["50000", 3, 6],
        { fuel: 100_000 },
      ),
    (err) => {
      assert.ok(err instanceof WasmaRuntimeError);
      assert.equal(err.exitCode, 2);
      assert.match(err.message, /expected type 's32'/i);
      return true;
    },
  );
});
