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
}
