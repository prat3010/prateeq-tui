//! Server-Sent Events (SSE) streaming client for the AI Twin conversational engine.

use std::time::Duration;
use eventsource_stream::Eventsource;
use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use crate::config::{AI_CHAT_TIMEOUT_SECS, API_AI_CHAT_URL};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String, // "user" | "assistant" | "system"
    pub content: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest<'a> {
    query: &'a str,
    history: &'a [ChatMessage],
    stream: bool,
}

#[derive(Debug, Deserialize)]
struct SseDelta {
    delta: Option<String>,
    error: Option<String>,
}

pub enum ChatStreamEvent {
    Delta(String),
    Done,
    Error(String),
}

pub async fn stream_ai_chat(
    query: String,
    history: Vec<ChatMessage>,
    sender: mpsc::Sender<ChatStreamEvent>,
) {
    let client = Client::builder()
        .timeout(Duration::from_secs(AI_CHAT_TIMEOUT_SECS))
        .build()
        .unwrap_or_else(|_| Client::new());

    let payload = ChatRequest {
        query: &query,
        history: &history,
        stream: true,
    };

    let response = match client
        .post(API_AI_CHAT_URL)
        .header("Accept", "text/event-stream")
        .json(&payload)
        .send()
        .await
    {
        Ok(res) => res,
        Err(e) => {
            let _ = sender.send(ChatStreamEvent::Error(format!("Network error: {}", e))).await;
            return;
        }
    };

    if !response.status().is_success() {
        let status = response.status();
        let err_text = response.text().await.unwrap_or_default();
        let _ = sender.send(ChatStreamEvent::Error(format!("Server returned [{}]: {}", status, err_text))).await;
        return;
    }

    let mut stream = response.bytes_stream().eventsource();
    let mut finished = false;

    while let Some(event_result) = stream.next().await {
        match event_result {
            Ok(event) => {
                let data = event.data.trim();
                if data == "[DONE]" {
                    let _ = sender.send(ChatStreamEvent::Done).await;
                    finished = true;
                    break;
                }
                if let Ok(parsed) = serde_json::from_str::<SseDelta>(data) {
                    if let Some(delta) = parsed.delta {
                        let _ = sender.send(ChatStreamEvent::Delta(delta)).await;
                    }
                    if let Some(err) = parsed.error {
                        let _ = sender.send(ChatStreamEvent::Error(err)).await;
                        finished = true;
                    }
                }
            }
            Err(e) => {
                let _ = sender.send(ChatStreamEvent::Error(format!("Stream error: {}", e))).await;
                finished = true;
                break;
            }
        }
    }

    if !finished {
        let _ = sender.send(ChatStreamEvent::Done).await;
    }
}
