use base64::{engine::general_purpose, Engine};
use serde_json::json;

use crate::core::{ContentPart, Message, Result, Role};

/// Convert role to Gemini format
pub fn convert_role(role: Role) -> &'static str {
    match role {
        Role::User => "user",
        Role::Assistant => "model",
        Role::System => "user", // Gemini doesn't have system role
    }
}

/// Build content parts for a message
pub fn build_content_parts(parts: &[ContentPart]) -> Result<Vec<serde_json::Value>> {
    parts.iter().map(build_single_part).collect()
}

/// Build a single content part
fn build_single_part(part: &ContentPart) -> Result<serde_json::Value> {
    match part {
        ContentPart::Text { text } => Ok(build_text_part(text)),
        ContentPart::Image { data, mime_type } => Ok(build_media_part(data, mime_type)),
        ContentPart::Video { data, mime_type } => Ok(build_media_part(data, mime_type)),
    }
}

/// Build text part JSON
fn build_text_part(text: &str) -> serde_json::Value {
    json!({ "text": text })
}

/// Build media part JSON (image or video)
fn build_media_part(data: &[u8], mime_type: &str) -> serde_json::Value {
    let encoded = general_purpose::STANDARD.encode(data);
    json!({
        "inline_data": {
            "mime_type": mime_type,
            "data": encoded
        }
    })
}

/// Build complete request body
pub fn build_request_body(messages: &[Message]) -> Result<serde_json::Value> {
    let contents = build_contents(messages)?;
    Ok(json!({
        "contents": contents,
        "generationConfig": generation_config(),
    }))
}

/// Build contents array from messages
fn build_contents(messages: &[Message]) -> Result<Vec<serde_json::Value>> {
    messages.iter().map(build_message_content).collect()
}

/// Build content for a single message
fn build_message_content(message: &Message) -> Result<serde_json::Value> {
    let parts = build_content_parts(&message.parts)?;
    Ok(json!({
        "role": convert_role(message.role),
        "parts": parts
    }))
}

/// Get generation configuration
fn generation_config() -> serde_json::Value {
    json!({
        "temperature": 0.9,
        "topK": 40,
        "topP": 0.95,
        "maxOutputTokens": 8192,
    })
}
