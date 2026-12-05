use crate::Candidate;

pub trait Ranker {
    fn score(&self, candidate: &Candidate) -> f64;
}

pub trait Provider {
    fn suggest(&self, input: &str) -> Vec<Candidate>;
}
