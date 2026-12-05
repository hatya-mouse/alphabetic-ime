mod accumulator;
mod sorter;

use crate::{ConfiguredRanker, InputContext, Provider, engine::accumulator::ScoreAccumulator};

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

    /// Generates suggestions for the given input, returning a list of candidate words and their scores.
    pub fn suggest_with_scores(&self, ctx: &InputContext, input: &str) -> Vec<(String, f64)> {
        // Return the sorted candidate words and their scores
        self.sorted_candidates(ctx, input)
            .into_iter()
            .map(|(candidate, score)| (candidate.word, score))
            .collect()
    }

    /// Generates suggestions for the given input.
    pub fn suggest(&self, ctx: &InputContext, input: &str) -> Vec<String> {
        self.sorted_candidates(ctx, input)
            .into_iter()
            .map(|(candidate, _)| candidate.word)
            .collect()
    }
}
