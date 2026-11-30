use reqwest::Client;
use serde::Serialize;
use serde_json::{json, Value};
use std::{env, error::Error, process, time::Duration};
use tokio::time;

#[derive(Debug, Serialize, PartialEq, Eq)]
struct BlockSummary {
    number: u64,
    hash: String,
    parent_hash: String,
    transaction_count: usize,
}

fn parse_quantity(value: &str) -> Option<u64> {
    u64::from_str_radix(value.strip_prefix("0x")?, 16).ok()
}

fn summarize_block(block: &Value) -> Option<BlockSummary> {
    let number = parse_quantity(block.get("number")?.as_str()?)?;
    let hash = block.get("hash")?.as_str()?.to_owned();
    let parent_hash = block.get("parentHash")?.as_str()?.to_owned();
    let transactions = block.get("transactions")?.as_array()?;

    Some(BlockSummary {
        number,
        hash,
        parent_hash,
        transaction_count: transactions.len(),
    })
}

async fn rpc_call(
    client: &Client,
    endpoint: &str,
    method: &str,
    params: Value,
) -> Result<Value, Box<dyn Error>> {
    let response = client
        .post(endpoint)
        .json(&json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}))
        .send()
        .await?;

    if !response.status().is_success() {
        return Err("RPC request failed".into());
    }

    let envelope: Value = response.json().await?;
    if envelope.get("error").is_some() {
        return Err("RPC returned an error".into());
    }
    envelope
        .get("result")
        .cloned()
        .ok_or_else(|| "RPC response did not contain a result".into())
}

async fn read_latest_block(
    client: &Client,
    endpoint: &str,
) -> Result<BlockSummary, Box<dyn Error>> {
    let quantity = rpc_call(client, endpoint, "eth_blockNumber", json!([])).await?;
    let number = parse_quantity(quantity.as_str().ok_or("Invalid block quantity")?)
        .ok_or("Invalid block quantity")?;
    let block_tag = format!("0x{number:x}");
    let block = rpc_call(
        client,
        endpoint,
        "eth_getBlockByNumber",
        json!([block_tag, false]),
    )
    .await?;
    summarize_block(&block).ok_or_else(|| "Invalid block response".into())
}

async fn run() -> Result<(), Box<dyn Error>> {
    let endpoint = env::var("RPC_URL").unwrap_or_else(|_| "http://localhost:8545".to_owned());
    let poll_seconds = env::var("POLL_SECONDS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|value| (1..=300).contains(value))
        .unwrap_or(6);
    let watch = env::args().any(|argument| argument == "--watch");
    let client = Client::builder().timeout(Duration::from_secs(8)).build()?;

    if !watch {
        let snapshot = read_latest_block(&client, &endpoint).await?;
        println!("{}", serde_json::to_string(&snapshot)?);
        return Ok(());
    }

    let mut last_number = None;
    let mut interval = time::interval(Duration::from_secs(poll_seconds));
    loop {
        interval.tick().await;
        let snapshot = read_latest_block(&client, &endpoint).await?;
        if last_number != Some(snapshot.number) {
            println!("{}", serde_json::to_string(&snapshot)?);
            last_number = Some(snapshot.number);
        }
    }
}

#[tokio::main]
async fn main() {
    if run().await.is_err() {
        eprintln!("Watcher stopped: request or response validation failed. Endpoint details are suppressed.");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_quantity, summarize_block};
    use serde_json::json;

    #[test]
    fn parses_hex_block_quantity() {
        assert_eq!(parse_quantity("0x2a"), Some(42));
        assert_eq!(parse_quantity("42"), None);
        assert_eq!(parse_quantity("0xzz"), None);
    }

    #[test]
    fn summarizes_block_without_decoding_transaction_payloads() {
        let block = json!({
            "number": "0x10",
            "hash": "0xblock-hash",
            "parentHash": "0xparent-hash",
            "transactions": ["0xone", "0xtwo"]
        });
        let summary = summarize_block(&block).expect("valid synthetic block");
        assert_eq!(summary.number, 16);
        assert_eq!(summary.transaction_count, 2);
    }

    #[test]
    fn rejects_incomplete_block_shape() {
        assert!(summarize_block(&json!({"number": "0x1"})).is_none());
    }
}
