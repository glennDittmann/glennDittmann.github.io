use serde_json::json;
use std::time::Duration;

const CLIENT_TIMEOUT: u64 = 120;
const OLLAMA_QUESTIONS_ENDPOINT: &str = "http://localhost:11434/v1/chat/completions";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Running chat-api...");

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(CLIENT_TIMEOUT))
        .build()?;

    let request_body = json!({
      "model": "qwen3:4b",
      "messages": [
        {
          "role": "user",
          "content": "Say hello in one short sentence"
        }
      ],
      "stream": false
    });

    let respone = client
        .post(OLLAMA_QUESTIONS_ENDPOINT)
        .json(&request_body)
        .send()
        .await?
        .error_for_status()?;

    let response_body = respone.text().await?;

    println!("{response_body}");

    Ok(())
}
