use std::collections::HashMap;

pub(super) struct CollocationDictionary {
    pub entries: HashMap<String, Vec<CollocationEntry>>,
}

pub(super) struct CollocationEntry {
    pub pos: PartOfSpeech,
    pub freq: u64,
    pub relations: HashMap<Relation, Vec<Collocation>>,
}

pub struct Collocation {
    pub lemma: String,
    pub joint_count: u64,
    pub log_dice: f64,
}

#[derive(Hash, Eq, PartialEq, Clone, Copy)]
pub enum PartOfSpeech {
    Noun,
    Verb,
    Adjective,
    Adverb,
}

#[derive(Hash, Eq, PartialEq, Clone, Copy)]
pub enum Relation {
    Adj,
    Verb,
    NounBefore,
    NounAfter,
    PrepAfter,
    NounObject,
    Adv,
    Noun,
}
