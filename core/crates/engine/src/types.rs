use crate::Ranker;

/// A struct that holds the context of the input.
pub struct InputContext {
    pub preceding_words: Vec<String>,
    pub sentence_start: bool,
}

impl Default for InputContext {
    fn default() -> Self {
        Self {
            preceding_words: Vec::new(),
            sentence_start: true,
        }
    }
}

impl InputContext {
    /// Adds a preceding word to the context.
    pub fn push_preceding_word(&mut self, word: String) {
        self.preceding_words.push(word);
        self.sentence_start = false;
    }

    /// Marks the context as starting a new sentence and clears its word history.
    pub fn start_sentence(&mut self) {
        self.preceding_words.clear();
        self.sentence_start = true;
    }
}

/// A struct to represent a candidate suggestion.
pub struct Candidate {
    pub word: String,
}

impl Candidate {
    /// Creates a new `Candidate` instance with the given word.
    pub fn new(word: String) -> Self {
        Self { word }
    }
}

#[cfg(test)]
mod tests {
    use super::InputContext;

    #[test]
    fn pushing_a_preceding_word_leaves_sentence_start() {
        let mut context = InputContext::default();
        context.push_preceding_word("hello".to_owned());

        assert!(!context.sentence_start);
    }

    #[test]
    fn starting_a_sentence_clears_the_history() {
        let mut context = InputContext::default();
        context.push_preceding_word("hello".to_owned());
        context.start_sentence();

        assert!(context.sentence_start);
        assert!(context.preceding_words.is_empty());
    }
}

/// A struct to hold the configuration for a ranker, including its weight.
pub struct ConfiguredRanker {
    pub ranker: Box<dyn Ranker>,
    pub weight: f64,
}

impl ConfiguredRanker {
    /// Creates a new `ConfiguredRanker` instance with the given ranker and weight.
    pub fn new(ranker: impl Ranker + 'static, weight: f64) -> Self {
        Self {
            ranker: Box::new(ranker),
            weight,
        }
    }
}
