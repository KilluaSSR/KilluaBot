mod core;
mod storage;
mod providers;
mod bot;

use std::sync::Arc;
use teloxide::prelude::*;

use bot::{BotContext, build_handler};
use providers::ProviderRegistry;
use storage::PostgresStorage;

#[tokio::main]
async fn main() {
    pretty_env_logger::init();
    log::info!("Starting KilluaBot...");

    // Initialize dependencies
    let bot_token = load_bot_token();
    let database_url = load_database_url();
    let (storage, config) = init_storage(&database_url).await;
    let registry = Arc::new(ProviderRegistry::new());
    
    log_initialization(&registry);

    // Build bot context
    let ctx = Arc::new(BotContext {
        storage,
        config,
        registry,
    });

    // Start bot dispatcher
    let bot = Bot::new(bot_token);
    let handler = build_handler(ctx);

    Dispatcher::builder(bot, handler)
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}

/// Load Telegram bot token from environment
fn load_bot_token() -> String {
    std::env::var("TELOXIDE_TOKEN")
        .expect("TELOXIDE_TOKEN must be set")
}

/// Load database URL from environment (PostgreSQL required)
fn load_database_url() -> String {
    std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set to a PostgreSQL connection string (postgresql://user:pass@host/db)")
}

/// Initialize PostgreSQL storage
/// Returns (ConversationStorage, ConfigStorage) pair
async fn init_storage(
    database_url: &str,
) -> (
    Arc<dyn core::ConversationStorage>,
    Arc<dyn core::ConfigStorage>,
) {
    log::info!("Initializing PostgreSQL storage...");
    
    // Validate URL format
    if !database_url.starts_with("postgres://") && !database_url.starts_with("postgresql://") {
        panic!(
            "Invalid DATABASE_URL. Must start with 'postgresql://' or 'postgres://'\n\
             Example: postgresql://user:password@localhost:5432/killua_bot"
        );
    }
    
    let storage = Arc::new(
        PostgresStorage::new(database_url)
            .await
            .expect("Failed to initialize PostgreSQL storage")
    );
    
    // Perform initial health check
    if let Err(e) = storage.health_check().await {
        log::error!("Database health check failed: {}", e);
        log::warn!("Continuing anyway, but database may not be fully functional");
    }
    
    (
        storage.clone() as Arc<dyn core::ConversationStorage>,
        storage as Arc<dyn core::ConfigStorage>,
    )
}

/// Log initialization information
fn log_initialization(registry: &ProviderRegistry) {
    log::info!("Storage initialized");
    log::info!(
        "Provider registry initialized with {} providers", 
        registry.list_providers().len()
    );
    log::info!("Bot initialized, starting dispatcher...");
}
