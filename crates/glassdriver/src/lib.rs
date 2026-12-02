//! glassdriver: an auditable, safety-first runtime for AI agents that drive a browser.
//!
//! Status: early scaffold. The planned layers are:
//! - `driver`: talks to `agent-browser` (Apache-2.0) as a subprocess with `--json`
//! - `script`: runs a multi-step task as one script in an embedded, capability-limited JS engine
//! - `sites`: per-site learnings (page structure, selectors, waits, pitfalls) loaded from files
//! - `safety`: domain allowlist double-check, `Approver` for writes, read-back verification,
//!   audit hook, and "re-snapshot instead of guessing" for stale refs
//! - `handoff`: hand the browser to a human and resume afterwards

/// Decides whether a write may run. Implementations show the pending write to a human.
pub trait Approver {
    fn approve(&self, request: &WriteRequest) -> Approval;
}

/// A write the agent wants to perform, described for a human reviewer.
#[derive(Debug, Clone)]
pub struct WriteRequest {
    pub site: String,
    pub target: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Approval {
    Approved,
    Rejected { reason: String },
}

/// The default approver refuses every write, so a runtime is read-only unless one is supplied.
pub struct DenyAll;

impl Approver for DenyAll {
    fn approve(&self, _request: &WriteRequest) -> Approval {
        Approval::Rejected { reason: "no approver configured (read-only)".into() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_read_only() {
        let r = WriteRequest { site: "example".into(), target: "#field".into(), value: "x".into() };
        assert!(matches!(DenyAll.approve(&r), Approval::Rejected { .. }));
    }
}
