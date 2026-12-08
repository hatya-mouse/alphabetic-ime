mod ffi;

pub use engine::InputContext;

use engine::{ConfiguredRanker, Engine, Provider};
use providers::DictionaryProvider;
use rankers::{CollocationRanker, FrequencyRanker, NGramRanker, PrefixRanker};

const WORD_LIST_US: &'static str = include_str!("../../../../data/generated/en_US.txt");
const WORD_LIST_SUPPLEMENTARY: &'static str =
    include_str!("../../../../data/generated/words_alpha.txt");
const OANC_WORD_FREQUENCIES: &str =
    include_str!("../../../../data/generated/oanc_wordfreq_written.csv");
const OANC_WORD_COLLOCATIONS: &str =
    include_str!("../../../../data/generated/oanc_collocations.json");
const OANC_NGRAMS: &[u8] = include_bytes!("../../../../data/generated/oanc_ngrams.bin");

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
            ConfiguredRanker::new(NGramRanker::new(OANC_NGRAMS)?, 1.0),
            ConfiguredRanker::new(PrefixRanker, 0.1),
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
    use rankers::PrefixRanker;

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

    #[test]
    fn common_words_are_not_diluted_by_ranker_averaging() {
        let suggester = Suggester::new().unwrap();
        let bec = suggester.suggest_with_scores(&InputContext::default(), "bec");
        assert_eq!(bec[0].0, "because", "{bec:?}");

        let experien = suggester.suggest_with_scores(&InputContext::default(), "experien");
        assert_eq!(experien[0].0, "experience", "{experien:?}");

        let mut context = InputContext::default();
        context.push_preceding_word("I".to_owned());
        context.push_preceding_word("have".to_owned());
        let experien = suggester.suggest_with_scores(&context, "experien");
        assert_eq!(experien[0].0, "experience", "{experien:?}");
    }
}
