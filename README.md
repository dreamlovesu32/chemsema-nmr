# ChemSema NMR

**English** · [中文](README.zh-CN.md) · [ChemSema](https://github.com/dreamlovesu32/chemsema) · [Apache-2.0](LICENSE)

**Early development · API and validation only.** ChemSema NMR is a Rust project for explaining how a molecular structure leads to predicted ¹H and ¹³C chemical shifts. The [current rule manifest](rules/manifest.v1.json) contains **zero verified rules**. This checkout cannot supply numerical shifts, coupling constants or simulated spectra.

## Try a ¹³C request

With Rust and Cargo installed, run these commands from the repository root. The [methane fixture](fixtures/requests/methane-13c.json) supplies the molecular graph, atom ID and experimental conditions.

```sh
cargo run -p chemsema-nmr-cli -- capabilities --pretty
cargo run -p chemsema-nmr-cli -- validate-rules rules/manifest.v1.json
cargo run -p chemsema-nmr-cli -- validate-request fixtures/requests/methane-13c.json
cargo run -p chemsema-nmr-cli -- predict fixtures/requests/methane-13c.json --pretty
```

The request passes validation. Prediction returns `status: unsupported`, diagnostic `no-verified-rule-coverage` for carbon `a1`, and empty assignments, couplings and peaks. An empty assignment list must never be plotted as a signal at 0 ppm.

## Integrating the engine

1. Check capabilities for the requested nucleus before enabling prediction.
2. Validate atom identifiers and conditions. Keep the submitted IDs when showing diagnostics.
3. Handle missing rule coverage separately from malformed requests. Store engine and rule-set versions alongside any future assignments.

The intended workflow starts with a structure. Processing experimental FIDs and assigning measured peaks fall outside this module.

## Developing a rule

Start with the [source register](docs/SOURCES.md) and [rule specification](docs/RULE_ENGINE_SPEC.zh-CN.md). Document the atom environment, cite a reviewed source and pair each positive case with a nearby environment where the rule must stop. Run `cargo test --workspace`. Passing contract tests measures interface behavior. Chemical accuracy needs independent reference data.

See the [architecture](docs/ARCHITECTURE.md), [integration contract](docs/INTEGRATION.md) and [validation plan](docs/VALIDATION_SPEC.zh-CN.md).
