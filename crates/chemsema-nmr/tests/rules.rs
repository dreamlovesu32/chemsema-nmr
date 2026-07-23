use chemsema_nmr::{
    validate_rule_manifest, Nucleus, RuleManifestV1, RuleRecordV1, RuleSourceV1, RuleStatus,
    RULE_MANIFEST_SCHEMA_V1,
};

fn source() -> RuleSourceV1 {
    RuleSourceV1 {
        id: "source-1".to_string(),
        citation: "Example source".to_string(),
        locator: "section 1".to_string(),
        reviewed_on: "2026-07-23".to_string(),
        evidence: "Direct source review".to_string(),
    }
}

#[test]
fn verified_rule_requires_implementation_link() {
    let manifest = RuleManifestV1 {
        schema: RULE_MANIFEST_SCHEMA_V1.to_string(),
        version: "test".to_string(),
        rules: vec![RuleRecordV1 {
            id: "13c.example".to_string(),
            nucleus: Nucleus::Carbon13,
            status: RuleStatus::Verified,
            precedence: 100,
            family: "base-shift".to_string(),
            implementation: None,
            sources: vec![source()],
        }],
    };

    let error = validate_rule_manifest(&manifest).expect_err("implementation is required");
    assert!(error.to_string().contains("implementation"));
}

#[test]
fn draft_rule_may_precede_implementation() {
    let manifest = RuleManifestV1 {
        schema: RULE_MANIFEST_SCHEMA_V1.to_string(),
        version: "test".to_string(),
        rules: vec![RuleRecordV1 {
            id: "13c.example".to_string(),
            nucleus: Nucleus::Carbon13,
            status: RuleStatus::Draft,
            precedence: 100,
            family: "base-shift".to_string(),
            implementation: None,
            sources: vec![source()],
        }],
    };

    validate_rule_manifest(&manifest).expect("draft rule record should be valid");
}
