/// Calculates the weighted score for a candidate based on multiple rankers and their respective weights.
pub(super) struct ScoreAccumulator {
    weighted_sum: f64,
    total_weight: f64,
}

impl ScoreAccumulator {
    /// Creates a new `ScoreAccumulator` instance.
    pub(super) fn new() -> Self {
        Self {
            weighted_sum: 0.0,
            total_weight: 0.0,
        }
    }

    /// Adds a score and its corresponding weight to the accumulator.
    pub(super) fn add(&mut self, score: f64, weight: f64) {
        self.weighted_sum += score * weight;
        self.total_weight += weight;
    }

    /// Calculates the final weighted score. Returns None if no weights were added, otherwise returns the weighted average.
    pub(super) fn finish(&self) -> Option<f64> {
        if self.total_weight == 0.0 {
            None
        } else {
            Some(self.weighted_sum / self.total_weight)
        }
    }
}
