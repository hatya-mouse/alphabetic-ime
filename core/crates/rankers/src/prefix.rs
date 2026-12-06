use engine::{Candidate, InputContext, Ranker};

/// Prioritizes candidates that begin with the current input.
pub struct PrefixRanker;

impl Ranker for PrefixRanker {
    fn score(
        &self,
        _ctx: &InputContext,
        input: &str,
        candidates: &[Candidate],
    ) -> Vec<Option<f64>> {
        candidates
            .iter()
            .map(|candidate| Some(f64::from(candidate.word.starts_with(input))))
            .collect()
    }
}
