use std::collections::HashMap;

pub(super) struct Trie {
    /// Children of the trie node.
    children: HashMap<char, Trie>,
    /// If the node is the end of a word.
    eow: bool,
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
    pub fn from_word_list(word_list: String) -> Self {
        let mut root = Trie::default();

        for word in word_list.lines() {
            if !word.is_empty() {
                root.insert_word(word.trim());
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
}
