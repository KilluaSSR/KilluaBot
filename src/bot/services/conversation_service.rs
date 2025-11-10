use std::sync::Arc;
use crate::bot::BotContext;
use crate::core::{UserId, ConversationId, ConversationInfo};
use crate::core::BotError;

/// Service for managing conversations
pub struct ConversationService {
    pub(super) ctx: Arc<BotContext>,
}

impl ConversationService {
    pub fn new(ctx: Arc<BotContext>) -> Self {
        Self { ctx }
    }
    
    /// Get or create a conversation for user
    pub async fn get_or_create_conversation(&self, user_id: UserId) -> Result<ConversationId, BotError> {
        // Try to get current conversation
        if let Ok(Some(conv_id)) = self.ctx.config.get_current_conversation(user_id).await {
            return Ok(conv_id);
        }
        
        // Create default conversation
        let conv_id = self.ctx.storage
            .create_conversation(user_id, "默认对话".to_string())
            .await?;
        
        // Set as current
        let _ = self.ctx.config.set_current_conversation(user_id, conv_id).await;
        
        Ok(conv_id)
    }
    
    /// List all conversations for user
    pub async fn list_conversations(&self, user_id: UserId) -> Result<Vec<ConversationInfo>, BotError> {
        self.ctx.storage.list_conversations(user_id).await
    }
    
    /// Create a new conversation
    pub async fn create_conversation(&self, user_id: UserId, name: String) -> Result<ConversationId, BotError> {
        let conv_id = self.ctx.storage.create_conversation(user_id, name).await?;
        
        // Set as current conversation
        let _ = self.ctx.config.set_current_conversation(user_id, conv_id).await;
        
        Ok(conv_id)
    }
    
    /// Switch to a different conversation
    pub async fn switch_conversation(&self, user_id: UserId, conv_id: ConversationId) -> Result<(), BotError> {
        self.ctx.config.set_current_conversation(user_id, conv_id).await
    }
    
    /// Get conversation by ID
    pub async fn get_conversation(&self, user_id: UserId, conv_id: ConversationId) -> Result<Option<ConversationInfo>, BotError> {
        let conversations = self.ctx.storage.list_conversations(user_id).await?;
        Ok(conversations.into_iter().find(|c| c.id == conv_id))
    }
}
