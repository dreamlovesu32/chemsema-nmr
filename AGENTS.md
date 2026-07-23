# Repository instructions

Read `README.md`, `docs/PROJECT_BRIEF.zh-CN.md`, `docs/ARCHITECTURE.md`,
`docs/RULE_ENGINE_SPEC.zh-CN.md`, `docs/VALIDATION_SPEC.zh-CN.md`, and
`docs/SOURCES.md` before changing prediction behavior or rule records.

## Rule discipline

- Implement stable chemical rules in Rust.
- Every executable prediction rule must be `verified`, cite a directly reviewed
  source, link to its implementation, and have focused positive and boundary
  tests.
- A ChemDraw observation is interoperability evidence, not by itself proof that
  a chemical rule is correct.
- Do not copy, decode, commit, or redistribute proprietary ChemDraw parameter
  databases.
- Draft and rejected rules must never participate in prediction.
- Unknown environments return explicit `unsupported`; do not use nearest-rule,
  default-shift, or catch-all fallback behavior.
- Keep shift prediction, equivalence, coupling, and line-shape simulation as
  distinct layers with distinct tests.

## Completion claims

- Passing a gate is not proof that a rule family is complete.
- Do not claim ChemDraw-level coverage from aggregate mean error alone.
- Report covered atom environments and explicit unsupported boundaries.
- Preserve per-assignment rule traces and source identifiers.

## Repository boundaries

- `chemsema` owns molecular documents, spectrum objects, rendering, editing,
  import, and export.
- `chemsema-spectra` owns experimental spectrum/FID processing and analysis.
- `chemsema-nmr` owns structure-to-spectrum prediction only.
- Research probes and proprietary software automation are development tools,
  never runtime dependencies.
