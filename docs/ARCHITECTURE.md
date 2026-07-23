# Architecture

## Repository boundary

ChemSema NMR converts a normalized molecular graph into predicted NMR
assignments and simulated peaks. It does not render ChemSema documents and does
not process experimental FIDs.

```text
ChemSema molecule
  -> integration adapter
  -> chemsema.nmr-prediction-request.v1
  -> atom typing and equivalence
  -> source-reviewed shift rules
  -> coupling rules
  -> spectrum simulation
  -> chemsema.nmr-prediction-response.v1
  -> ChemSema native spectrum object
```

The dependency direction is one way: application adapters may call
`chemsema-nmr`; the ChemSema document kernel must not depend on the predictor.

## Domain layers

1. `protocol`: stable graph input and prediction output.
2. `validation`: strict graph and conditions validation.
3. `typing`: chemical environment and target-nucleus classification.
4. `equivalence`: symmetry, stereotopicity, and assignment grouping.
5. `shift`: base values plus ordered corrections.
6. `coupling`: explicit, source-backed coupling relationships.
7. `simulation`: line positions and intensities from a resolved spin system.
8. `trace`: rule contributions, source references, and confidence.

Only the first three foundation pieces are present in the initial scaffold.
Unimplemented layers return explicit unsupported diagnostics.

## No fallback rule

Unknown atom environments, unreviewed parameters, unresolved stereochemistry,
and unsupported solvents are domain results, not invitations to choose a
nearby-looking parameter. A prediction may be partial only when each emitted
assignment is fully justified and every omitted target is reported.
