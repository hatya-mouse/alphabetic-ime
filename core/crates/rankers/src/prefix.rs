use engine::{Candidate, InputContext, Ranker};

/// Prioritizes exact matches and shorter completions of the current input.
pub struct PrefixRanker;

impl Ranker for PrefixRanker {
    fn score(
        &self,
        _ctx: &InputContext,
        input: &str,
        candidates: &[Candidate],
    ) -> Vec<Option<f64>> {
        if input.is_empty() {
            return vec![Some(1.0); candidates.len()];
        }

        candidates
            .iter()
            .map(|candidate| {
                let score = candidate
                    .word
                    .strip_prefix(input)
                    .map_or(0.0, |suffix| 1.0 / (suffix.chars().count() as f64 + 1.0));
                Some(score)
            })
            .collect()
    }
}
