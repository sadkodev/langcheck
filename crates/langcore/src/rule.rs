//! Rules and rule sets.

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
#[derive(Default)]
pub struct RuleSet {
    rules: Vec<Box<dyn Rule>>,
}

impl RuleSet {
    /// An empty rule set.
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Registers a rule.
    pub fn push(&mut self, rule: impl Rule + 'static) {
        self.rules.push(Box::new(rule));
    }

    /// Registers a boxed rule.
    pub fn push_boxed(&mut self, rule: Box<dyn Rule>) {
        self.rules.push(rule);
    }

    /// Number of registered rules.
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Whether the set is empty.
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Consumes the set, returning its boxed rules.
    pub fn into_vec(self) -> Vec<Box<dyn Rule>> {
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
