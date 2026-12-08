mod dictionary;
mod load_json;

use crate::collocation::dictionary::CollocationDictionary;
use engine::{Candidate, InputContext, Ranker};

/// Scores candidates using collocation data.
pub struct CollocationRanker {
    collocations: CollocationDictionary,
}

impl CollocationRanker {
    pub fn new(collocation_data: &str) -> anyhow::Result<Self> {
        let collocations = CollocationDictionary::from_json(collocation_data)?;
        Ok(Self { collocations })
    }
}

impl Ranker for CollocationRanker {
    fn score(
        &self,
        ctx: &InputContext,
        _input: &str,
        candidates: &[Candidate],
    ) -> Vec<Option<f64>> {
        candidates
            .iter()
            .map(|candidate| self.score_candidate(ctx, candidate))
            .collect()
    }
}

impl CollocationRanker {
    fn score_candidate(&self, ctx: &InputContext, candidate: &Candidate) -> Option<f64> {
        if ctx.sentence_start {
            return None;
        }

        let entries = self.collocations.get_entry(&candidate.word)?;

        let mut best_score: Option<f64> = None;

        for entry in entries {
            for relations in entry.relations.values() {
                for collocation in relations {
                    let distance = ctx
                        .preceding_words
                        .iter()
                        .rev()
                        .position(|word| word.eq_ignore_ascii_case(&collocation.lemma));

                    if let Some(distance) = distance {
                        let distance_factor = 1.0 / (1.0 + distance as f64);
                        let score = collocation.normalized_score() * distance_factor;

                        best_score = Some(best_score.unwrap_or(f64::NEG_INFINITY).max(score));
                    }
                }
            }
        }

        best_score
    }
}
