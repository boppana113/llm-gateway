use crate::sse::Usage;
use serde::Deserialize;
use std::{collections::HashMap, vec};

#[derive(Debug, Deserialize)]
pub struct ModelPrice {
    input_mtok: f64,
    output_mtok: f64,
}

#[derive(Debug, Deserialize)]
pub struct UsageRecord {
    project: String,
    model: String,
    day: String,
    usage: Usage,
}

#[derive(Debug, thiserror::Error)]
pub enum PriceError {
    #[error("can't read prices file")]
    Read(#[from] std::io::Error),
    #[error("invalid prices json")]
    Parse(#[from] serde_json::Error),
}

pub fn load_prices(path: &str) -> Result<HashMap<String, ModelPrice>, PriceError> {
    let s = std::fs::read_to_string(path)?;
    let map = serde_json::from_str(&s)?;
    Ok(map)
}
pub fn cost(prices: &HashMap<String, ModelPrice>, model: &str, usage: &Usage) -> Option<f64> {
    let price = prices.get(model)?;
    let result = (price.input_mtok * f64::from(usage.input_tokens.unwrap_or(0))
        + price.output_mtok * f64::from(usage.output_tokens))
        / 1_000_000.0;
    Some(result)
}

pub fn read_log(text: &str) -> Result<Vec<UsageRecord>, serde_json::Error> {
    text.lines().map(|s| serde_json::from_str(s)).collect()
}

pub fn daily_totals(
    records: &[UsageRecord],
    prices: &HashMap<String, ModelPrice>,
) -> HashMap<(String, String), f64> {
    // The key is (project, day). Use the entry API, as in Part 1.
    let mut daily_usage: HashMap<(String, String), f64> = HashMap::new();
    for record in records {
        let cost = cost(prices, &record.model, &record.usage).unwrap_or(0.0);

        *daily_usage
            .entry((record.project.clone(), record.day.clone()))
            .or_insert(0.0) += cost;
    }
    daily_usage
}

// Same as daily_totals, written as a fold. Keep whichever reads better.
pub fn daily_totals_fold(
    records: &[UsageRecord],
    prices: &HashMap<String, ModelPrice>,
) -> HashMap<(String, String), f64> {
    records.iter().fold(HashMap::new(), |mut acc, record| {
        let cost = cost(prices, &record.model, &record.usage).unwrap_or(0.0);
        *acc.entry((record.project.clone(), record.day.clone()))
            .or_insert(0.0) += cost;
        acc
    })
}

pub fn totals_by<F>(
    records: &[UsageRecord],
    prices: &HashMap<String, ModelPrice>,
    key: F,
) -> HashMap<String, f64>
where
    F: Fn(&UsageRecord) -> String,
{
    let mut totals: HashMap<String, f64> = HashMap::new();
    for record in records {
        let k = key(record);
        let cost = cost(prices, &record.model, &record.usage).unwrap_or(0.0);

        *totals.entry(k).or_insert(0.0) += cost;
    }
    totals
}

#[cfg(test)]
mod tests {

    use std::fs::read;

    use super::*;

    #[test]
    fn known_model_cost() {
        /* build a small HashMap by hand, assert the exact cost */
        let usage: Usage = Usage {
            input_tokens: Some(1_000_000),
            output_tokens: 1_000_000,
        };
        let model = "claude-sonnet-4.5";
        let prices = load_prices("tests/fixtures/prices.json").unwrap();
        assert_eq!(cost(&prices, model, &usage), Some(6.0));
    }

    #[test]
    fn unknown_model_is_none() {
        /* ... */
        let usage: Usage = Usage {
            input_tokens: Some(1),
            output_tokens: 1,
        };
        let model = "fake-model-9.9";
        let prices = load_prices("tests/fixtures/prices.json").unwrap();
        assert_eq!(cost(&prices, model, &usage), None);
    }

    #[test]
    fn load_usage_log() {
        let text = std::fs::read_to_string("tests/fixtures/usage_log.jsonl").unwrap();
        let result = read_log(&text).unwrap();
        assert_eq!(result.len(), 4);
    }

    #[test]
    fn load_usage_log_bad() {
        let text = std::fs::read_to_string("tests/fixtures/usage_log_bad.jsonl").unwrap();
        assert!(read_log(&text).is_err());
    }

    #[test]
    fn load_usage_log_sonnet() {
        let text = std::fs::read_to_string("tests/fixtures/usage_log.jsonl").unwrap();
        let records = read_log(&text).unwrap();
        let prices = load_prices("tests/fixtures/prices.json").unwrap();

        let totals = daily_totals(&records, &prices);
        let key = |project: &str, day: &str| (project.to_string(), day.to_string());

        assert_eq!(totals.len(), 3);
        assert_eq!(totals.get(&key("selfstudy", "2026-12-05")), Some(&5.0));
        assert_eq!(totals.get(&key("gateway", "2026-12-05")), Some(&2.0));
        assert_eq!(totals.get(&key("selfstudy", "2026-12-06")), Some(&2.0));
    }

    #[test]
    fn fold_matches_loop() {
        let text = std::fs::read_to_string("tests/fixtures/usage_log.jsonl").unwrap();
        let records = read_log(&text).unwrap();
        let prices = load_prices("tests/fixtures/prices.json").unwrap();

        assert_eq!(
            daily_totals_fold(&records, &prices),
            daily_totals(&records, &prices)
        );
    }

    #[test]
    fn totals_by_model_and_project() {
        let text = std::fs::read_to_string("tests/fixtures/usage_log.jsonl").unwrap();
        let records = read_log(&text).unwrap();
        let prices = load_prices("tests/fixtures/prices.json").unwrap();

        let by_model = totals_by(&records, &prices, |r| r.model.clone());
        assert_eq!(by_model.len(), 2);
        assert_eq!(by_model.get("claude-sonnet-4.5"), Some(&6.0));
        assert_eq!(by_model.get("claude-opus-4.5"), Some(&3.0));

        let by_project = totals_by(&records, &prices, |r| r.project.clone());
        assert_eq!(by_project.len(), 2);
        assert_eq!(by_project.get("selfstudy"), Some(&7.0));
        assert_eq!(by_project.get("gateway"), Some(&2.0));
    }
}
