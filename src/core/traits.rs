use async_trait::async_trait;
use futures::stream::BoxStream;

use super::{
    ConversationId, ConversationInfo, Message, ModelInfo, ResponseChunk, Result, UserId,
};

/// Trait for AI model providers
#[async_trait]
pub trait ModelProvider: Send + Sync {
    /// Get the provider name
    fn name(&self) -> &str;

    /// List all available models
    async fn list_models(&self) -> Result<Vec<ModelInfo>>;

    /// Generate response with streaming support
    async fn generate_stream<'a>(
        &'a self,
        model_id: &str,
        messages: &[Message],
    ) -> Result<BoxStream<'a, Result<ResponseChunk>>>;

    /// Check if the provider supports a given model
    fn supports_model(&self, model_id: &str) -> bool;
}

/// Trait for conversation storage
#[async_trait]
pub trait ConversationStorage: Send + Sync {
    /// Create a new conversation
    async fn create_conversation(&self, user_id: UserId, name: String) -> Result<ConversationId>;

    /// Get conversation info
    async fn get_conversation(&self, id: ConversationId) -> Result<ConversationInfo>;

    /// List all conversations for a user
    async fn list_conversations(&self, user_id: UserId) -> Result<Vec<ConversationInfo>>;

    /// Delete a conversation
    async fn delete_conversation(&self, id: ConversationId) -> Result<()>;

    /// Add a message to a conversation
    async fn add_message(&self, conversation_id: ConversationId, message: &Message)
        -> Result<()>;

    /// Get all messages in a conversation
    async fn get_messages(&self, conversation_id: ConversationId) -> Result<Vec<Message>>;

    /// Clear all messages in a conversation
    async fn clear_messages(&self, conversation_id: ConversationId) -> Result<()>;
}

/// Trait for user configuration management
#[async_trait]
pub trait ConfigStorage: Send + Sync {
    /// Set current model for a user
    async fn set_current_model(&self, user_id: UserId, model_id: String) -> Result<()>;

    /// Get current model for a user
    async fn get_current_model(&self, user_id: UserId) -> Result<Option<String>>;

    /// Set current conversation for a user
    async fn set_current_conversation(
        &self,
        user_id: UserId,
        conversation_id: ConversationId,
    ) -> Result<()>;

    /// Get current conversation for a user
    async fn get_current_conversation(&self, user_id: UserId) -> Result<Option<ConversationId>>;
}
