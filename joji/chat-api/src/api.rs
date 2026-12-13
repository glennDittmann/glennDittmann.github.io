use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::{
    Router,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::net::TcpListener;

use crate::config::Config;
use crate::llm;

const MIN_NUM_MESSAGES: usize = 1;
const MAX_NUM_MESSAGES: usize = 10;
const MAX_MESSAGE_LENGTH_IN_CHARS: usize = 500;

struct AppState {
    client: reqwest::Client,
    config: Config,
    system_prompt: String,
}

#[derive(Deserialize)]
struct ChatRequest {
    messages: Vec<ChatMessage>,
}

#[derive(Deserialize)]
struct ChatMessage {
    role: ChatRole,
    content: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum ChatRole {
    User,
    Assistant,
}

#[derive(Serialize)]
struct ChatResponse {
    answer: String,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

async fn chat(
    State(state): State<Arc<AppState>>,
    Json(request): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, (StatusCode, Json<ErrorResponse>)> {
    let num_messages = request.messages.len();
    if !(MIN_NUM_MESSAGES..=MAX_NUM_MESSAGES).contains(&num_messages) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: format!(
                    "Expected between {MIN_NUM_MESSAGES} and {MAX_NUM_MESSAGES} messags"
                ),
            }),
        ));
    }

    for (idx, message) in request.messages.iter().enumerate() {
        if message.content.trim().is_empty() {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    error: "Request contains a message with empty content".into(),
                }),
            ));
        }

        if message.content.chars().count() > MAX_MESSAGE_LENGTH_IN_CHARS {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    error: "Request contains a message with too long content".into(),
                }),
            ));
        }

        if idx == num_messages - 1 && !matches!(message.role, ChatRole::User) {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    error: "The last message must always be from the User role".into(),
                }),
            ));
        }
    }

    let history = request
        .messages
        .into_iter()
        .map(|message| {
            let role = match message.role {
                ChatRole::Assistant => "assistant".to_string(),
                ChatRole::User => "user".to_string(),
            };

            llm::ChatMessage {
                role,
                content: message.content,
            }
        })
        .collect();

    let llm_answer = llm::complete(&state.client, &state.config, &state.system_prompt, history)
        .await
        .map_err(|_error| {
            (
                StatusCode::BAD_GATEWAY,
                Json(ErrorResponse {
                    error: "The language model could not complete the request. Please try again."
                        .into(),
                }),
            )
        })?;

    Ok(Json(ChatResponse { answer: llm_answer }))
}

async fn health() -> &'static str {
    "ok"
}

pub(crate) async fn serve(
    client: reqwest::Client,
    config: Config,
    system_prompt: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let app_sate = Arc::new(AppState {
        client,
        config,
        system_prompt,
    });

    let router = Router::new()
        .route("/health", get(health))
        .route("/api/chat", post(chat))
        .with_state(app_sate);

    let tcp_listener = TcpListener::bind("127.0.0.1:3001").await?;

    axum::serve(tcp_listener, router).await?;

    Ok(())
}
