# Workshop Práctico: De Especificación a WebAssembly con Wasma (`INI-029`)

Duración estimada: **45 minutos** · Prerrequisito: [`wasma`](https://wasma.org/docs/installation/) instalado (opcional: Node.js `>=22` para el bloque 5).

---

## Bloque 1 — Verifica tu entorno (5 min)

```bash
wasma --version
git clone https://github.com/Kaddo-kdd/wasma.git
cd wasma/examples/specification-to-wasm
```

## Bloque 2 — Detección y recuperación de errores reales (10 min)

Ejecuta la verificación sobre un artefacto defectuoso y observa el diagnóstico estático antes de compilar:

```bash
wasma verify recovery/broken-specification.json
```

Verás `[E_IF_BRANCH_TYPE]` antes de generar ningún binario. Ahora verifica el artefacto válido y compílalo:

```bash
wasma verify generated/specification.json
wasma build generated/specification.json --output ./discount-calculator.wasm
```

## Bloque 3 — Pruebas declarativas e inspección nativa (10 min)

Ejecuta los 16 casos de aceptación (incluyendo fronteras `i32::MIN`/`i32::MAX` anti-overflow):

```bash
wasma test --suite generated/tests/discount-calculator.yaml --component ./discount-calculator.wasm
wasma inspect ./discount-calculator.wasm
```

## Bloque 4 — Invocación tipada y perfilado de fuel (10 min)

Invoca funciones con `--args-json`, negativos directos y presupuesto explícito de fuel:

```bash
wasma --format json run --component ./discount-calculator.wasm \
  --function calculate-quote --fuel 100000 \
  --args-json '{"subtotal-cents": 12000, "is-member": true}'

wasma profile --component ./discount-calculator.wasm \
  --suite generated/tests/discount-calculator.yaml --safety-margin 3.0
```

## Bloque 5 — Consumo sin IA desde Node.js / TypeScript (10 min)

```bash
cd ../node-ts-integration
npm run demo
npm test
```

En este punto ya ejecutaste una regla de negocio compilada a WebAssembly desde una aplicación TypeScript **sin llamadas a LLM** y con verificación SHA-256 + cuotas de fuel.
