import { resolve } from "node:path";
import { WasmaClient } from "./wasma-client.ts";

interface DiscountSummary {
  "status-code": number;
  "discount-cents": number;
  "final-amount-cents": number;
  "applied-rate": number;
}

const wasmPath = resolve(
  import.meta.dirname,
  "../../business-rules/discount_rules.wasm",
);

const client = new WasmaClient({ defaultFuel: 100_000 });
const component = client.loadComponent(wasmPath);

console.log(`Loaded ${component.metadata.artifact_type} (${component.metadata.size_bytes} bytes)`);
console.log(`SHA-256: ${component.metadata.sha256}`);
console.log(
  "Functions:",
  component.metadata.functions.map((f) => f.full_name).join(", "),
);

const goldOrder = component.invoke<DiscountSummary>(
  "wasma:examples/rules@0.1.0#evaluate-discount",
  {
    "order-amount-cents": 50_000,
    "customer-tier": 3,
    "loyalty-years": 6,
  },
  { fuel: 100_000 },
  { verify: true, expectedSha256: component.metadata.sha256 },
);

console.log("Gold order quote:", goldOrder.results[0]);
console.log("Fuel consumed:", goldOrder.fuel_consumed, "units");
