use engine::{ConfiguredRanker, Engine, Provider};
use providers::DictionaryProvider;
use rankers::EmptyRanker;

const WORD_LIST: &'static str = include_str!("../../../../data/generated/en_US.txt");

/// Suggester is a struct that provides suggestions based on a given word list.
pub struct Suggester {
    engine: Engine,
}

impl Suggester {
    /// Creates a new Suggester instance with the provided word list.
    pub fn new() -> anyhow::Result<Self> {
        let providers: Vec<Box<dyn Provider>> = vec![Box::new(DictionaryProvider::new(WORD_LIST)?)];

        let rankers: Vec<ConfiguredRanker> =
            vec![ConfiguredRanker::new(EmptyRanker::default(), 1.0)];

        Ok(Self {
            engine: Engine::new(providers, rankers),
        })
    }

    /// Suggests words based on the input string.
    pub fn suggest(&self, input: &str) -> Vec<String> {
        self.engine.suggest(input)
    }
}
