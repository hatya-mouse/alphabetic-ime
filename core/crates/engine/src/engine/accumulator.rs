/// Calculates the weighted score for a candidate based on multiple rankers and their respective weights.
pub(super) struct ScoreAccumulator {
    weighted_sum: f64,
}

impl ScoreAccumulator {
    /// Creates a new `ScoreAccumulator` instance.
    pub(super) fn new() -> Self {
        Self { weighted_sum: 0.0 }
    }

    /// Adds a score and its corresponding weight to the accumulator.
    pub(super) fn add(&mut self, score: f64, weight: f64) {
        self.weighted_sum += score * weight;
    }

    /// Calculates the weighted score using the same denominator for every candidate.
    pub(super) fn finish(&self, total_weight: f64) -> Option<f64> {
        if total_weight == 0.0 {
            None
        } else {
            Some(self.weighted_sum / total_weight)
        }
    }
}
