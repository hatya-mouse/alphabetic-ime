mod accumulator;

use crate::{Candidate, ConfiguredRanker, Provider, engine::accumulator::ScoreAccumulator};

/// Generates sorted suggestions from given providers and rankers.
pub struct Engine {
    /// The providers used to generate suggestions.
    providers: Vec<Box<dyn Provider>>,
    /// The weights assigned to each ranker for scoring.
    rankers: Vec<ConfiguredRanker>,
}

impl Engine {
    /// Creates a new `Engine` instance with the given providers and rankers.
    pub fn new(providers: Vec<Box<dyn Provider>>, rankers: Vec<ConfiguredRanker>) -> Self {
        Self { providers, rankers }
    }

    /// Generates suggestions for the given input.
    pub fn suggest(&self, input: &str) -> Vec<String> {
        // Generate candidates from all providers
        let mut candidates: Vec<Candidate> = self
            .providers
            .iter()
            .flat_map(|provider| provider.suggest(input))
            .collect();

        // Rank candidates using the configured rankers
        let mut accumulators: Vec<ScoreAccumulator> = (0..candidates.len())
            .map(|_| ScoreAccumulator::new())
            .collect();

        for configured_ranker in &self.rankers {
            let ConfiguredRanker { ranker, weight } = configured_ranker;
            let scores = ranker.score(&candidates);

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
            .filter_map(|(candidate, accumulator)| {
                accumulator.finish().map(|score| (candidate, score))
            })
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));

        // Return the sorted candidate words
        ranked
            .into_iter()
            .map(|(candidate, _)| candidate.word)
            .collect()
    }
}
