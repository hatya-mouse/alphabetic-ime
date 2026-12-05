mod trie;

use crate::dictionary::trie::Trie;
use engine::{Candidate, Provider};

/// Provides suggestions based on a word list.
pub struct DictionaryProvider {
    dictionary: Trie,
}

impl DictionaryProvider {
    pub fn new(word_list: String) -> anyhow::Result<Self> {
        Ok(Self {
            dictionary: Trie::from_word_list(word_list),
        })
    }
}

impl Provider for DictionaryProvider {
    fn suggest(&self, input: &str) -> Vec<Candidate> {
        self.dictionary
            .get_words_with_prefix(input)
            .into_iter()
            .map(Candidate::new)
            .collect()
    }
}
