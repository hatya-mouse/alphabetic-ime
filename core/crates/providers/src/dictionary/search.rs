use super::trie::Trie;
use std::collections::HashMap;

const MAX_FUZZY_SUBTREE_WORDS: usize = 256;

impl Trie {
    /// Returns words whose prefixes are within the given Levenshtein distance.
    ///
    /// Queries shorter than three characters only match exact prefixes. At most
    /// `MAX_FUZZY_SUBTREE_WORDS` words are collected from any matching subtree.
    pub fn get_words_with_fuzzy_prefix(
        &self,
        prefix: &str,
        max_dist: usize,
        limit: usize,
    ) -> Vec<String> {
        if limit == 0 {
            return Vec::new();
        }

        let query: Vec<char> = prefix.chars().collect();
        let max_dist = if query.len() < 3 { 0 } else { max_dist };
        let mut candidates = HashMap::new();

        if let Some(node) = self.node_with_prefix(prefix) {
            let mut word = prefix.to_owned();
            node.collect_words_limited(&mut word, 0, MAX_FUZZY_SUBTREE_WORDS, &mut candidates);
        }

        if max_dist > 0 {
            let mut rows = vec![(0..=query.len()).collect::<Vec<_>>()];
            let mut word = String::new();
            self.collect_fuzzy_words(&query, max_dist, 0, &mut rows, &mut word, &mut candidates);
        }

        let mut candidates: Vec<_> = candidates
            .into_iter()
            .map(|(word, (distance, length))| (distance, length, word))
            .collect();
        candidates.sort_unstable();
        candidates
            .into_iter()
            .take(limit)
            .map(|(_, _, word)| word)
            .collect()
    }

    fn node_with_prefix(&self, prefix: &str) -> Option<&Trie> {
        let mut current_node = self;
        for c in prefix.chars() {
            current_node = current_node.children.get(&c)?;
        }
        Some(current_node)
    }

    fn collect_words_limited(
        &self,
        word: &mut String,
        distance: usize,
        limit: usize,
        candidates: &mut HashMap<String, (usize, usize)>,
    ) -> usize {
        let mut collected = 0;
        if self.eow {
            let length = word.chars().count();
            candidates
                .entry(word.clone())
                .and_modify(|candidate| candidate.0 = candidate.0.min(distance))
                .or_insert((distance, length));
            collected += 1;
        }

        if collected == limit {
            return collected;
        }

        let mut children: Vec<_> = self.children.iter().collect();
        children.sort_unstable_by_key(|(character, _)| **character);
        for (character, child) in children {
            word.push(*character);
            collected += child.collect_words_limited(word, distance, limit - collected, candidates);
            word.pop();

            if collected == limit {
                break;
            }
        }

        collected
    }

    fn add_candidate(
        word: &str,
        distance: usize,
        candidates: &mut HashMap<String, (usize, usize)>,
    ) {
        let length = word.chars().count();
        candidates
            .entry(word.to_owned())
            .and_modify(|candidate| candidate.0 = candidate.0.min(distance))
            .or_insert((distance, length));
    }

    fn collect_fuzzy_words(
        &self,
        query: &[char],
        max_dist: usize,
        depth: usize,
        rows: &mut Vec<Vec<usize>>,
        word: &mut String,
        candidates: &mut HashMap<String, (usize, usize)>,
    ) {
        let mut children: Vec<_> = self.children.iter().collect();
        children.sort_unstable_by_key(|(character, _)| **character);

        for (character, child) in children {
            let next_depth = depth + 1;
            if rows.len() <= next_depth {
                rows.push(vec![0; query.len() + 1]);
            }

            let (previous_rows, current_rows) = rows.split_at_mut(next_depth);
            let previous_row = &previous_rows[depth];
            let current_row = &mut current_rows[0];
            current_row[0] = next_depth;

            let mut row_min = current_row[0];
            for (index, query_character) in query.iter().enumerate() {
                current_row[index + 1] = (previous_row[index + 1] + 1)
                    .min(current_row[index] + 1)
                    .min(previous_row[index] + usize::from(*query_character != *character));
                row_min = row_min.min(current_row[index + 1]);
            }

            word.push(*character);
            let distance = current_row[query.len()];
            if next_depth < query.len() && child.eow && distance <= max_dist {
                Self::add_candidate(word, distance, candidates);
            }

            if next_depth >= query.len() && distance <= max_dist {
                child.collect_words_limited(word, distance, MAX_FUZZY_SUBTREE_WORDS, candidates);
            } else if row_min <= max_dist {
                child.collect_fuzzy_words(query, max_dist, next_depth, rows, word, candidates);
            }
            word.pop();
        }
    }
}
