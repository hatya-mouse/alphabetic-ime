use anyhow::Context;
use engine::InputContext;

use crate::ngram::{BOS, DISCOUNT, FORMAT_VERSION, ModelReader, NGRAM_MAGIC, UNKNOWN};
use std::collections::HashMap;

pub(super) struct NGramModel {
    word_ids: HashMap<String, u32>,
    continuation_counts: Vec<u32>,
    bigrams: Vec<BigramEntry>,
    bigram_contexts: Vec<BigramContext>,
    trigrams: Vec<TrigramEntry>,
    trigram_contexts: Vec<TrigramContext>,
    unknown_id: u32,
    bos_id: u32,
}

#[derive(Clone, Copy)]
pub(super) struct BigramEntry {
    history: u32,
    word: u32,
    count: u32,
}

#[derive(Clone, Copy)]
pub(super) struct BigramContext {
    history: u32,
    total: u64,
    distinct_followers: u32,
}

#[derive(Clone, Copy)]
pub(super) struct TrigramEntry {
    history1: u32,
    history2: u32,
    word: u32,
    count: u32,
}

#[derive(Clone, Copy)]
pub(super) struct TrigramContext {
    history1: u32,
    history2: u32,
    total: u64,
    distinct_followers: u32,
}

impl NGramModel {
    pub(super) fn from_bytes(data: &[u8]) -> anyhow::Result<Self> {
        let mut reader = ModelReader::new(data);
        anyhow::ensure!(
            reader.read_exact(4)? == NGRAM_MAGIC,
            "invalid n-gram model magic"
        );
        anyhow::ensure!(
            reader.read_u16()? == FORMAT_VERSION,
            "unsupported n-gram model version"
        );

        let vocabulary_count = reader.read_u32()? as usize;
        let bigram_count = reader.read_u32()? as usize;
        let trigram_count = reader.read_u32()? as usize;
        anyhow::ensure!(
            vocabulary_count >= 3,
            "n-gram model vocabulary is too small"
        );
        let minimum_payload_size = vocabulary_count
            .checked_mul(6)
            .and_then(|size| size.checked_add(bigram_count.checked_mul(12)?))
            .and_then(|size| size.checked_add(trigram_count.checked_mul(16)?))
            .context("n-gram model record counts overflow")?;
        anyhow::ensure!(
            reader.remaining() >= minimum_payload_size,
            "n-gram model is truncated"
        );

        let mut word_ids = HashMap::new();
        word_ids
            .try_reserve(vocabulary_count)
            .context("unable to allocate n-gram vocabulary")?;
        for id in 0..vocabulary_count {
            let length = reader.read_u16()? as usize;
            let word = std::str::from_utf8(reader.read_exact(length)?)
                .context("n-gram model contains an invalid UTF-8 word")?
                .to_owned();
            anyhow::ensure!(
                word_ids.insert(word, id as u32).is_none(),
                "n-gram model contains duplicate vocabulary entries"
            );
        }

        let unknown_id = *word_ids
            .get(UNKNOWN)
            .context("n-gram model is missing the <unk> token")?;
        let bos_id = *word_ids
            .get(BOS)
            .context("n-gram model is missing the <s> token")?;

        let mut continuation_counts = Vec::new();
        continuation_counts
            .try_reserve_exact(vocabulary_count)
            .context("unable to allocate n-gram continuation counts")?;
        for _ in 0..vocabulary_count {
            continuation_counts.push(reader.read_u32()?);
        }
        anyhow::ensure!(
            continuation_counts[unknown_id as usize] > 0,
            "n-gram model has no continuation count for <unk>"
        );

        let mut bigrams = Vec::new();
        bigrams
            .try_reserve_exact(bigram_count)
            .context("unable to allocate n-gram bigram records")?;
        for _ in 0..bigram_count {
            let entry = BigramEntry {
                history: reader.read_u32()?,
                word: reader.read_u32()?,
                count: reader.read_u32()?,
            };
            anyhow::ensure!(
                (entry.history as usize) < vocabulary_count
                    && (entry.word as usize) < vocabulary_count
                    && entry.count > 0,
                "n-gram model contains an invalid bigram record"
            );
            if let Some(previous) = bigrams.last() {
                let previous: &BigramEntry = previous;
                anyhow::ensure!(
                    (previous.history, previous.word) < (entry.history, entry.word),
                    "n-gram bigram records are not strictly ordered"
                );
            }
            bigrams.push(entry);
        }
        anyhow::ensure!(!bigrams.is_empty(), "n-gram model contains no bigrams");

        let mut trigrams = Vec::new();
        trigrams
            .try_reserve_exact(trigram_count)
            .context("unable to allocate n-gram trigram records")?;
        for _ in 0..trigram_count {
            let entry = TrigramEntry {
                history1: reader.read_u32()?,
                history2: reader.read_u32()?,
                word: reader.read_u32()?,
                count: reader.read_u32()?,
            };
            anyhow::ensure!(
                (entry.history1 as usize) < vocabulary_count
                    && (entry.history2 as usize) < vocabulary_count
                    && (entry.word as usize) < vocabulary_count
                    && entry.count > 0,
                "n-gram model contains an invalid trigram record"
            );
            if let Some(previous) = trigrams.last() {
                let previous: &TrigramEntry = previous;
                anyhow::ensure!(
                    (previous.history1, previous.history2, previous.word)
                        < (entry.history1, entry.history2, entry.word),
                    "n-gram trigram records are not strictly ordered"
                );
            }
            trigrams.push(entry);
        }
        anyhow::ensure!(
            reader.is_empty(),
            "n-gram model contains unexpected trailing data"
        );

        let observed_continuation_counts =
            continuation_counts_from_bigrams(&bigrams, vocabulary_count)?;
        anyhow::ensure!(
            observed_continuation_counts == continuation_counts,
            "n-gram model continuation counts do not match its bigrams"
        );

        Ok(Self {
            word_ids,
            continuation_counts,
            bigram_contexts: build_bigram_contexts(&bigrams)?,
            bigrams,
            trigram_contexts: build_trigram_contexts(&trigrams)?,
            trigrams,
            unknown_id,
            bos_id,
        })
    }

