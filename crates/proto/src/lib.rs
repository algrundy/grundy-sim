//! # proto — grundy-sim's contracts
//!
//! **Status: envelope only (milestone M1).** The record kinds of decision 0007
//! (artifact bundle, answer record, truth record, run manifest, adapter
//! manifest) arrive with the milestones that use them.
//!
//! Every record is a small, fixed [`Envelope`] around a payload whose shape is
//! set by its *kind*. New needs add a new kind with its own schema; they never
//! add fields to a shared structure. That's how decision 0007 keeps the
//! contracts from becoming a god object.
//!
//! This crate sits at the bottom of the workspace and depends on no other
//! grundy-sim crate (decision 0006).

use serde::{Deserialize, Serialize};

/// A schema's name and version, written as `name/version`,
/// for example `grundy-sim.bundle/1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct SchemaId {
    pub name: String,
    pub version: u32,
}

impl SchemaId {
    pub fn new(name: impl Into<String>, version: u32) -> Self {
        SchemaId {
            name: name.into(),
            version,
        }
    }
}

impl std::fmt::Display for SchemaId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.name, self.version)
    }
}

impl From<SchemaId> for String {
    fn from(s: SchemaId) -> String {
        s.to_string()
    }
}

impl TryFrom<String> for SchemaId {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        let (name, version) = s
            .rsplit_once('/')
            .ok_or_else(|| format!("schema id `{s}` must look like `name/version`"))?;
        if name.is_empty() {
            return Err(format!("schema id `{s}` has an empty name"));
        }
        let version = version
            .parse::<u32>()
            .map_err(|_| format!("schema id `{s}` has a version that isn't a whole number"))?;
        Ok(SchemaId {
            name: name.to_string(),
            version,
        })
    }
}

/// Which world a record came from: the pack, the exact pack contents, and the seed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatedFrom {
    pub pack: String,
    /// Digest of the evaluated pack (decision 0003), e.g. `sha256:…`.
    pub pack_digest: String,
    pub seed: u64,
}

/// The fixed header every record carries (decision 0007, section 2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub schema: SchemaId,
    pub id: String,
    pub created_from: CreatedFrom,
    /// Digest of the record's payload, e.g. `sha256:…`.
    pub digest: String,
    /// Free text for humans: the escape valve for anything that has no kind yet.
    /// Scoring, adapters and SCPM never read it to make a decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Envelope {
        Envelope {
            schema: SchemaId::new("grundy-sim.bundle", 1),
            id: "bundle-smallinv-000042".into(),
            created_from: CreatedFrom {
                pack: "smallinv".into(),
                pack_digest: "sha256:abc".into(),
                seed: 42,
            },
            digest: "sha256:def".into(),
            notes: None,
        }
    }

    #[test]
    fn schema_id_round_trips_as_name_slash_version() {
        let json = serde_json::to_string(&SchemaId::new("grundy-sim.answer", 1)).unwrap();
        assert_eq!(json, "\"grundy-sim.answer/1\"");
        let back: SchemaId = serde_json::from_str(&json).unwrap();
        assert_eq!(back, SchemaId::new("grundy-sim.answer", 1));
    }

    #[test]
    fn schema_id_rejects_malformed_strings() {
        for bad in ["\"no-version\"", "\"/1\"", "\"name/one\""] {
            assert!(
                serde_json::from_str::<SchemaId>(bad).is_err(),
                "{bad} should be rejected"
            );
        }
    }

    #[test]
    fn envelope_round_trips_and_omits_empty_notes() {
        let e = sample();
        let json = serde_json::to_string(&e).unwrap();
        assert!(!json.contains("notes"));
        assert_eq!(serde_json::from_str::<Envelope>(&json).unwrap(), e);
    }

    #[test]
    fn envelope_rejects_unknown_fields() {
        // Invariant 05: configuration and records are validated, not trusted.
        let mut v = serde_json::to_value(sample()).unwrap();
        v["surprise"] = serde_json::json!(true);
        assert!(serde_json::from_value::<Envelope>(v).is_err());
    }
}
