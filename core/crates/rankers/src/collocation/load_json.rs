use anyhow::Context;
use serde::Deserialize;
use std::collections::HashMap;

use super::dictionary::{
    Collocation, CollocationDictionary, CollocationEntry, PartOfSpeech, Relation,
};

#[derive(Deserialize)]
struct RawDictionary {
    entries: HashMap<String, HashMap<PartOfSpeech, RawEntry>>,
}

#[derive(Deserialize)]
struct RawEntry {
    // freq: u64,
    #[serde(flatten)]
    relations: HashMap<Relation, Vec<(String, u64, f64)>>,
}

pub(super) fn from_json(json_data: &str) -> anyhow::Result<CollocationDictionary> {
    let raw: RawDictionary = serde_json::from_str(json_data)
        .with_context(|| "failed to parse collocation dictionary JSON".to_owned())?;

    let entries = raw
        .entries
        .into_iter()
        .map(|(lemma, parts_of_speech)| {
            let entries = parts_of_speech
                .into_iter()
                .map(|(_pos, raw_entry)| CollocationEntry {
                    // pos,
                    // freq: raw_entry.freq,
                    relations: raw_entry
                        .relations
                        .into_iter()
                        .map(|(relation, collocations)| {
                            (
                                relation,
                                collocations
                                    .into_iter()
                                    .map(|(lemma, _joint_count, log_dice)| Collocation {
                                        lemma,
                                        // joint_count,
                                        log_dice,
                                    })
                                    .collect(),
                            )
                        })
                        .collect(),
                })
                .collect();

            (lemma, entries)
        })
        .collect();

    Ok(CollocationDictionary { entries })
}
