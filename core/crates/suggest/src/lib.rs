mod ffi;

pub use engine::InputContext;

use engine::{ConfiguredRanker, Engine, Provider};
use providers::DictionaryProvider;
use rankers::{CollocationRanker, FrequencyRanker, PrefixRanker};

const WORD_LIST_US: &'static str = include_str!("../../../../data/generated/en_US.txt");
const WORD_LIST_SUPPLEMENTARY: &'static str =
    include_str!("../../../../data/generated/words_alpha.txt");
const OANC_WORD_FREQUENCIES: &str =
    include_str!("../../../../data/generated/oanc_wordfreq_written.csv");
const OANC_WORD_COLLOCATIONS: &str =
    include_str!("../../../../data/generated/oanc_collocations.json");

/// Suggester is a struct that provides suggestions based on a given word list.
pub struct Suggester {
    engine: Engine,
}

impl Suggester {
    /// Creates a new Suggester instance with the provided word list.
    pub fn new() -> anyhow::Result<Self> {
        let providers: Vec<Box<dyn Provider>> = vec![Box::new(DictionaryProvider::new(&[
            WORD_LIST_US,
            WORD_LIST_SUPPLEMENTARY,
        ])?)];

        let rankers: Vec<ConfiguredRanker> = vec![
            ConfiguredRanker::new(FrequencyRanker::new(OANC_WORD_FREQUENCIES)?, 2.0),
            ConfiguredRanker::new(CollocationRanker::new(OANC_WORD_COLLOCATIONS)?, 1.0),
            ConfiguredRanker::new(PrefixRanker, 0.5),
        ];

        Ok(Self {
            engine: Engine::new(providers, rankers),
        })
    }

    /// Suggests words based on the input string.
    pub fn suggest(&self, ctx: &InputContext, input: &str) -> Vec<String> {
        self.engine.suggest(ctx, input)
    }

    /// Suggests words based on the input string, returning a vector of tuples containing the suggested word and its score.
    pub fn suggest_with_scores(&self, ctx: &InputContext, input: &str) -> Vec<(String, f64)> {
        self.engine.suggest_with_scores(ctx, input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corpus_frequency_breaks_ties_between_prefix_completions() {
        let provider = DictionaryProvider::new(&["offic\noffice\noffing\noffish"]).unwrap();
        let frequency_ranker =
            FrequencyRanker::new("lemma,count\nthe,100000\noffice,1336\noffing,5").unwrap();
        let engine = Engine::new(
            vec![Box::new(provider)],
            vec![
                ConfiguredRanker::new(frequency_ranker, 2.0),
                ConfiguredRanker::new(PrefixRanker, 0.5),
            ],
        );

        assert_eq!(
            engine.suggest(&InputContext::default(), "offi")[0],
            "office"
        );
    }
}
