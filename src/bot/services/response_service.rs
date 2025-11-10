use std::sync::Arc;
use teloxide::prelude::*;
use tokio_stream::StreamExt;

use crate::bot::BotContext;
use crate::core::{UserId, ConversationId, ContentPart, Message as CoreMessage, Role, BotError};
use super::{ConversationService, ModelService};

/// Service for generating AI responses
pub struct ResponseService {
    conversation_service: ConversationService,
    model_service: ModelService,
}

impl ResponseService {
    pub fn new(ctx: Arc<BotContext>) -> Self {
        Self {
            conversation_service: ConversationService::new(ctx.clone()),
            model_service: ModelService::new(ctx),
        }
    }
    
    /// Generate response with streaming (optimized for fast UX)
    pub async fn generate_response(
        &self,
        bot: &Bot,
        chat_id: ChatId,
        user_id: UserId,
        parts: Vec<ContentPart>,
    ) -> Result<String, BotError> {
        // 🚀 PERFORMANCE: Send "thinking" message IMMEDIATELY before any DB operations
        let thinking_msg = bot
            .send_message(chat_id, "💭 正在思考...")
            .await
            .map_err(|e| BotError::Telegram(e.to_string()))?;
        
        log::debug!("User {} - Starting response generation", user_id.0);
        
        // Parallel execution: Get model and conversation at the same time
        let (model_id_result, conv_id_result) = tokio::join!(
            self.model_service.get_current_model(user_id),
            self.conversation_service.get_or_create_conversation(user_id)
        );
        
        let model_id = model_id_result?
            .ok_or_else(|| BotError::Config("No model selected".to_string()))?;
        let conv_id = conv_id_result?;
        
        // Save user message FIRST and WAIT for it
        // This ensures the message is in the history before we generate a response
        let user_msg = crate::core::Message::with_parts(Role::User, parts.clone());
        self.conversation_service.ctx.storage
            .add_message(conv_id, &user_msg)
            .await?;
        
        log::debug!("User message saved, fetching history");
        
        // Get conversation history and provider in parallel
        let (messages, provider) = tokio::try_join!(
            self.get_conversation_history(conv_id),
            self.model_service.get_provider_for_model(&model_id)
        )?;
        
        // Generate stream
        log::info!("Requesting stream from provider for model: {}", model_id);
        let stream = provider.generate_stream(&model_id, &messages).await?;
        log::info!("Stream created, starting to process chunks");
        
        // Process stream (updates the thinking message)
        let full_response = self.process_stream_with_message(bot, chat_id, thinking_msg.id, stream).await?;
        log::info!("Stream processing complete, response length: {}", full_response.len());
        
        // Save assistant response (only if we got a response)
        if !full_response.is_empty() {
            let storage = self.conversation_service.ctx.storage.clone();
            let response_msg = crate::core::Message::text(Role::Assistant, full_response.clone());
            tokio::spawn(async move {
                if let Err(e) = storage.add_message(conv_id, &response_msg).await {
                    log::error!("Failed to save assistant message: {:?}", e);
                }
            });
        } else {
            log::warn!("Skipping save of empty assistant response");
        }
        
        Ok(full_response)
    }
    
    /// Get conversation history
    async fn get_conversation_history(&self, conv_id: ConversationId) -> Result<Vec<CoreMessage>, BotError> {
        self.conversation_service.ctx.storage
            .get_messages(conv_id)
            .await
    }
    
