use std::collections::HashMap;

use anyhow::{Context, bail};

pub(super) fn parse_frequencies(csv: &str) -> anyhow::Result<HashMap<String, u64>> {
    let mut lines = csv.lines();
    let header = lines
        .next()
        .with_context(|| "frequency CSV is empty".to_owned())?;
    let columns: Vec<_> = header.split(',').collect();
    let lemma_column = columns
        .iter()
        .position(|column| *column == "lemma")
        .with_context(|| "frequency CSV is missing the lemma column".to_owned())?;
    let count_column = columns
        .iter()
        .position(|column| *column == "count")
        .with_context(|| "frequency CSV is missing the count column".to_owned())?;

    let mut frequencies = HashMap::new();
    for (line_index, line) in lines.enumerate() {
        let line_number = line_index + 2;
        let fields: Vec<_> = line.split(',').collect();
        if fields.len() != columns.len() {
            bail!(
                "frequency CSV line {line_number} has {} columns; expected {}",
                fields.len(),
                columns.len()
            );
        }

        let lemma = fields[lemma_column].to_lowercase();
        let count = fields[count_column]
            .parse::<u64>()
            .with_context(|| format!("invalid count on frequency CSV line {line_number}"))?;
        let total = frequencies.entry(lemma).or_insert(0_u64);
        *total = total
            .checked_add(count)
            .with_context(|| format!("frequency total overflow on CSV line {line_number}"))?;
    }

    if frequencies.is_empty() {
        bail!("frequency CSV contains no word entries".to_owned());
    }

    Ok(frequencies)
}
