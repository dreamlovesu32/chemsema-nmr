use crate::{
    validate_request, CapabilitiesV1, DiagnosticV1, Nucleus, PredictionError, PredictionRequestV1,
    PredictionResponseV1, PredictionStatus, RuleManifestV1, Solvent, CAPABILITIES_SCHEMA_V1,
    REQUEST_SCHEMA_V1, RESPONSE_SCHEMA_V1,
};

#[derive(Debug, Clone)]
pub struct PredictionEngine {
    rules: RuleManifestV1,
}

impl PredictionEngine {
    pub fn new(rules: RuleManifestV1) -> Result<Self, PredictionError> {
        rules.validate()?;
        Ok(Self { rules })
    }

    pub fn capabilities(&self) -> CapabilitiesV1 {
        CapabilitiesV1 {
            schema: CAPABILITIES_SCHEMA_V1.to_string(),
            engine_version: env!("CARGO_PKG_VERSION").to_string(),
            rule_set_version: self.rules.version.clone(),
            request_schema: REQUEST_SCHEMA_V1.to_string(),
            response_schema: RESPONSE_SCHEMA_V1.to_string(),
            nuclei: [Nucleus::Hydrogen1, Nucleus::Carbon13]
                .into_iter()
                .map(|nucleus| {
                    let verified_rule_count = self.rules.verified_count(nucleus);
                    crate::model::NucleusCapabilityV1 {
                        nucleus,
                        shift_prediction: verified_rule_count > 0,
                        coupling_prediction: false,
                        spectrum_simulation: false,
                        verified_rule_count,
                    }
                })
                .collect(),
            solvents: vec![Solvent::ChloroformD, Solvent::DimethylSulfoxideD6],
        }
    }

    pub fn predict(
        &self,
        request: PredictionRequestV1,
    ) -> Result<PredictionResponseV1, PredictionError> {
        validate_request(&request)?;

        let target_atom_ids: Vec<String> = request
            .molecule
            .atoms
            .iter()
            .filter(|atom| match request.nucleus {
                Nucleus::Hydrogen1 => atom.atomic_number == 1 || atom.implicit_hydrogens > 0,
                Nucleus::Carbon13 => atom.atomic_number == 6,
            })
            .map(|atom| atom.id.clone())
            .collect();

        if self.rules.verified_count(request.nucleus) == 0 || target_atom_ids.is_empty() {
            return Ok(PredictionResponseV1 {
                schema: RESPONSE_SCHEMA_V1.to_string(),
                engine_version: env!("CARGO_PKG_VERSION").to_string(),
                rule_set_version: self.rules.version.clone(),
                status: PredictionStatus::Unsupported,
                molecule_id: request.molecule.id,
                nucleus: request.nucleus,
                conditions: request.conditions,
                assignments: Vec::new(),
                couplings: Vec::new(),
                peaks: Vec::new(),
                diagnostics: vec![DiagnosticV1 {
                    code: "no-verified-rule-coverage".to_string(),
                    message: format!(
                        "No source-reviewed {} rule covers this molecule.",
                        request.nucleus.as_str()
                    ),
                    atom_ids: target_atom_ids,
                }],
            });
        }

        Err(PredictionError::unsupported(
            request.nucleus,
            target_atom_ids,
        ))
    }
}
