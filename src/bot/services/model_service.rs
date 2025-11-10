use std::sync::Arc;
use crate::bot::BotContext;
use crate::core::{UserId, ModelInfo, ModelProvider, BotError};

/// Service for managing models and providers
pub struct ModelService {
    ctx: Arc<BotContext>,
}

impl ModelService {
    pub fn new(ctx: Arc<BotContext>) -> Self {
        Self { ctx }
    }
    
    /// Get current model for user
    pub async fn get_current_model(&self, user_id: UserId) -> Result<Option<String>, BotError> {
        self.ctx.config.get_current_model(user_id).await
    }
    
    /// Set current model for user
    pub async fn set_current_model(&self, user_id: UserId, model_id: String) -> Result<(), BotError> {
        self.ctx.config.set_current_model(user_id, model_id).await
    }
    
    /// Get all available models from providers with configured API keys
    pub async fn list_available_models(&self) -> Result<Vec<ModelInfo>, BotError> {
        let mut all_models = Vec::new();
        
        for (provider_name, _) in self.ctx.registry.list_providers() {
            if self.ctx.registry.has_api_key(provider_name) {
                if let Ok(Some(provider)) = self.ctx.registry.get_provider_from_env(provider_name) {
                    if let Ok(models) = provider.list_models().await {
                        all_models.extend(models);
                    }
                }
            }
        }
        
        Ok(all_models)
    }
    
    /// Get provider for a specific model
    pub async fn get_provider_for_model(&self, model_id: &str) -> Result<Arc<dyn ModelProvider>, BotError> {
        let provider_name = self.ctx.registry
            .provider_from_model(model_id)
            .ok_or_else(|| BotError::Provider("Unknown model provider".to_string()))?;
        
        let provider = self.ctx.registry
            .get_provider_from_env(provider_name)?
            .ok_or_else(|| BotError::Provider("Provider not configured".to_string()))?;
        
        Ok(provider)
    }
    
    /// Check if provider has API key configured
    pub fn has_provider_key(&self, provider_name: &str) -> bool {
        self.ctx.registry.has_api_key(provider_name)
    }
    
    /// Get environment variable name for provider
    pub fn get_provider_env_key(&self, provider_name: &str) -> String {
        format!("{}_API_KEY", provider_name.to_uppercase())
    }
    
    /// List all registered providers
    pub fn list_providers(&self) -> Vec<(&str, &str)> {
        self.ctx.registry.list_providers()
    }
}
