use chemsema_nmr::{
    validate_request, AtomInput, BondInput, BondOrder, MoleculeInputV1, Nucleus,
    PredictionConditionsV1, PredictionEngine, PredictionRequestV1, PredictionStatus,
    RuleManifestV1, Solvent, REQUEST_SCHEMA_V1, RULE_MANIFEST_SCHEMA_V1,
};

fn methane_request() -> PredictionRequestV1 {
    PredictionRequestV1 {
        schema: REQUEST_SCHEMA_V1.to_string(),
        molecule: MoleculeInputV1 {
            id: "methane".to_string(),
            atoms: vec![AtomInput {
                id: "a1".to_string(),
                atomic_number: 6,
                isotope: None,
                formal_charge: 0,
                radical_electrons: 0,
                implicit_hydrogens: 4,
                stereo: None,
            }],
            bonds: Vec::new(),
        },
        nucleus: Nucleus::Carbon13,
        conditions: PredictionConditionsV1 {
            solvent: Solvent::ChloroformD,
            frequency_mhz: 100.6,
            temperature_kelvin: 298.15,
        },
    }
}

#[test]
fn valid_request_is_accepted() {
    validate_request(&methane_request()).expect("methane request should be valid");
}

#[test]
fn unknown_bond_endpoint_is_rejected() {
    let mut request = methane_request();
    request.molecule.bonds.push(BondInput {
        id: "b1".to_string(),
        begin: "a1".to_string(),
        end: "missing".to_string(),
        order: BondOrder::Single,
        stereo: None,
    });
    let error = validate_request(&request).expect_err("unknown endpoint must fail");
    assert!(error.to_string().contains("unknown atom `missing`"));
}

#[test]
fn empty_verified_rule_set_returns_explicit_unsupported() {
    let engine = PredictionEngine::new(RuleManifestV1 {
        schema: RULE_MANIFEST_SCHEMA_V1.to_string(),
        version: "0.1.0-foundation".to_string(),
        rules: Vec::new(),
    })
    .expect("empty manifest is valid");

    let response = engine
        .predict(methane_request())
        .expect("unsupported is a structured response");

    assert_eq!(response.status, PredictionStatus::Unsupported);
    assert!(response.assignments.is_empty());
    assert_eq!(response.diagnostics[0].code, "no-verified-rule-coverage");
}