    pub(super) fn log_probability(&self, ctx: &InputContext, candidate: &str) -> Option<f64> {
        let word_id = *self.word_ids.get(&candidate.to_lowercase())?;
        if self.continuation_counts[word_id as usize] == 0 {
            return None;
        }
        let (history1, history2) = if ctx.sentence_start {
            (self.bos_id, self.bos_id)
        } else {
            let mut preceding = ctx.preceding_words.iter().rev();
            let history2 = preceding
                .next()
                .map(|word| self.word_id(word))
                .unwrap_or(self.bos_id);
            let history1 = preceding
                .next()
                .map(|word| self.word_id(word))
                .unwrap_or(self.bos_id);
            (history1, history2)
        };

        Some(self.trigram_probability(history1, history2, word_id).ln())
    }

    fn word_id(&self, word: &str) -> u32 {
        let word_id = self
            .word_ids
            .get(&word.to_lowercase())
            .copied()
            .unwrap_or(self.unknown_id);
        if self.continuation_counts[word_id as usize] == 0 {
            self.unknown_id
        } else {
            word_id
        }
    }

    fn continuation_probability(&self, word: u32) -> f64 {
        self.continuation_counts[word as usize] as f64 / self.bigrams.len() as f64
    }

    fn bigram_probability(&self, history: u32, word: u32) -> f64 {
        let lower_order_probability = self.continuation_probability(word);
        let Some(context) = self.find_bigram_context(history) else {
            return lower_order_probability;
        };

        let count = self.find_bigram_count(history, word) as f64;
        let total = context.total as f64;
        ((count - DISCOUNT).max(0.0) / total)
            + (DISCOUNT * context.distinct_followers as f64 / total) * lower_order_probability
    }

