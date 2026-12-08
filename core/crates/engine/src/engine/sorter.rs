use crate::{Candidate, ConfiguredRanker, Engine, InputContext, engine::ScoreAccumulator};

impl Engine {
    pub(super) fn sorted_candidates(
        &self,
        ctx: &InputContext,
        input: &str,
    ) -> Vec<(Candidate, f64)> {
        // Generate candidates from all providers
        let mut candidates: Vec<Candidate> = self
            .providers
            .iter()
            .flat_map(|provider| provider.suggest(ctx, input))
            .collect();

        // Rank candidates using the configured rankers
        let mut accumulators: Vec<ScoreAccumulator> = (0..candidates.len())
            .map(|_| ScoreAccumulator::new())
            .collect();
        let total_weight: f64 = self.rankers.iter().map(|ranker| ranker.weight).sum();

        for configured_ranker in &self.rankers {
            let ConfiguredRanker { ranker, weight } = configured_ranker;
            let scores = ranker.score(ctx, input, &candidates);

            assert_eq!(
                scores.len(),
                candidates.len(),
                "Ranker returned an incorrect number of scores: expected {}, got {}",
                candidates.len(),
                scores.len()
            );

            // Add the scores to the corresponding accumulators and apply the weight
            for (accumulator, score) in accumulators.iter_mut().zip(scores) {
                if let Some(score) = score {
                    accumulator.add(score, *weight);
                }
            }
        }

        // Calculate the final scores and sort candidates by score
        let mut ranked: Vec<_> = candidates
            .drain(..)
            .zip(accumulators)
            .map(|(candidate, accumulator)| {
                (candidate, accumulator.finish(total_weight).unwrap_or(0.0))
            })
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));

        ranked
    }
}
