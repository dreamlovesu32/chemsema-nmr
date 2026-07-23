use std::collections::BTreeSet;

use crate::{PredictionRequestV1, RuleManifestV1, ValidationError, REQUEST_SCHEMA_V1};

pub fn validate_request(request: &PredictionRequestV1) -> Result<(), ValidationError> {
    if request.schema != REQUEST_SCHEMA_V1 {
        return Err(ValidationError::Schema {
            expected: REQUEST_SCHEMA_V1,
            actual: request.schema.clone(),
        });
    }
    if request.molecule.id.trim().is_empty() {
        return Err(ValidationError::EmptyIdentifier {
            kind: "molecule".to_string(),
        });
    }
    if request.molecule.atoms.is_empty() {
        return Err(ValidationError::EmptyMolecule);
    }
    if !request.conditions.frequency_mhz.is_finite() || request.conditions.frequency_mhz <= 0.0 {
        return Err(ValidationError::InvalidCondition {
            field: "frequencyMHz".to_string(),
        });
    }
    if !request.conditions.temperature_kelvin.is_finite()
        || request.conditions.temperature_kelvin <= 0.0
    {
        return Err(ValidationError::InvalidCondition {
            field: "temperatureKelvin".to_string(),
        });
    }

    let mut atom_ids = BTreeSet::new();
    for atom in &request.molecule.atoms {
        validate_identifier("atom", &atom.id)?;
        if !atom_ids.insert(atom.id.as_str()) {
            return Err(ValidationError::DuplicateIdentifier {
                kind: "atom".to_string(),
                id: atom.id.clone(),
            });
        }
        if atom.atomic_number == 0 {
            return Err(ValidationError::InvalidAtomicNumber {
                atom_id: atom.id.clone(),
            });
        }
    }

    let mut bond_ids = BTreeSet::new();
    let mut endpoint_pairs = BTreeSet::new();
    for bond in &request.molecule.bonds {
        validate_identifier("bond", &bond.id)?;
        if !bond_ids.insert(bond.id.as_str()) {
            return Err(ValidationError::DuplicateIdentifier {
                kind: "bond".to_string(),
                id: bond.id.clone(),
            });
        }
        if bond.begin == bond.end {
            return Err(ValidationError::SelfBond {
                bond_id: bond.id.clone(),
                atom_id: bond.begin.clone(),
            });
        }
        for endpoint in [&bond.begin, &bond.end] {
            if !atom_ids.contains(endpoint.as_str()) {
                return Err(ValidationError::UnknownBondEndpoint {
                    bond_id: bond.id.clone(),
                    atom_id: endpoint.clone(),
                });
            }
        }
        let pair = if bond.begin < bond.end {
            (bond.begin.as_str(), bond.end.as_str())
        } else {
            (bond.end.as_str(), bond.begin.as_str())
        };
        if !endpoint_pairs.insert(pair) {
            return Err(ValidationError::DuplicateBondEndpoints {
                begin: pair.0.to_string(),
                end: pair.1.to_string(),
            });
        }
    }

    Ok(())
}

pub fn validate_rule_manifest(manifest: &RuleManifestV1) -> Result<(), ValidationError> {
    manifest.validate()
}

fn validate_identifier(kind: &str, id: &str) -> Result<(), ValidationError> {
    if id.trim().is_empty() {
        return Err(ValidationError::EmptyIdentifier {
            kind: kind.to_string(),
        });
    }
    Ok(())
}
