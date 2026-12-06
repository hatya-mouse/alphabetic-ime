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
}

impl Provider for DictionaryProvider {
    /// Suggests words in the dictionary starting with the given input.
    fn suggest(&self, _ctx: &InputContext, input: &str) -> Vec<Candidate> {
        self.dictionary
            .get_words_with_prefix(input)
            .into_iter()
            .map(Candidate::new)
            .collect()
    }
}
