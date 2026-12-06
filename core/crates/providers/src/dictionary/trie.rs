use std::collections::HashMap;

/// A simple trie implementation for dictionary word lookups.
pub(super) struct Trie {
    /// Children of the trie node.
    pub(super) children: HashMap<char, Trie>,
    /// If the node is the end of a word.
    pub(super) eow: bool,
}

impl Default for Trie {
    fn default() -> Self {
        Self {
            children: HashMap::new(),
            eow: false,
        }
    }
}

impl Trie {
    /// Creates a new trie from a word list.
    pub fn from_word_lists(word_lists: &[&str]) -> Self {
        let mut root = Trie::default();

        for word_list in word_lists {
            for word in word_list.lines() {
                let trimmed = word.trim();
                if !trimmed.is_empty() {
                    root.insert_word(trimmed);
                }
            }
        }

        root
    }

    /// Adds a word to the trie.
    pub fn insert_word(&mut self, word: &str) {
        let mut current_node = self;
        for c in word.chars() {
            current_node = current_node.children.entry(c).or_insert_with(Trie::default);
        }

        current_node.eow = true;
    }

    /// Returns a list of words in the trie that start with the given prefix.
    pub fn get_words_with_prefix(&self, prefix: &str) -> Vec<String> {
        let mut current_node = self;

        for c in prefix.chars() {
            match current_node.children.get(&c) {
                Some(node) => current_node = node,
                None => return Vec::new(),
            }
        }

        let mut words = Vec::new();
        let mut current_prefix = prefix.to_string();
        current_node.collect_words(&mut current_prefix, &mut words);
        words
    }

    /// Collects all words in the trie starting from the given node.
    fn collect_words(&self, prefix: &mut String, words: &mut Vec<String>) {
        if self.eow {
            words.push(prefix.clone());
        }

        for (c, child_node) in &self.children {
            prefix.push(*c);
            Self::collect_words(child_node, prefix, words);
            prefix.pop();
        }
    }
}
