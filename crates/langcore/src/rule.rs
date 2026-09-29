//! Rules and rule sets.

use std::sync::Arc;

use crate::{Diagnostic, Document, LanguageId};

/// A stateless, deterministic check that produces zero or more [`Diagnostic`]s.
///
/// Implementations must be pure: no randomness, no I/O, no network. Rules are
/// grouped in [`RuleSet`]s, typically one per language pack.
pub trait Rule: Send + Sync {
    /// Stable identifier, namespaced by language, e.g. `en/word-order/...`.
    fn id(&self) -> &str;

    /// The language this rule applies to.
    fn language(&self) -> LanguageId;

    /// Runs the check against a document.
    fn check(&self, document: &Document) -> Vec<Diagnostic>;
}

/// An ordered collection of [`Rule`]s.
///
/// Rules are held behind [`Arc`] so a rule set can be cheaply cloned into another
/// set (e.g. when a registry flattens per-pack rule sets).
#[derive(Default, Clone)]
pub struct RuleSet {
    rules: Vec<Arc<dyn Rule>>,
}

impl RuleSet {
    /// An empty rule set.
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Registers a rule.
    pub fn push(&mut self, rule: impl Rule + 'static) {
        self.rules.push(Arc::new(rule));
    }

    /// Registers a shared rule.
    pub fn push_shared(&mut self, rule: Arc<dyn Rule>) {
        self.rules.push(rule);
    }

    /// Registers a boxed rule.
    pub fn push_boxed(&mut self, rule: Box<dyn Rule>) {
        self.rules.push(Arc::from(rule));
    }

    /// Number of registered rules.
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Whether the set is empty.
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// The registered rules.
    pub fn rules(&self) -> &[Arc<dyn Rule>] {
        &self.rules
    }

    /// Clones this set's rules into `into`.
    pub fn extend_into(&self, into: &mut RuleSet) {
        into.rules.extend(self.rules.iter().cloned());
    }

    /// Consumes the set, returning its rules.
    pub fn into_vec(self) -> Vec<Arc<dyn Rule>> {
        self.rules
    }

    /// Runs every rule that applies to the document's language.
    pub fn check(&self, document: &Document) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        for rule in &self.rules {
            if rule.language() == document.language {
                diagnostics.extend(rule.check(document));
            }
        }
        diagnostics.sort_by_key(|d| (d.span.start, d.span.end));
        diagnostics
    }
}
