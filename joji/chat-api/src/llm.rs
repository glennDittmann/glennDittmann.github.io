use serde::{Deserialize, Serialize};

use crate::config::Config;

const MAX_OUTPUT_TOKENS: usize = 512;

#[derive(Serialize)]
pub(crate) struct ChatMessage {
    pub(crate) role: String,
    pub(crate) content: String,
}

impl ChatMessage {
    pub fn new(role: String, content: String) -> Self {
        Self { role, content }
    }
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
    max_tokens: usize,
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

pub(crate) async fn complete(
    client: &reqwest::Client,
    config: &Config,
    system_prompt: &str,
    chat_history: Vec<ChatMessage>,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut messages = vec![ChatMessage::new(
        "system".to_string(),
        system_prompt.to_owned(),
    )];

    messages.extend(chat_history);

    let request_body = ChatRequest {
        model: config.model.clone(),
        messages,
        stream: false,
        max_tokens: MAX_OUTPUT_TOKENS,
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

    Ok(chat_response.answer()?.to_owned())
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
