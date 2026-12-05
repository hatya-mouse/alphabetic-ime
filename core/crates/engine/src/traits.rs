use crate::Candidate;

pub trait Ranker {
    fn score(&self, candidate: &[Candidate]) -> Vec<Option<f64>>;
}

pub trait Provider {
    fn suggest(&self, input: &str) -> Vec<Candidate>;
}
