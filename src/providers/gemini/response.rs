use serde::Deserialize;

use crate::core::{BotError, ResponseChunk, Result};

/// Gemini API stream response
#[derive(Debug, Deserialize)]
pub struct GeminiStreamResponse {
    pub candidates: Vec<GeminiCandidate>,
}

/// Gemini candidate
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiCandidate {
    pub content: Option<GeminiContent>,
    pub finish_reason: Option<String>,
}

/// Gemini content
#[derive(Debug, Deserialize)]
pub struct GeminiContent {
    #[serde(default)]
    pub parts: Vec<GeminiPart>,
}

/// Gemini part
#[derive(Debug, Deserialize)]
pub struct GeminiPart {
    pub text: Option<String>,
}

/// Parse SSE data line
pub fn parse_sse_line(line: &str) -> Option<&str> {
    line.strip_prefix("data: ").map(|s| s.trim())
}

/// Check if SSE data should be skipped
pub fn should_skip_data(data: &str) -> bool {
    data.is_empty() || data == "[DONE]"
}

/// Parse JSON response
pub fn parse_response(data: &str) -> Result<GeminiStreamResponse> {
    serde_json::from_str(data)
        .map_err(|e| BotError::Provider(format!("Failed to parse response: {}", e)))
}

/// Extract text from candidate
pub fn extract_text(candidate: &GeminiCandidate) -> Option<String> {
    let content = candidate.content.as_ref()?;
    let part = content.parts.first()?;
    let text = part.text.as_ref()?;
    
    if text.is_empty() {
        None
    } else {
        Some(text.clone())
    }
}

/// Check if finish reason is valid
pub fn check_finish_reason(reason: &str) -> Result<()> {
    const VALID_REASONS: &[&str] = &["STOP", "MAX_TOKENS", "FINISH_REASON_UNSPECIFIED"];
    
    if VALID_REASONS.contains(&reason) {
        Ok(())
    } else {
        Err(BotError::Provider(format!(
            "Generation stopped with reason: {}",
            reason
        )))
    }
}

/// Process a candidate and return chunk if available
pub fn process_candidate(candidate: &GeminiCandidate) -> Result<Option<ResponseChunk>> {
    // Try to extract text first (most common case)
    if let Some(text) = extract_text(candidate) {
        log::debug!("Extracted text from candidate: {} chars", text.len());
        return Ok(Some(ResponseChunk::Text(text)));
    }
    
    // If no text, check if it's a finish message
    if let Some(reason) = &candidate.finish_reason {
        log::debug!("Received finish message with reason: {} (no content)", reason);
        check_finish_reason(reason)?;
        // Finish message without content is OK - don't treat as error
        return Ok(None);
    }
    
    // Message with no content and no finish reason - log and skip
    log::trace!("Skipping candidate with no content and no finish reason");
    Ok(None)
}
