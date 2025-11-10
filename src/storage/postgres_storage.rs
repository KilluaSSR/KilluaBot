use async_trait::async_trait;
use sqlx::{postgres::PgPool, Row};

use crate::core::{
    BotError, ConfigStorage, ContentPart, ConversationId, ConversationInfo, ConversationStorage,
    Message, Result, Role, UserId,
};

use super::queries;

pub struct PostgresStorage {
    pool: PgPool,
}
impl PostgresStorage {
    /// Create a new PostgreSQL storage with production-optimized connection pool
    pub async fn new(database_url: &str) -> Result<Self> {
        log::info!("Connecting to PostgreSQL: {}", database_url);
        
        // Production-optimized connection pool
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(50)
            .min_connections(10)
            .acquire_timeout(std::time::Duration::from_secs(30))
            .idle_timeout(Some(std::time::Duration::from_secs(600)))
            .max_lifetime(Some(std::time::Duration::from_secs(1800)))
            .test_before_acquire(true)
            .connect(database_url)
            .await
            .inspect_err(|e| {
                log::error!("Failed to connect to PostgreSQL: {}", e);
                log::error!("Please ensure PostgreSQL is running and DATABASE_URL is correct");
            })?;
        
        let storage = Self { pool };
        
        // Configure database session
        storage.configure_database().await?;
        
        // Initialize schema
        storage.initialize().await?;
        
        log::info!("PostgreSQL storage initialized successfully");
        Ok(storage)
    }
    
    /// Configure database session parameters for optimal performance
    async fn configure_database(&self) -> Result<()> {
        log::debug!("Configuring database for production...");
        
        sqlx::query("SET statement_timeout = '30s'")
            .execute(&self.pool).await?;
        sqlx::query("SET lock_timeout = '10s'")
            .execute(&self.pool).await?;
        sqlx::query("SET idle_in_transaction_session_timeout = '5min'")
            .execute(&self.pool).await?;
        sqlx::query("SET timezone = 'UTC'")
            .execute(&self.pool).await?;
        sqlx::query("SET synchronous_commit = 'on'")
            .execute(&self.pool).await?;
        
        log::info!("PostgreSQL configuration applied successfully");
        Ok(())
    }
    
    /// Initialize database schema
    async fn initialize(&self) -> Result<()> {
        log::info!("Initializing database schema...");
        
        // Create conversations table
        sqlx::query(
            r#"CREATE TABLE IF NOT EXISTS conversations (
                id BIGSERIAL PRIMARY KEY,
                user_id BIGINT NOT NULL,
                name TEXT NOT NULL,
                created_at BIGINT NOT NULL,
                updated_at BIGINT NOT NULL DEFAULT EXTRACT(EPOCH FROM NOW())::BIGINT,
                CONSTRAINT conversations_user_name_key UNIQUE(user_id, name)
            )"#
        ).execute(&self.pool).await?;
        
        // Create messages table
        sqlx::query(
            r#"CREATE TABLE IF NOT EXISTS messages (
                id BIGSERIAL PRIMARY KEY,
                conversation_id BIGINT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
                role TEXT NOT NULL CHECK (role IN ('user', 'assistant', 'system')),
                created_at BIGINT NOT NULL
            )"#
        ).execute(&self.pool).await?;
        
        // Create message_parts table
        sqlx::query(
            r#"CREATE TABLE IF NOT EXISTS message_parts (
                id BIGSERIAL PRIMARY KEY,
                message_id BIGINT NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
                part_order INTEGER NOT NULL,
                content_type TEXT NOT NULL CHECK (content_type IN ('text', 'image', 'video')),
                text_content TEXT,
                media_data BYTEA,
                mime_type TEXT,
                UNIQUE(message_id, part_order)
            )"#
        ).execute(&self.pool).await?;
        
        // Create user_config table
        sqlx::query(
            r#"CREATE TABLE IF NOT EXISTS user_config (
                user_id BIGINT NOT NULL,
                key TEXT NOT NULL,
                value TEXT NOT NULL,
                updated_at BIGINT NOT NULL DEFAULT EXTRACT(EPOCH FROM NOW())::BIGINT,
                PRIMARY KEY (user_id, key)
            )"#
        ).execute(&self.pool).await?;
        
        // Create indexes
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_conversations_user_created ON conversations(user_id, created_at DESC)")
            .execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_messages_conversation_created ON messages(conversation_id, created_at ASC)")
            .execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_message_parts_message_order ON message_parts(message_id, part_order ASC)")
            .execute(&self.pool).await?;
        
        log::info!("Database schema initialized successfully");
        Ok(())
    }
    
    /// Check database health
    pub async fn health_check(&self) -> Result<()> {
        log::debug!("Performing database health check...");
        
        let row = sqlx::query(queries::health::VERSION)
            .fetch_one(&self.pool).await?;
        
        let version: String = row.get(0);
        let database: String = row.get(1);
        let user: String = row.get(2);
        
        log::info!("PostgreSQL Health Check:");
        log::info!("  Version: {}", version);
        log::info!("  Database: {}", database);
        log::info!("  User: {}", user);
        log::info!("Connection Pool Stats:");
        log::info!("  Connections: {}", self.pool.size());
        log::info!("  Idle connections: {}", self.pool.num_idle());
        
        Ok(())
    }
}

