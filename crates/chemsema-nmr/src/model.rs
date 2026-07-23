use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PredictionRequestV1 {
    pub schema: String,
    pub molecule: MoleculeInputV1,
    pub nucleus: Nucleus,
    pub conditions: PredictionConditionsV1,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MoleculeInputV1 {
    pub id: String,
    pub atoms: Vec<AtomInput>,
    pub bonds: Vec<BondInput>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AtomInput {
    pub id: String,
    pub atomic_number: u8,
    #[serde(default)]
    pub isotope: Option<u16>,
    #[serde(default)]
    pub formal_charge: i8,
    #[serde(default)]
    pub radical_electrons: u8,
    pub implicit_hydrogens: u8,
    #[serde(default)]
    pub stereo: Option<AtomStereo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AtomStereo {
    Clockwise,
    Counterclockwise,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BondInput {
    pub id: String,
    pub begin: String,
    pub end: String,
    pub order: BondOrder,
    #[serde(default)]
    pub stereo: Option<BondStereo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BondOrder {
    Single,
    Double,
    Triple,
    Aromatic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BondStereo {
    Cis,
    Trans,
    Either,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Nucleus {
    #[serde(rename = "1H")]
    Hydrogen1,
    #[serde(rename = "13C")]
    Carbon13,
}

impl Nucleus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hydrogen1 => "1H",
            Self::Carbon13 => "13C",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Solvent {
    #[serde(rename = "CDCl3")]
    ChloroformD,
    #[serde(rename = "DMSO-d6")]
    DimethylSulfoxideD6,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PredictionConditionsV1 {
    pub solvent: Solvent,
    #[serde(rename = "frequencyMHz")]
    pub frequency_mhz: f64,
    pub temperature_kelvin: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PredictionResponseV1 {
    pub schema: String,
    pub engine_version: String,
    pub rule_set_version: String,
    pub status: PredictionStatus,
    pub molecule_id: String,
    pub nucleus: Nucleus,
    pub conditions: PredictionConditionsV1,
    pub assignments: Vec<PredictionAssignmentV1>,
    pub couplings: Vec<CouplingV1>,
    pub peaks: Vec<PeakV1>,
    pub diagnostics: Vec<DiagnosticV1>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PredictionStatus {
    Complete,
    Partial,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PredictionAssignmentV1 {
    pub site_ids: Vec<String>,
    pub atom_ids: Vec<String>,
    pub shift_ppm: f64,
    pub integral: f64,
    pub confidence: Confidence,
    pub equivalence_class: String,
    pub contributions: Vec<RuleContributionV1>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Confidence {
    Good,
    Medium,
    Rough,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuleContributionV1 {
    pub rule_id: String,
    pub value_ppm: f64,
    pub role: String,
    pub source_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CouplingV1 {
    pub site_ids: [String; 2],
    pub value_hz: f64,
    pub rule_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PeakV1 {
    pub assignment_indexes: Vec<usize>,
    pub center_ppm: f64,
    pub intensity: f64,
    pub line_positions_ppm: Vec<f64>,
    pub line_intensities: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiagnosticV1 {
    pub code: String,
    pub message: String,
    pub atom_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CapabilitiesV1 {
    pub schema: String,
    pub engine_version: String,
    pub rule_set_version: String,
    pub request_schema: String,
    pub response_schema: String,
    pub nuclei: Vec<NucleusCapabilityV1>,
    pub solvents: Vec<Solvent>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NucleusCapabilityV1 {
    pub nucleus: Nucleus,
    pub shift_prediction: bool,
    pub coupling_prediction: bool,
    pub spectrum_simulation: bool,
    pub verified_rule_count: usize,
}
