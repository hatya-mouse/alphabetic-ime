mod trie;

use crate::dictionary::trie::Trie;
use engine::{Candidate, Provider};
use std::path::Path;

/// Provides suggestions based on a word list.
pub struct DictionaryProvider {
    dictionary: Trie,
}

impl DictionaryProvider {
    fn new(word_list: String) -> anyhow::Result<Self> {
        Ok(Self {
            dictionary: Trie::from_word_list(word_list),
        })
    }

    fn from_trie(dictionary: Trie) -> Self {
        Self { dictionary }
    }
}

impl Provider for DictionaryProvider {
    fn suggest(&self, input: &str) -> Vec<Candidate> {}
}