#[async_trait]
impl ConversationStorage for PostgresStorage {
    async fn create_conversation(&self, user_id: UserId, name: String) -> Result<ConversationId> {
        let created_at = chrono::Utc::now().timestamp();
        
        log::debug!("Creating conversation: user_id={}, name={}", user_id.0, name);

        let row = sqlx::query(queries::conversations::CREATE)
            .bind(user_id.0)
            .bind(&name)
            .bind(created_at)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| {
                log::error!("Failed to create conversation: user_id={}, name={}, error={}", 
                    user_id.0, name, e);
                e
            })?;

        let conv_id = ConversationId(row.get("id"));
        log::info!("Conversation created: id={}, user_id={}, name={}", 
            conv_id.0, user_id.0, name);

        Ok(conv_id)
    }

    async fn get_conversation(&self, id: ConversationId) -> Result<ConversationInfo> {
        let row = sqlx::query(queries::conversations::GET_WITH_COUNT)
            .bind(id.0)
            .fetch_optional(&self.pool)
            .await?
            .ok_or_else(|| BotError::NotFound(format!("Conversation {} not found", id)))?;

        Ok(ConversationInfo {
            id: ConversationId(row.get("id")),
            user_id: UserId(row.get("user_id")),
            name: row.get("name"),
            created_at: row.get("created_at"),
            message_count: row.get::<i64, _>("message_count") as usize,
        })
    }

    async fn list_conversations(&self, user_id: UserId) -> Result<Vec<ConversationInfo>> {
        let rows = sqlx::query(queries::conversations::LIST_BY_USER)
            .bind(user_id.0)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows
            .iter()
            .map(|row| ConversationInfo {
                id: ConversationId(row.get("id")),
                user_id: UserId(row.get("user_id")),
                name: row.get("name"),
                created_at: row.get("created_at"),
                message_count: row.get::<i64, _>("message_count") as usize,
            })
            .collect())
    }

    async fn delete_conversation(&self, id: ConversationId) -> Result<()> {
        sqlx::query(queries::conversations::DELETE)
            .bind(id.0)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn add_message(
        &self,
        conversation_id: ConversationId,
        message: &Message,
    ) -> Result<()> {
        let start_time = std::time::Instant::now();
        let created_at = chrono::Utc::now().timestamp();
        let role_str = message.role.to_string();
        
        log::debug!(
            "Saving message: conv_id={}, role={}, parts_count={}",
            conversation_id.0, role_str, message.parts.len()
        );

        // Begin transaction
        let mut tx = self.pool.begin().await.map_err(|e| {
            log::error!("Failed to begin transaction: {}", e);
            e
        })?;
        
        // Set transaction isolation level
        sqlx::query(queries::transaction::SET_ISOLATION_READ_COMMITTED)
            .execute(&mut *tx)
            .await?;

        // Insert message
        let row = sqlx::query(queries::messages::INSERT)
            .bind(conversation_id.0)
            .bind(&role_str)
            .bind(created_at)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| {
                log::error!("Failed to insert message: conv_id={}, role={}, error={}", 
                    conversation_id.0, role_str, e);
                e
            })?;

        let message_id: i64 = row.get("id");
        log::debug!("Message inserted with id={}", message_id);

        // Insert message parts
        for (idx, part) in message.parts.iter().enumerate() {
            let part_type = match part {
                ContentPart::Text { .. } => "text",
                ContentPart::Image { .. } => "image",
                ContentPart::Video { .. } => "video",
            };
            
            log::debug!("Inserting part {}/{}: type={}", idx + 1, message.parts.len(), part_type);
            
            let result = match part {
                ContentPart::Text { text } => {
                    sqlx::query(queries::message_parts::INSERT_TEXT)
                        .bind(message_id)
                        .bind(idx as i32)
                        .bind(text)
                        .execute(&mut *tx)
                        .await
                }
                ContentPart::Image { data, mime_type } => {
                    sqlx::query(queries::message_parts::INSERT_IMAGE)
                        .bind(message_id)
                        .bind(idx as i32)
                        .bind(data)
                        .bind(mime_type)
                        .execute(&mut *tx)
                        .await
                }
                ContentPart::Video { data, mime_type } => {
                    sqlx::query(queries::message_parts::INSERT_VIDEO)
                        .bind(message_id)
                        .bind(idx as i32)
                        .bind(data)
                        .bind(mime_type)
                        .execute(&mut *tx)
                        .await
                }
            };
            
            result.map_err(|e| {
                log::error!("Failed to insert part {}: type={}, error={}", idx, part_type, e);
                e
            })?;
        }

        // Commit transaction
        match tx.commit().await {
            Ok(_) => {
                let elapsed = start_time.elapsed();
                log::info!(
                    "Message saved successfully: conv_id={}, message_id={}, parts={}, elapsed={:?}",
                    conversation_id.0, message_id, message.parts.len(), elapsed
                );
                
                // Log performance warning if save took too long
                if elapsed.as_millis() > 100 {
                    log::warn!("Slow message save detected: {}ms", elapsed.as_millis());
                }
                
                Ok(())
            }
            Err(e) => {
                log::error!("Failed to commit transaction: conv_id={}, error={}", 
                    conversation_id.0, e);
                Err(e.into())
            }
        }
    }

    async fn get_messages(&self, conversation_id: ConversationId) -> Result<Vec<Message>> {
        let message_rows = sqlx::query(queries::messages::LIST_BY_CONVERSATION)
            .bind(conversation_id.0)
            .fetch_all(&self.pool)
            .await?;

        let mut messages = Vec::new();

        for msg_row in message_rows {
            let message_id: i64 = msg_row.get("id");
            let role_str: String = msg_row.get("role");
            let role = match role_str.as_str() {
                "user" => Role::User,
                "assistant" => Role::Assistant,
                "system" => Role::System,
                _ => Role::User,
            };

            let part_rows = sqlx::query(queries::message_parts::LIST_BY_MESSAGE)
                .bind(message_id)
                .fetch_all(&self.pool)
                .await?;

            let mut parts = Vec::new();
            for part_row in part_rows {
                let content_type: String = part_row.get("content_type");
                let part = match content_type.as_str() {
                    "text" => ContentPart::Text {
                        text: part_row.get("text_content"),
                    },
                    "image" => ContentPart::Image {
                        data: part_row.get("media_data"),
                        mime_type: part_row.get("mime_type"),
                    },
                    "video" => ContentPart::Video {
                        data: part_row.get("media_data"),
                        mime_type: part_row.get("mime_type"),
                    },
                    _ => continue,
                };
                parts.push(part);
            }

            messages.push(Message { role, parts });
        }

        Ok(messages)
    }

    async fn clear_messages(&self, conversation_id: ConversationId) -> Result<()> {
        sqlx::query(queries::messages::DELETE_BY_CONVERSATION)
            .bind(conversation_id.0)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

#[async_trait]
impl ConfigStorage for PostgresStorage {
    async fn set_current_model(&self, user_id: UserId, model_id: String) -> Result<()> {
        log::debug!("Setting current model: user_id={}, model_id={}", user_id.0, model_id);
        
        sqlx::query(queries::user_config::UPSERT)
            .bind(user_id.0)
            .bind("current_model")
            .bind(&model_id)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                log::error!("Failed to set current model: user_id={}, model_id={}, error={}", 
                    user_id.0, model_id, e);
                e
            })?;
        
        log::info!("Current model updated: user_id={}, model_id={}", user_id.0, model_id);
        Ok(())
    }

    async fn get_current_model(&self, user_id: UserId) -> Result<Option<String>> {
        let row = sqlx::query(queries::user_config::GET)
            .bind(user_id.0)
            .bind("current_model")
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(|r| r.get("value")))
    }

    async fn set_current_conversation(
        &self,
        user_id: UserId,
        conversation_id: ConversationId,
    ) -> Result<()> {
        log::debug!("Setting current conversation: user_id={}, conv_id={}", 
            user_id.0, conversation_id.0);
        
        sqlx::query(queries::user_config::UPSERT)
            .bind(user_id.0)
            .bind("current_conversation")
            .bind(conversation_id.0.to_string())
            .execute(&self.pool)
            .await
            .map_err(|e| {
                log::error!("Failed to set current conversation: user_id={}, conv_id={}, error={}", 
                    user_id.0, conversation_id.0, e);
                e
            })?;
        
        log::info!("Current conversation updated: user_id={}, conv_id={}", 
            user_id.0, conversation_id.0);
        Ok(())
    }

    async fn get_current_conversation(&self, user_id: UserId) -> Result<Option<ConversationId>> {
        let row = sqlx::query(queries::user_config::GET)
            .bind(user_id.0)
            .bind("current_conversation")
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.and_then(|r| {
            let value: String = r.get("value");
            value.parse::<i64>().ok().map(ConversationId)
        }))
    }
}
