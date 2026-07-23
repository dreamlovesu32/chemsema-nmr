# ChemSema integration contract

ChemSema owns molecule and spectrum objects. ChemSema NMR owns only prediction.

The adapter must preserve ChemSema string atom identifiers without renumbering.
It must provide:

- atomic number and isotope;
- formal charge and radical electron count;
- explicit bond order;
- resolved implicit-hydrogen count;
- atom and bond stereochemistry, including an explicit `unknown` value when
  stereochemistry is present but unresolved;
- solvent, frequency, and temperature.

The response preserves atom identifiers in assignments. Each assignment also
contains opaque prediction-site identifiers. A `13C` site normally maps to one
carbon atom; multiple `1H` sites may map to the same heavy atom so
diastereotopic hydrogens remain distinguishable. Couplings refer to site
identifiers, never drawing coordinates. ChemSema may therefore attach generated
peaks to native atom references without coordinate matching.

The predictor never writes CCJS directly. The host converts a successful
prediction response into the versioned native spectrum object defined by
ChemSema.
