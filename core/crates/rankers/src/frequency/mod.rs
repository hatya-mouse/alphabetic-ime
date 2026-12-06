mod csv;

use crate::frequency::csv::parse_frequencies;
use engine::{Candidate, InputContext, Ranker};
use std::collections::HashMap;

/// Scores candidates by their frequency in the OANC written corpus.
pub struct FrequencyRanker {
    frequencies: HashMap<String, u64>,
    max_frequency: u64,
}

impl FrequencyRanker {
    /// Creates a ranker from the generated OANC word-frequency CSV.
    pub fn new(frequency_csv: &str) -> anyhow::Result<Self> {
        let frequencies = parse_frequencies(frequency_csv)?;
        let max_frequency = frequencies.values().copied().max().unwrap_or(0);

        Ok(Self {
            frequencies,
            max_frequency,
        })
    }
}

impl Ranker for FrequencyRanker {
    fn score(
        &self,
        _ctx: &InputContext,
        _input: &str,
        candidates: &[Candidate],
    ) -> Vec<Option<f64>> {
        candidates
            .iter()
            .map(|candidate| {
                let frequency = self
                    .frequencies
                    .get(&candidate.word.to_lowercase())
                    .copied()
                    .unwrap_or_default();
                Some(frequency as f64 / self.max_frequency as f64)
            })
            .collect()
    }
}
