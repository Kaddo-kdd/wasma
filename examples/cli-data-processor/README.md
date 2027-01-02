# CLI Data Processor (`WI-043` — Reference Application 3)

Deterministic multi-command WASI CLI application (`wasi:cli/run@0.2.0`) compiled from `Semantic IR v1.0` with typed positional args, options with defaults, `--json` structured output, `--help`, and strict resource budgets.

```bash
wasma verify wasma.app.yaml
wasma build wasma.app.yaml --output dist
wasma test --component dist/app.wasm --suite tests/suite.yaml

# Run subcommands with explicit fuel budget and stdio grant
wasma exec dist/cli-data-processor.wasi-cli.wasm --allow-stdio --fuel 500000 -- --help
wasma exec dist/cli-data-processor.wasi-cli.wasm --allow-stdio --fuel 500000 -- validate 50 --min 0 --max 100 --json
wasma exec dist/cli-data-processor.wasi-cli.wasm --allow-stdio --fuel 500000 -- normalize 400 --scale 75
wasma exec dist/cli-data-processor.wasi-cli.wasm --allow-stdio --fuel 500000 -- score 100 --errors 1 --json
```
