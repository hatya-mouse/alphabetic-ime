use engine::Ranker;

pub struct EmptyRanker;

impl Default for EmptyRanker {
    fn default() -> Self {
        EmptyRanker
    }
}

impl Ranker for EmptyRanker {
    fn score(&self, candidate: &[engine::Candidate]) -> Vec<Option<f64>> {
        candidate.iter().map(|_| Some(1.0)).collect()
    }
}