    fn trigram_probability(&self, history1: u32, history2: u32, word: u32) -> f64 {
        let lower_order_probability = self.bigram_probability(history2, word);
        let Some(context) = self.find_trigram_context(history1, history2) else {
            return lower_order_probability;
        };

        let count = self.find_trigram_count(history1, history2, word) as f64;
        let total = context.total as f64;
        ((count - DISCOUNT).max(0.0) / total)
            + (DISCOUNT * context.distinct_followers as f64 / total) * lower_order_probability
    }

    fn find_bigram_count(&self, history: u32, word: u32) -> u32 {
        self.bigrams
            .binary_search_by_key(&(history, word), |entry| (entry.history, entry.word))
            .map(|index| self.bigrams[index].count)
            .unwrap_or(0)
    }

    fn find_bigram_context(&self, history: u32) -> Option<&BigramContext> {
        self.bigram_contexts
            .binary_search_by_key(&history, |context| context.history)
            .ok()
            .map(|index| &self.bigram_contexts[index])
    }

    fn find_trigram_count(&self, history1: u32, history2: u32, word: u32) -> u32 {
        self.trigrams
            .binary_search_by_key(&(history1, history2, word), |entry| {
                (entry.history1, entry.history2, entry.word)
            })
            .map(|index| self.trigrams[index].count)
            .unwrap_or(0)
    }

    fn find_trigram_context(&self, history1: u32, history2: u32) -> Option<&TrigramContext> {
        self.trigram_contexts
            .binary_search_by_key(&(history1, history2), |context| {
                (context.history1, context.history2)
            })
            .ok()
            .map(|index| &self.trigram_contexts[index])
    }
}

fn continuation_counts_from_bigrams(
    bigrams: &[BigramEntry],
    vocabulary_count: usize,
) -> anyhow::Result<Vec<u32>> {
    let mut counts = vec![0_u32; vocabulary_count];
    for entry in bigrams {
        counts[entry.word as usize] = counts[entry.word as usize]
            .checked_add(1)
            .context("n-gram continuation count overflow")?;
    }
    Ok(counts)
}

fn build_bigram_contexts(bigrams: &[BigramEntry]) -> anyhow::Result<Vec<BigramContext>> {
    let mut contexts = Vec::new();
    let mut current_history = None;
    let mut total = 0_u64;
    let mut distinct_followers = 0_u32;

    for entry in bigrams {
        if current_history.is_some_and(|history| history != entry.history) {
            contexts.push(BigramContext {
                history: current_history.unwrap(),
                total,
                distinct_followers,
            });
            total = 0;
            distinct_followers = 0;
        }
        current_history = Some(entry.history);
        total = total
            .checked_add(entry.count as u64)
            .context("n-gram bigram context count overflow")?;
        distinct_followers = distinct_followers
            .checked_add(1)
            .context("n-gram bigram follower count overflow")?;
    }

    if let Some(history) = current_history {
        contexts.push(BigramContext {
            history,
            total,
            distinct_followers,
        });
    }
    Ok(contexts)
}

fn build_trigram_contexts(trigrams: &[TrigramEntry]) -> anyhow::Result<Vec<TrigramContext>> {
    let mut contexts = Vec::new();
    let mut current_history = None;
    let mut total = 0_u64;
    let mut distinct_followers = 0_u32;

    for entry in trigrams {
        let history = (entry.history1, entry.history2);
        if current_history.is_some_and(|previous| previous != history) {
            let (history1, history2) = current_history.unwrap();
            contexts.push(TrigramContext {
                history1,
                history2,
                total,
                distinct_followers,
            });
            total = 0;
            distinct_followers = 0;
        }
        current_history = Some(history);
        total = total
            .checked_add(entry.count as u64)
            .context("n-gram trigram context count overflow")?;
        distinct_followers = distinct_followers
            .checked_add(1)
            .context("n-gram trigram follower count overflow")?;
    }

    if let Some((history1, history2)) = current_history {
        contexts.push(TrigramContext {
            history1,
            history2,
            total,
            distinct_followers,
        });
    }
    Ok(contexts)
}
