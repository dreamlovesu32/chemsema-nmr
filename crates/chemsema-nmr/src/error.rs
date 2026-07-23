use thiserror::Error;

use crate::Nucleus;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum ValidationError {
    #[error("expected schema `{expected}`, received `{actual}`")]
    Schema {
        expected: &'static str,
        actual: String,
    },
    #[error("{kind} identifier must not be empty")]
    EmptyIdentifier { kind: String },
    #[error("duplicate {kind} identifier `{id}`")]
    DuplicateIdentifier { kind: String, id: String },
    #[error("molecule must contain at least one atom")]
    EmptyMolecule,
    #[error("rule manifest version must not be empty")]
    MissingManifestVersion,
    #[error("atom `{atom_id}` has invalid atomic number 0")]
    InvalidAtomicNumber { atom_id: String },
    #[error("condition `{field}` must be a finite positive number")]
    InvalidCondition { field: String },
    #[error("bond `{bond_id}` references unknown atom `{atom_id}`")]
    UnknownBondEndpoint { bond_id: String, atom_id: String },
    #[error("bond `{bond_id}` connects atom `{atom_id}` to itself")]
    SelfBond { bond_id: String, atom_id: String },
    #[error("more than one bond connects `{begin}` and `{end}`")]
    DuplicateBondEndpoints { begin: String, end: String },
    #[error("rule `{rule_id}` is missing required field `{field}`")]
    MissingRuleField { rule_id: String, field: String },
    #[error("rule `{rule_id}` has an incomplete source record")]
    IncompleteRuleSource { rule_id: String },
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum PredictionError {
    #[error(transparent)]
    InvalidRequest(#[from] ValidationError),
    #[error("no verified {nucleus} rule covers atoms: {atom_ids:?}")]
    Unsupported {
        nucleus: &'static str,
        atom_ids: Vec<String>,
    },
}

impl PredictionError {
    pub fn unsupported(nucleus: Nucleus, atom_ids: Vec<String>) -> Self {
        Self::Unsupported {
            nucleus: nucleus.as_str(),
            atom_ids,
        }
    }
}
