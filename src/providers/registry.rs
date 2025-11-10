use std::collections::HashMap;
use std::sync::Arc;

use crate::core::{ModelProvider, Result};

/// Factory function type for creating providers
pub type ProviderFactory = fn(api_key: String) -> Arc<dyn ModelProvider>;

/// Provider metadata for registration
pub struct ProviderMetadata {
    pub name: &'static str,
    pub display_name: &'static str,
    pub factory: ProviderFactory,
}

inventory::collect!(ProviderMetadata);

/// Registry for managing AI model providers
pub struct ProviderRegistry {
    factories: HashMap<String, ProviderFactory>,
    display_names: HashMap<String, String>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        let mut factories = HashMap::new();
        let mut display_names = HashMap::new();

        for metadata in inventory::iter::<ProviderMetadata> {
            factories.insert(metadata.name.to_string(), metadata.factory);
            display_names.insert(metadata.name.to_string(), metadata.display_name.to_string());
        }

        Self {
            factories,
            display_names,
        }
    }

    /// Create a provider instance with the given API key
    pub fn create_provider(
        &self,
        provider_name: &str,
        api_key: String,
    ) -> Option<Arc<dyn ModelProvider>> {
        self.factories
            .get(provider_name)
            .map(|factory| factory(api_key))
    }

    /// Get a provider for a user from environment variables
    pub fn get_provider_from_env(
        &self,
        provider_name: &str,
    ) -> Result<Option<Arc<dyn ModelProvider>>> {
        let env_key = format!("{}_API_KEY", provider_name.to_uppercase());
        
        match std::env::var(&env_key) {
            Ok(api_key) if !api_key.is_empty() => {
                Ok(self.create_provider(provider_name, api_key))
            }
            _ => Ok(None),
        }
    }
    
    /// Check if a provider has API key configured in environment
    pub fn has_api_key(&self, provider_name: &str) -> bool {
        let env_key = format!("{}_API_KEY", provider_name.to_uppercase());
        std::env::var(&env_key).is_ok()
    }

    /// List all registered provider names
    pub fn list_providers(&self) -> Vec<(&str, &str)> {
        self.factories
            .keys()
            .map(|name| (name.as_str(), self.display_names.get(name).map(|s| s.as_str()).unwrap_or(name)))
            .collect()
    }

    /// Check if a provider is registered
    pub fn has_provider(&self, provider_name: &str) -> bool {
        self.factories.contains_key(provider_name)
    }

    /// Get provider name from model ID
    pub fn provider_from_model(&self, model_id: &str) -> Option<&str> {
        for (provider_name, factory) in &self.factories {
            let temp_provider = factory("dummy".to_string());
            if temp_provider.supports_model(model_id) {
                return Some(provider_name);
            }
        }
        None
    }
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

// Register Gemini provider
inventory::submit! {
    ProviderMetadata {
        name: "gemini",
        display_name: "Google Gemini",
        factory: |api_key| Arc::new(crate::providers::GeminiProvider::new(api_key)),
    }
}
