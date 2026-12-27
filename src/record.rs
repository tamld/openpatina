//! The one data type of the tool: a record with a scope and links.

use serde::{Deserialize, Serialize};

/// Kinds are open, but two have a meaning for the reader of an answer:
/// `knowledge` holds until it is disproved, `decision` only while its conditions hold.
pub const DECISION: &str = "decision";
pub const KNOWLEDGE: &str = "knowledge";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Record {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub body: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub status: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub project: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub host: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub task: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub source: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub created: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
}

/// A directed link, for example decision -> `evidence` -> note.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub rel: String,
    pub to: String,
}

/// Tags are stored one per line, so each must be one line with something in it.
pub fn clean_tags(tags: &[String]) -> Vec<String> {
    tags.iter().map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty()).collect()
}

/// Limits a search to one context. Empty fields do not limit.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Scope {
    pub kind: String,
    pub project: String,
    pub host: String,
    pub task: String,
    pub status: String,
}
