use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{Nucleus, ValidationError};

pub const RULE_MANIFEST_SCHEMA_V1: &str = "chemsema.nmr-rule-manifest.v1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuleManifestV1 {
    pub schema: String,
    pub version: String,
    pub rules: Vec<RuleRecordV1>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuleRecordV1 {
    pub id: String,
    pub nucleus: Nucleus,
    pub status: RuleStatus,
    pub precedence: u32,
    pub family: String,
    pub implementation: Option<String>,
    pub sources: Vec<RuleSourceV1>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RuleStatus {
    Draft,
    Verified,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuleSourceV1 {
    pub id: String,
    pub citation: String,
    pub locator: String,
    pub reviewed_on: String,
    pub evidence: String,
}

impl RuleManifestV1 {
    pub fn verified_count(&self, nucleus: Nucleus) -> usize {
        self.rules
            .iter()
            .filter(|rule| rule.nucleus == nucleus && rule.status == RuleStatus::Verified)
            .count()
    }

    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.schema != RULE_MANIFEST_SCHEMA_V1 {
            return Err(ValidationError::Schema {
                expected: RULE_MANIFEST_SCHEMA_V1,
                actual: self.schema.clone(),
            });
        }
        if self.version.trim().is_empty() {
            return Err(ValidationError::MissingManifestVersion);
        }

        let mut ids = BTreeSet::new();
        for rule in &self.rules {
            if rule.id.trim().is_empty() {
                return Err(ValidationError::EmptyIdentifier {
                    kind: "rule".to_string(),
                });
            }
            if !ids.insert(rule.id.as_str()) {
                return Err(ValidationError::DuplicateIdentifier {
                    kind: "rule".to_string(),
                    id: rule.id.clone(),
                });
            }
            if rule.family.trim().is_empty() {
                return Err(ValidationError::MissingRuleField {
                    rule_id: rule.id.clone(),
                    field: "family".to_string(),
                });
            }
            if rule.sources.is_empty() {
                return Err(ValidationError::MissingRuleField {
                    rule_id: rule.id.clone(),
                    field: "sources".to_string(),
                });
            }
            if rule.status == RuleStatus::Verified && rule.implementation.is_none() {
                return Err(ValidationError::MissingRuleField {
                    rule_id: rule.id.clone(),
                    field: "implementation".to_string(),
                });
            }
            for source in &rule.sources {
                if source.id.trim().is_empty()
                    || source.citation.trim().is_empty()
                    || source.locator.trim().is_empty()
                    || source.reviewed_on.trim().is_empty()
                    || source.evidence.trim().is_empty()
                {
                    return Err(ValidationError::IncompleteRuleSource {
                        rule_id: rule.id.clone(),
                    });
                }
            }
        }
        Ok(())
    }
}
