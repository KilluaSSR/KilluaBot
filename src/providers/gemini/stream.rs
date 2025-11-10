use futures::stream::{BoxStream, StreamExt};
use reqwest::Response;

use crate::core::{BotError, ResponseChunk, Result};
use super::response::{parse_sse_line, should_skip_data, parse_response, process_candidate};

/// Process SSE stream from Gemini API
pub fn process_sse_stream(response: Response) -> BoxStream<'static, Result<ResponseChunk>> {
    let bytes_stream = response.bytes_stream();
    
    log::debug!("Starting to read SSE stream from Gemini API");
    
    bytes_stream
        .map(handle_bytes_chunk)
        .filter_map(|result| async move { filter_chunk(result) })
        .chain(futures::stream::once(async { create_done_chunk() }))
        .boxed()
}

/// Handle a single bytes chunk
fn handle_bytes_chunk(
    result: std::result::Result<bytes::Bytes, reqwest::Error>,
) -> Result<Option<ResponseChunk>> {
    let bytes = result.map_err(|e| {
        log::error!("Network error reading stream: {}", e);
        BotError::Network(e)
    })?;
    
    process_bytes(&bytes)
}

/// Process bytes into a response chunk
fn process_bytes(bytes: &[u8]) -> Result<Option<ResponseChunk>> {
    let text = String::from_utf8_lossy(bytes);
    log::trace!("Received SSE chunk: {}", text);
    
    for line in text.lines() {
        if let Some(chunk) = process_line(line)? {
            return Ok(Some(chunk));
        }
    }
    
    Ok(None)
}

/// Process a single line from SSE stream
fn process_line(line: &str) -> Result<Option<ResponseChunk>> {
    let line = line.trim();
    if line.is_empty() {
        return Ok(None);
    }
    
    if let Some(data) = parse_sse_line(line) {
        return process_data_line(data);
    }
    
    Ok(None)
}

/// Process a data line
fn process_data_line(data: &str) -> Result<Option<ResponseChunk>> {
    if should_skip_data(data) {
        return Ok(None);
    }
    
    log::trace!("Parsing JSON: {}", data);
    
    // Try to parse, but don't fail on malformed responses
    match parse_response(data) {
        Ok(response) => extract_chunk_from_response(response),
        Err(e) => {
            log::warn!("Failed to parse SSE response (non-fatal): {} - Data: {}", e, data);
            Ok(None) // Skip this chunk instead of failing
        }
    }
}

/// Extract chunk from parsed response
fn extract_chunk_from_response(response: super::response::GeminiStreamResponse) -> Result<Option<ResponseChunk>> {
    if let Some(candidate) = response.candidates.first() {
        return process_candidate(candidate);
    }
    Ok(None)
}

/// Filter and map chunk results
fn filter_chunk(result: Result<Option<ResponseChunk>>) -> Option<Result<ResponseChunk>> {
    match result {
        Ok(Some(chunk)) => {
            match &chunk {
                ResponseChunk::Text(text) => {
                    log::debug!("Yielding text chunk: {} chars", text.len());
                }
                _ => {
                    log::trace!("Yielding non-text chunk: {:?}", chunk);
                }
            }
            Some(Ok(chunk))
        }
        Ok(None) => {
            log::trace!("Filtered out empty chunk");
            None
        }
        Err(e) => Some(Err(e)),
    }
}

/// Create the final Done chunk
fn create_done_chunk() -> Result<ResponseChunk> {
    log::debug!("Stream exhausted, sending Done marker");
    Ok(ResponseChunk::Done)
}
