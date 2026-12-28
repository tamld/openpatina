//! Decision records. A decision is refused without its conditions, because a
//! choice that is remembered without its context gets repeated in the wrong place.

use serde::{Deserialize, Serialize};

use crate::clock;

pub const EXPIRED: &str = "expired";
pub const WAS_WRONG: &str = "was_wrong";
const REASONS: [&str; 2] = [EXPIRED, WAS_WRONG];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Decision {
    pub title: String,
    pub choice: String,
    pub reason: String,
    pub trade_off: String,
    pub applies_when: Vec<Condition>,
    pub rejected: Vec<Rejected>,
    pub evidence: Vec<String>,
    pub decided_by: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub project: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub host: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub task: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub review_by: String,
    /// What turned out different from what was expected.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub surprise: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub supersedes: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub supersedes_reason: String,
    /// Active decisions about the same thing that stay valid under their own conditions.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub coexists_with: Vec<String>,
    /// Earlier decisions that this one rests on. When one is replaced, this one must be checked again.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub because_of: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Rejected {
    pub option: String,
    pub why_not: String,
}

/// A condition, with or without a way to measure it. The check is only shown, never run by us.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged, expecting = "applies_when: each entry is a text, or {when, check}")]
pub enum Condition {
    Text(String),
    Checked { when: String, check: String },
}

impl Condition {
    pub fn when(&self) -> &str {
        match self {
            Self::Text(when) | Self::Checked { when, .. } => when,
        }
    }

    pub fn check(&self) -> Option<&str> {
        match self {
            Self::Checked { check, .. } if !check.trim().is_empty() => Some(check),
            _ => None,
        }
    }
}

impl From<&str> for Condition {
    fn from(when: &str) -> Self {
        Self::Text(when.into())
    }
}

impl Decision {
    /// Everything that is wrong, so the caller can fix it in one go.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (name, value) in
            [("title", &self.title), ("choice", &self.choice), ("reason", &self.reason), ("trade_off", &self.trade_off)]
        {
            if value.trim().is_empty() {
                out.push(format!("{name}: required text"));
            }
        }
        for (name, text) in
            [("title", &self.title), ("project", &self.project), ("host", &self.host), ("task", &self.task)]
        {
            if text.chars().count() > 160 || text.contains(char::is_control) {
                out.push(format!("{name}: one line of at most 160 characters"));
            }
        }
        if self.applies_when.len() > 12 || self.applies_when.iter().any(|c| c.when().chars().count() > 280) {
            out.push("applies_when: at most 12 conditions of at most 280 characters each".into());
        }
        if self.applies_when.is_empty() || self.applies_when.iter().any(|c| c.when().trim().is_empty()) {
            out.push("applies_when: required list of conditions, each a text or {when, check}".into());
        }
        if self.evidence.is_empty() || self.evidence.iter().any(|v| v.trim().is_empty()) {
            out.push("evidence: required list of texts".into());
        }
        if self.rejected.is_empty()
            || self.rejected.iter().any(|r| r.option.trim().is_empty() || r.why_not.trim().is_empty())
        {
            out.push(
                "rejected: at least one {option, why_not}; with no alternative it is a fact, use `recall add`".into(),
            );
        }
        match self.decided_by.as_str() {
            "agent" => {}
            "owner" if self.evidence.iter().any(|e| e.starts_with("owner:")) => {}
            "owner" => {
                out.push("evidence: an owner decision needs an entry 'owner: <date>, <what the owner said>'".into())
            }
            _ => out.push("decided_by: owner or agent".into()),
        }
        if !self.review_by.is_empty() && !clock::is_date(&self.review_by) {
            out.push("review_by: a date, YYYY-MM-DD".into());
        }
        if self.because_of.len() > 12 || self.because_of.iter().any(|id| id.trim().is_empty()) {
            out.push("because_of: at most 12 ids of earlier decisions".into());
        }
        if !self.supersedes.is_empty() && self.because_of.contains(&self.supersedes) {
            out.push("because_of: a decision cannot rest on the one it replaces; name what made you change it".into());
        }
        if !self.supersedes.is_empty() && !REASONS.contains(&self.supersedes_reason.as_str()) {
            out.push(
                "supersedes_reason: expired (it was right, its conditions ended) or was_wrong (it was never right)"
                    .into(),
            );
        }
        if self.supersedes.is_empty() && !self.supersedes_reason.is_empty() {
            out.push("supersedes: the id of the decision that supersedes_reason is about".into());
        }
        out
    }
}
