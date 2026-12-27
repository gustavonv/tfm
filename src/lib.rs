//! True / False / Maybe. An interaction changes a model. An observation
//! answers one question about its current state.
//!
//! ```
//! use tfm::Maybe;
//!
//! let mut light = Maybe::new([20, 40, 60]);
//! assert!(light.observe(|s| s[2] >= 50));
//! assert!(!light.observe(|s| s.iter().all(|&x| x >= 50)));
//! light.interact(|s| *s = [90, 75, 60]);
//! assert!(light.observe(|s| s.iter().all(|&x| x >= 50)));
//! ```
#![no_std]
#![forbid(unsafe_code)]

/// State that can keep evolving after any number of observations.
///
/// The caller chooses the representation and how much history to retain.
/// There is no required clock, reward function or built-in agent objective.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maybe<S>(S);

impl<S> Maybe<S> {
    /// Start with a model-specific state.
    pub const fn new(initial: S) -> Self {
        Self(initial)
    }

    /// Apply a transition. It may also return a result, such as a fresh cup.
    pub fn interact<R>(&mut self, transition: impl FnOnce(&mut S) -> R) -> R {
        transition(&mut self.0)
    }

    /// Ask a yes/no question. The observer borrows the state.
    pub fn observe(&self, question: impl FnOnce(&S) -> bool) -> bool {
        question(&self.0)
    }

    /// Expose the evidence so that a second observer can ask a different question.
    pub const fn evidence(&self) -> &S {
        &self.0
    }
}

/// A toy model of steeping the same leaves in successive cups of fresh water.
///
/// The units are illustrative. Each infusion transfers half of the available
/// units, rounded up. The total amount in the leaves and cups is conserved.
pub mod tea {
    use super::Maybe;

    /// Transfer from the same leaves into a new, empty cup.
    pub fn steep(leaves: &mut Maybe<u32>) -> Maybe<u32> {
        leaves.interact(|remaining| {
            let extracted = remaining.div_ceil(2);
            *remaining -= extracted;
            Maybe::new(extracted)
        })
    }
}
