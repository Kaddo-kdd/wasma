import { execFileSync } from "node:child_process";
import { existsSync } from "node:fs";
import { resolve } from "node:path";

export interface ExecutionLimits {
  fuel: number;
  maxMemoryBytes?: number;
  maxTableElements?: number;
}

export interface IntegrityOptions {
  verify?: boolean;
  expectedSha256?: string;
}

export interface ParamDescriptor {
  name: string;
  type: string;
}

export interface FunctionSignature {
  full_name: string;
  name: string;
  interface?: string;
  params: ParamDescriptor[];
  results: string[];
}

export interface ComponentInspection {
  success: true;
  schema_version: string;
  component_path: string;
  size_bytes: number;
  sha256: string;
  artifact_type: "component-model" | "core-wasm";
  imports: Array<{ name: string; kind: string }>;
  exports: Array<{ name: string; kind: string }>;
  functions: FunctionSignature[];
}

export interface InvocationResult<T = unknown> {
  success: true;
  component_path: string;
  function_name: string;
  results: T[];
  fuel_consumed: number;
}

export class WasmaRuntimeError extends Error {
  readonly exitCode: number;
  readonly errorCode?: string;
  readonly category?: string;
  readonly rawPayload?: unknown;

  constructor(
    message: string,
    exitCode: number,
    errorCode?: string,
    category?: string,
    rawPayload?: unknown,
  ) {
    super(message);
    this.name = "WasmaRuntimeError";
    this.exitCode = exitCode;
    this.errorCode = errorCode;
    this.category = category;
    this.rawPayload = rawPayload;
  }
}

export interface WasmaClientOptions {
  /** Path to the `wasma` CLI binary (defaults to `WASMA_BIN` env var or `"wasma"` on PATH). */
  binaryPath?: string;
  /** Default fuel budget applied when caller omits explicit limits (must be > 0). */
  defaultFuel?: number;
}

/**
 * Programmatic TypeScript client for inspecting and invoking Wasma WebAssembly
 * components from Node.js applications while preserving all wasma-runtime
 * security guarantees (ADR-009 Tier 1).
 */
export class WasmaClient {
  private readonly binaryPath: string;
  private readonly defaultFuel: number;

  constructor(options: WasmaClientOptions = {}) {
    this.binaryPath =
      options.binaryPath ?? process.env.WASMA_BIN ?? "wasma";
    this.defaultFuel = options.defaultFuel ?? 100_000;
    if (!Number.isInteger(this.defaultFuel) || this.defaultFuel <= 0) {
      throw new WasmaRuntimeError(
        "defaultFuel must be a positive integer",
        2,
        "E_INVALID_FUEL",
        "validation",
      );
    }
  }

  /**
   * Statically inspects a `.wasm` component without executing guest code.
   */
  inspect(componentPath: string): ComponentInspection {
    const resolved = resolve(componentPath);
    return this.execJson<ComponentInspection>(["--format", "json", "inspect", resolved]);
  }

  /**
   * Invokes an exported function with typed JSON arguments (ordered array or
   * parameter-name object) under explicit execution limits and optional integrity checks.
   */
  invoke<T = unknown>(
    componentPath: string,
    functionName: string,
    args: unknown[] | Record<string, unknown>,
    limits?: Partial<ExecutionLimits>,
    integrity?: IntegrityOptions,
  ): InvocationResult<T> {
    const fuel = limits?.fuel ?? this.defaultFuel;
    if (!Number.isInteger(fuel) || fuel <= 0) {
      throw new WasmaRuntimeError(
        "Execution fuel budget must be a positive integer",
        2,
        "E_INVALID_FUEL",
        "validation",
      );
    }

    const resolved = resolve(componentPath);
    const cliArgs = [
      "--format",
      "json",
      "run",
      "--component",
      resolved,
      "--function",
      functionName,
      "--fuel",
      String(fuel),
      "--args-json",
      JSON.stringify(args),
    ];

    if (limits?.maxMemoryBytes !== undefined) {
      cliArgs.push("--max-memory-bytes", String(limits.maxMemoryBytes));
    }
    if (limits?.maxTableElements !== undefined) {
      cliArgs.push("--max-table-elements", String(limits.maxTableElements));
    }
    if (integrity?.verify) {
      cliArgs.push("--verify");
    }
    if (integrity?.expectedSha256) {
      cliArgs.push("--expected-sha256", integrity.expectedSha256);
    }

    return this.execJson<InvocationResult<T>>(cliArgs);
  }

  /**
   * Loads a reusable handle bound to a single component path (each invocation
   * still executes in an isolated Wasmtime Store per ADR-005).
   */
  loadComponent(componentPath: string): WasmaComponentHandle {
    const resolved = resolve(componentPath);
    if (!existsSync(resolved)) {
      throw new WasmaRuntimeError(
        `Component file does not exist: ${resolved}`,
        2,
        "E_COMPONENT_NOT_FOUND",
        "io",
      );
    }
    const metadata = this.inspect(resolved);
    return new WasmaComponentHandle(this, resolved, metadata);
  }

  private execJson<T>(args: string[]): T {
    try {
      const stdout = execFileSync(this.binaryPath, args, {
        encoding: "utf8",
        stdio: ["ignore", "pipe", "pipe"],
      });
      const parsed = JSON.parse(stdout) as T & { success?: boolean };
      if (parsed && parsed.success === false) {
        const errObj = parsed as unknown as {
          error?: string;
          exit_code?: number;
          error_code?: string;
          category?: string;
        };
        throw new WasmaRuntimeError(
          errObj.error ?? "Wasma CLI returned success=false",
          errObj.exit_code ?? 1,
          errObj.error_code,
          errObj.category,
          parsed,
        );
      }
      return parsed;
    } catch (err: unknown) {
      if (err instanceof WasmaRuntimeError) throw err;
      const execErr = err as {
        status?: number;
        stdout?: string;
        stderr?: string;
        message?: string;
      };
      const rawOut = (execErr.stdout ?? "").trim();
      if (rawOut.startsWith("{")) {
        try {
          const parsed = JSON.parse(rawOut) as {
            error?: string;
            exit_code?: number;
            error_code?: string;
            category?: string;
          };
          throw new WasmaRuntimeError(
            parsed.error ?? execErr.message ?? "Wasma execution failed",
            parsed.exit_code ?? execErr.status ?? 1,
            parsed.error_code,
            parsed.category,
            parsed,
          );
        } catch (parseErr) {
          if (parseErr instanceof WasmaRuntimeError) throw parseErr;
        }
      }
      throw new WasmaRuntimeError(
        execErr.stderr?.trim() || execErr.message || "Failed to execute wasma CLI",
        execErr.status ?? 1,
        "E_CLI_EXEC_FAILED",
        "runtime",
      );
    }
  }
}

export class WasmaComponentHandle {
  readonly path: string;
  readonly metadata: ComponentInspection;
  private readonly client: WasmaClient;

  constructor(client: WasmaClient, path: string, metadata: ComponentInspection) {
    this.client = client;
    this.path = path;
    this.metadata = metadata;
  }

  invoke<T = unknown>(
    functionName: string,
    args: unknown[] | Record<string, unknown>,
    limits?: Partial<ExecutionLimits>,
    integrity?: IntegrityOptions,
  ): InvocationResult<T> {
    return this.client.invoke<T>(this.path, functionName, args, limits, integrity);
  }
}
