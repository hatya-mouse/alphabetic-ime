use engine::{InputContext, Ranker};

pub struct EmptyRanker;

impl Default for EmptyRanker {
    fn default() -> Self {
        EmptyRanker
    }
}

impl Ranker for EmptyRanker {
    fn score(
        &self,
        _ctx: &InputContext,
        _input: &str,
        candidates: &[engine::Candidate],
    ) -> Vec<Option<f64>> {
        candidates.iter().map(|_| Some(1.0)).collect()
    }
}
