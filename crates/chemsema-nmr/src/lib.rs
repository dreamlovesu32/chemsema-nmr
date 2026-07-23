mod engine;
mod error;
mod model;
mod rules;
mod validate;

pub use engine::PredictionEngine;
pub use error::{PredictionError, ValidationError};
pub use model::{
    AtomInput, AtomStereo, BondInput, BondOrder, BondStereo, CapabilitiesV1, Confidence,
    CouplingV1, DiagnosticV1, MoleculeInputV1, Nucleus, PeakV1, PredictionAssignmentV1,
    PredictionConditionsV1, PredictionRequestV1, PredictionResponseV1, PredictionStatus,
    RuleContributionV1, Solvent,
};
pub use rules::{RuleManifestV1, RuleRecordV1, RuleSourceV1, RuleStatus, RULE_MANIFEST_SCHEMA_V1};
pub use validate::{validate_request, validate_rule_manifest};

pub const REQUEST_SCHEMA_V1: &str = "chemsema.nmr-prediction-request.v1";
pub const RESPONSE_SCHEMA_V1: &str = "chemsema.nmr-prediction-response.v1";
pub const CAPABILITIES_SCHEMA_V1: &str = "chemsema.nmr-capabilities.v1";
