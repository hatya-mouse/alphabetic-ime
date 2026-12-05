use crate::Ranker;

/// A struct that holds the context of the input.
pub struct InputContext {
    pub preceding_words: Vec<String>,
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
