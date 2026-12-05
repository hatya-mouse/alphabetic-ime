pub trait Ranker {
    fn score(&self, context: &RankingContext, candidate: &Candidate) -> f64;
}