    /// Process streaming response with existing message
    async fn process_stream_with_message(
        &self,
        bot: &Bot,
        chat_id: ChatId,
        message_id: teloxide::types::MessageId,
        stream: futures::stream::BoxStream<'_, Result<crate::core::ResponseChunk, crate::core::BotError>>,
    ) -> Result<String, BotError> {
        let mut full_response = String::new();
        let mut last_update = std::time::Instant::now();
        let mut last_sent_content = String::from("💭 正在思考..."); // Track last sent content
        let update_interval = std::time::Duration::from_millis(500);
        let mut chunk_count = 0;
        let mut has_content = false; // Track if we received any content chunks
        let stream_start = std::time::Instant::now();
        let max_stream_duration = std::time::Duration::from_secs(300); // 5 minutes total
        let chunk_timeout = std::time::Duration::from_secs(30); // 30s between chunks
        
        tokio::pin!(stream);
        
        log::debug!("Starting to consume stream chunks");
        
        loop {
            // Check total stream duration
            if stream_start.elapsed() > max_stream_duration {
                log::error!("Stream exceeded maximum duration of {} seconds", max_stream_duration.as_secs());
                let _ = bot.edit_message_text(
                    chat_id,
                    message_id,
                    format!("{}\n\n⚠️ 响应生成超时，已截断。", full_response)
                ).await;
                break;
            }
            
            // Wait for next chunk with timeout
            let chunk_result = match tokio::time::timeout(chunk_timeout, stream.next()).await {
                Ok(Some(result)) => result,
                Ok(None) => {
                    // Stream ended naturally
                    log::debug!("Stream ended after {} chunks", chunk_count);
                    break;
                }
                Err(_) => {
                    // Timeout waiting for next chunk
                    if has_content {
                        log::warn!("Stream chunk timeout after {}s, but have {} chars of content",
                            chunk_timeout.as_secs(), full_response.len());
                        // Treat as graceful end if we have content
                        break;
                    } else {
                        log::error!("Stream chunk timeout with no content received");
                        return Err(BotError::Provider(
                            "流数据接收超时，未收到任何内容".to_string()
                        ));
                    }
                }
            };
            chunk_count += 1;
            match chunk_result {
                Ok(chunk) => {
                    match chunk {
                        crate::core::ResponseChunk::Text(text) => {
                            log::debug!("Received text chunk #{}: {} chars", chunk_count, text.len());
                            full_response.push_str(&text);
                            has_content = true; // Mark that we got real content
                            
                            // Update message periodically and only if content changed
                            if last_update.elapsed() >= update_interval && full_response != last_sent_content {
                                log::debug!("Updating message with {} chars", full_response.len());
                                match bot.edit_message_text(chat_id, message_id, &full_response).await {
                                    Ok(_) => {
                                        last_sent_content = full_response.clone();
                                        last_update = std::time::Instant::now();
                                    }
                                    Err(e) => {
                                        // Ignore "message is not modified" errors
                                        let err_str = e.to_string();
                                        if !err_str.contains("message is not modified") {
                                            log::warn!("Failed to update message: {}", e);
                                        }
                                    }
                                }
                            }
                        }
                        crate::core::ResponseChunk::Done => {
                            log::info!("Stream marked as done after {} chunks", chunk_count);
                            break;
                        }
                        _ => {
                            log::debug!("Received non-text chunk: {:?}", chunk);
                        }
                    }
                }
                Err(e) => {
                    log::error!("Stream error after {} chunks: {}", chunk_count, e);
                    
                    // If we have partial content, show it with error
                    if !full_response.is_empty() {
                        log::warn!("Stream interrupted but returning {} chars of partial content", full_response.len());
                        let error_msg = format!("{}\n\n⚠️ 响应未完成（流中断）", full_response);
                        let _ = bot.edit_message_text(chat_id, message_id, &error_msg).await;
                        // Return partial content instead of error
                        break;
                    } else {
                        // No content at all - show error
                        let error_msg = format!("❌ 生成响应时出错：{}\n\n请稍后重试。", e);
                        let _ = bot.edit_message_text(chat_id, message_id, &error_msg).await;
                        return Err(e);
                    }
                }
            }
        }
        
        log::info!("Stream processing complete: {} chunks, {} chars, has_content={}", 
            chunk_count, full_response.len(), has_content);
        
        // Final update: ensure the message shows the complete response
        if !full_response.is_empty() {
            // We have content to show
            if full_response != last_sent_content {
                log::debug!("Sending final message update ({} chars)", full_response.len());
                match bot.edit_message_text(chat_id, message_id, &full_response).await {
                    Ok(_) => log::debug!("Final update sent successfully"),
                    Err(e) => {
                        let err_str = e.to_string();
                        if !err_str.contains("message is not modified") {
                            log::error!("Failed to send final update: {}", e);
                        }
                    }
                }
            } else {
                log::debug!("Final response already sent during streaming");
            }
        } else {
            // Empty response - could be API issue or content filter
            if has_content {
                // We received chunks but they were empty - unusual but not necessarily an error
                log::warn!("Stream had {} chunks but produced empty content", chunk_count);
            } else if chunk_count <= 1 {
                // Only received Done chunk - likely a real API issue
                log::error!("Stream completed with only {} chunk(s), no text received", chunk_count);
                let _ = bot.edit_message_text(
                    chat_id, 
                    message_id, 
                    "❌ AI 未返回任何内容。\n可能原因：\n• API 配额限制\n• 内容被过滤\n• 模型暂时不可用\n\n请稍后重试或切换模型。"
                ).await;
            } else {
                // Multiple chunks but no content - weird but let it pass
                log::warn!("Stream had {} chunks but no usable content", chunk_count);
            }
        }
        
        Ok(full_response)
    }
}
