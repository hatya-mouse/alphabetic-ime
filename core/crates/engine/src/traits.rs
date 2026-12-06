use crate::{Candidate, InputContext};

/// Ranker trait defines the interface for scoring candidates based on their relevance.
pub trait Ranker {
    /// Scores the given candidates and returns a vector of optional f64 values representing their scores.
    /// Scores must be in the range of 0.0 to 1.0, where 1.0 is the highest score and 0.0 is the lowest.
    fn score(&self, ctx: &InputContext, input: &str, candidates: &[Candidate]) -> Vec<Option<f64>>;
}

/// Provider trait defines the interface for suggesting candidates based on an input string.
pub trait Provider {
    /// Suggests candidates based on the input string.
    fn suggest(&self, ctx: &InputContext, input: &str) -> Vec<Candidate>;
}
