use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub(super) struct CollocationDictionary {
    pub entries: HashMap<String, Vec<CollocationEntry>>,
}

impl CollocationDictionary {
    pub(super) fn from_json(json_data: &str) -> anyhow::Result<Self> {
        super::load_json::from_json(json_data)
    }

    pub(super) fn get_entry(&self, lemma: &str) -> Option<&Vec<CollocationEntry>> {
        self.entries.get(lemma)
    }
}

#[derive(Deserialize)]
pub(super) struct CollocationEntry {
    // pub pos: PartOfSpeech,
    // pub freq: u64,
    pub relations: HashMap<Relation, Vec<Collocation>>,
}

#[derive(Deserialize)]
pub(super) struct Collocation {
    pub lemma: String,
    // pub joint_count: u64,
    pub log_dice: f64,
}

impl Collocation {
    /// Calculates a normalized score for the collocation based on its logDice value.
    pub(super) fn normalized_score(&self) -> f64 {
        1.0 / (1.0 + (-(self.log_dice - 6.34) / 2.4974).exp())
    }
}

#[derive(Hash, Eq, PartialEq, Clone, Copy, Deserialize)]
pub(super) enum PartOfSpeech {
    #[serde(rename = "NOUN")]
    Noun,
    #[serde(rename = "VERB")]
    Verb,
    #[serde(rename = "ADJ")]
    Adjective,
    #[serde(rename = "ADV")]
    Adverb,
}

#[derive(Hash, Eq, PartialEq, Clone, Copy, Deserialize)]
pub(super) enum Relation {
    #[serde(rename = "adj")]
    Adj,
    #[serde(rename = "verb")]
    Verb,
    #[serde(rename = "noun_before")]
    NounBefore,
    #[serde(rename = "noun_after")]
    NounAfter,
    #[serde(rename = "prep_after")]
    PrepAfter,
    #[serde(rename = "noun_object")]
    NounObject,
    #[serde(rename = "adv")]
    Adv,
    #[serde(rename = "noun")]
    Noun,
}
