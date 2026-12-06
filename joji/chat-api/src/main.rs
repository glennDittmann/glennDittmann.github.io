use serde::Serialize;
use std::time::Duration;

const CLIENT_TIMEOUT: u64 = 120;
const OLLAMA_QUESTIONS_ENDPOINT: &str = "http://localhost:11434/v1/chat/completions";

#[derive(Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Running chat-api...");

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(CLIENT_TIMEOUT))
        .build()?;

    let request_body = ChatRequest {
        model: String::from("qwen3:4b"),
        messages: vec![ChatMessage {
            role: "user".to_string(),
            content: String::from("Say hello in one short sentence"),
        }],
        stream: false,
    };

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
