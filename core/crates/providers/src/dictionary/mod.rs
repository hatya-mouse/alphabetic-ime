mod search;
mod trie;

use crate::dictionary::trie::Trie;
use engine::{Candidate, InputContext, Provider};

/// Provides suggestions based on a word list.
pub struct DictionaryProvider {
    dictionary: Trie,
}

impl DictionaryProvider {
    /// Creates a new `DictionaryProvider` from a word list.
    pub fn new(word_lists: &[&str]) -> anyhow::Result<Self> {
        Ok(Self {
            dictionary: Trie::from_word_lists(word_lists),
        })
    }

    /// Suggests words whose prefixes are within the given Levenshtein distance.
    pub fn suggest_fuzzy(&self, input: &str, max_dist: usize, limit: usize) -> Vec<Candidate> {
        self.dictionary
            .get_words_with_fuzzy_prefix(input, max_dist, limit)
            .into_iter()
            .map(Candidate::new)
            .collect()
    }
}

impl Provider for DictionaryProvider {
    /// Suggests words in the dictionary starting with the given input.
    fn suggest(&self, _ctx: &InputContext, input: &str) -> Vec<Candidate> {
        if input.len() < 4 {
            // Exact match implementation
            let candidates: Vec<Candidate> = self
                .dictionary
                .get_words_with_prefix(input)
                .into_iter()
                .map(Candidate::new)
                .collect();

            if !candidates.is_empty() {
                return candidates;
            }
        }

        // Fuzzy match implementation
        self.suggest_fuzzy(input, 1, 10)
    }
}
