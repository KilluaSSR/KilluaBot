use async_trait::async_trait;
use futures::stream::BoxStream;
use reqwest::Client;

use crate::core::{BotError, Message, ModelInfo, ModelProvider, ResponseChunk, Result};
use super::{models, request, stream};

const GEMINI_API_BASE: &str = "https://generativelanguage.googleapis.com/v1beta";
const REQUEST_TIMEOUT_SECS: u64 = 300; // 5 minutes for long responses
const STREAM_CHUNK_TIMEOUT_SECS: u64 = 30; // Max wait time between chunks

pub struct GeminiProvider {
    client: Client,
    api_key: String,
}

impl GeminiProvider {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
        }
    }

    /// Build API URL for streaming
    fn build_stream_url(&self, model_id: &str) -> String {
        format!(
            "{}/models/{}:streamGenerateContent?alt=sse&key={}",
            GEMINI_API_BASE, model_id, self.api_key
        )
    }

    /// Send request to Gemini API
    async fn send_request(&self, url: &str, body: serde_json::Value) -> Result<reqwest::Response> {
        log::debug!("Sending request to Gemini API");
        
        self.client
            .post(url)
            .json(&body)
            .timeout(std::time::Duration::from_secs(REQUEST_TIMEOUT_SECS))
            .send()
            .await
            .map_err(map_request_error)
    }

    /// Validate response status
    async fn validate_response(response: reqwest::Response) -> Result<reqwest::Response> {
        if response.status().is_success() {
            Ok(response)
        } else {
            handle_error_response(response).await
        }
    }

    /// Fetch streaming response
    async fn fetch_stream(
        &self,
        model_id: &str,
        body: serde_json::Value,
    ) -> Result<BoxStream<'_, Result<ResponseChunk>>> {
        let url = self.build_stream_url(model_id);
        let response = self.send_request(&url, body).await?;
        let validated = Self::validate_response(response).await?;
        Ok(stream::process_sse_stream(validated))
    }
}

#[async_trait]
impl ModelProvider for GeminiProvider {
    fn name(&self) -> &str {
        "gemini"
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        Ok(models::list_models())
    }

    async fn generate_stream<'a>(
        &'a self,
        model_id: &str,
        messages: &[Message],
    ) -> Result<BoxStream<'a, Result<ResponseChunk>>> {
        validate_messages(messages)?;
        let body = request::build_request_body(messages)?;
        self.fetch_stream(model_id, body).await
    }

    fn supports_model(&self, model_id: &str) -> bool {
        models::supports_model(model_id)
    }
}

/// Validate messages array
fn validate_messages(messages: &[Message]) -> Result<()> {
    if messages.is_empty() {
        Err(BotError::InvalidInput("No messages provided".to_string()))
    } else {
        Ok(())
    }
}

/// Map request errors to BotError
fn map_request_error(e: reqwest::Error) -> BotError {
    if e.is_timeout() {
        log::error!("Gemini API request timeout after {} seconds", REQUEST_TIMEOUT_SECS);
        BotError::Provider(format!(
            "请求超时（{}秒无响应）。内容可能过长，请尝试：\n• 缩短输入\n• 切换到更快的模型\n• 稍后重试",
            REQUEST_TIMEOUT_SECS
        ))
    } else if e.is_connect() {
        log::error!("Failed to connect to Gemini API: {}", e);
        BotError::Provider("无法连接到 Gemini API，请检查网络连接".to_string())
    } else {
        log::error!("Gemini API request failed: {}", e);
        BotError::Provider(format!("网络请求失败：{}", e))
    }
}

/// Handle error response from API
async fn handle_error_response(response: reqwest::Response) -> Result<reqwest::Response> {
    let status = response.status();
    let error_text = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());
    
    Err(BotError::Provider(format!(
        "API request failed with status {}: {}",
        status, error_text
    )))
}
