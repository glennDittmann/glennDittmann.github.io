mod config;
mod mcp;
use config::Config;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const CLIENT_TIMEOUT: u64 = 120;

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

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

impl ChatResponse {
    fn answer(&self) -> Result<&str, &'static str> {
        let choice = self
            .choices
            .first()
            .ok_or("Ollama response returned no choices.")?;

        let answer = choice
            .message
            .content
            .as_deref()
            .filter(|text| !text.trim().is_empty())
            .ok_or("Ollama choice message contains no content")?;

        Ok(answer)
    }
}

#[derive(Deserialize)]
struct ChatChoice {
    message: AssistantMessage,
}

#[derive(Deserialize)]
struct AssistantMessage {
    content: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Running chat-api...");

    if std::env::args().any(|arg| arg == "--mcp-check") {
        let server_path = std::env::current_exe()?.with_file_name("mcp-server");

        let about = mcp::read_profile_context(&server_path).await?;
        println!("{about}");

        return Ok(());
    }

    let config = Config::from_env()?;
    config.validate()?;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(CLIENT_TIMEOUT))
        .build()?;

    let request_body = ChatRequest {
        model: config.model.clone(),
        messages: vec![ChatMessage {
            role: "user".to_string(),
            content: String::from("Say hello in one short sentence"),
        }],
        stream: false,
    };

    let mut request = client.post(config.get_chat_route()).json(&request_body);
    if let Some(key) = &config.api_key {
        request = request.bearer_auth(key);
    }
    let response = request.send().await.map_err(describe_request_error)?;

    let status = response.status();
    if !status.is_success() {
        let error_body = response.text().await.map_err(describe_request_error)?;
        return Err(format!("LLM request failed ({status}): {error_body}").into());
    }

    let chat_response = response
        .json::<ChatResponse>()
        .await
        .map_err(describe_request_error)?;

    let answer = chat_response.answer()?;

    println!("{answer}");

    Ok(())
}

fn describe_request_error(error: reqwest::Error) -> String {
    if error.is_timeout() {
        "LLM request timed out".to_string()
    } else if error.is_connect() {
        "Could not connect to the LLM provider. Check LLM_BASE_URL and whether it is running."
            .to_string()
    } else {
        format!("LLM request failed: {error}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_answer_from_json() {
        let chat_response: ChatResponse =
            serde_json::from_str(r#"{"choices":[{"message":{"content":"Hello!"}}]}"#).unwrap();

        assert_eq!(chat_response.answer(), Ok("Hello!"))
    }

    #[test]
    fn empty_content_yields_error() {
        // content := Empty string
        let chat_response: ChatResponse =
            serde_json::from_str(r#"{"choices":[{"message":{"content":""}}]}"#).unwrap();

        assert!(chat_response.answer().is_err());

        // content := whitespace only string
        let chat_response: ChatResponse =
            serde_json::from_str(r#"{"choices":[{"message":{"content":"  "}}]}"#).unwrap();

        assert!(chat_response.answer().is_err());

        // content := Null
        let chat_response: ChatResponse =
            serde_json::from_str(r#"{"choices":[{"message":{"content":null}}]}"#).unwrap();

        assert!(chat_response.answer().is_err());

        // missing content field
        let chat_response: ChatResponse =
            serde_json::from_str(r#"{"choices":[{"message":{}}]}"#).unwrap();

        assert!(chat_response.answer().is_err());
    }

    #[test]
    fn empty_choices_yield_error() {
        let chat_response: ChatResponse = serde_json::from_str(r#"{"choices":[]}"#).unwrap();

        assert!(chat_response.answer().is_err());
    }
}
