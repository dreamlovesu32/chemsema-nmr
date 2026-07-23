# Source register

This file records source families. Rule-level locators and review evidence live
in `rules/manifest.v1.json`.

## Method architecture

- James R. Cheeseman and Æleen Frisch, *Predicting Magnetic Properties with
  ChemDraw and Gaussian*. The ChemNMR description states that estimation starts
  from a molecular-mechanics atom-type base value and applies bonded-group
  corrections. The document also shows `Base / Incr. / Comment` protocol output.
  Public university-hosted copy:
  <https://www.model.u-szeged.hu/cd/content/karsai/Selections%20from%20the%20school%20in%202007/Chemistry/Molecular_design/Molecular_design.pdf>
- Aires-de-Sousa et al., *Using Neural Networks for 13C NMR Chemical Shift
  Prediction—Comparison with Traditional Methods*, identifies ChemDraw among
  incremental methods:
  <https://pubmed.ncbi.nlm.nih.gov/12323143/>

These sources establish architecture and comparison terminology. They do not
provide a complete redistributable ChemDraw parameter table.

## Product behavior

- ChemDraw user documentation describes additivity-rule coverage, prediction
  conditions, assignments, limitations, and user-supplied proton shift
  correction data.

Product documentation and black-box observations are interoperability evidence,
not the sole scientific authority for a rule value.

## Experimental data

No experimental dataset has been accepted into the repository yet. Each future
dataset requires:

- a stable source URL or DOI;
- a redistribution or download-cache decision;
- nucleus, solvent, temperature, and frequency metadata;
- atom-level assignment quality classification;
- a train/research/validation role that prevents circular acceptance.
