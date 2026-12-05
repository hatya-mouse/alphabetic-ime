mod dictionary;

use engine::Ranker;

use crate::collocation::dictionary::CollocationDictionary;

/// Scores candidates using collocation data.
pub struct CollocationRanker {
    collocations: CollocationDictionary,
}

impl Ranker for CollocationRanker {
    fn score(&self, candidate: &[engine::Candidate]) -> Vec<Option<f64>> {}
}
