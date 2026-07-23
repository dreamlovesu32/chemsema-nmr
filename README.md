# ChemSema NMR

ChemSema NMR is a deterministic, source-traceable NMR prediction engine for
ChemSema. Its target is fast and explainable `1H` and `13C` prediction for
ordinary organic molecules at the practical level of traditional incremental
predictors.

This repository owns:

- structure-to-shift prediction;
- atom equivalence and peak grouping required by prediction;
- coupling and spectrum simulation derived from predicted assignments;
- versioned, source-reviewed prediction rules;
- ChemDraw behavior probes used only for independent validation;
- public-dataset evaluation and per-atom regression gates.

It does not own:

- ChemSema document rendering or spectrum objects;
- experimental FID processing, phase correction, baseline correction, or peak
  picking, which remain in `chemsema-spectra`;
- proprietary ChemDraw resources or copied parameter databases.

The initial milestone deliberately contains no guessed shift parameters.
Requests outside source-reviewed rule coverage return an explicit
`unsupported` result.

## Commands

```powershell
cargo run -p chemsema-nmr-cli -- capabilities --pretty
cargo run -p chemsema-nmr-cli -- validate-request fixtures/requests/methane-13c.json
cargo run -p chemsema-nmr-cli -- predict fixtures/requests/methane-13c.json --pretty
cargo run -p chemsema-nmr-cli -- validate-rules rules/manifest.v1.json
```

The last prediction command currently returns a structured `unsupported`
response until the first source-reviewed `13C` rule family is implemented.

See:

- [architecture](docs/ARCHITECTURE.md)
- [integration contract](docs/INTEGRATION.md)
- [rule-engine specification](docs/RULE_ENGINE_SPEC.zh-CN.md)
- [validation specification](docs/VALIDATION_SPEC.zh-CN.md)
- [source register](docs/SOURCES.md)
