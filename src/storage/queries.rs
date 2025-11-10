/// SQL queries module
/// Decouples all SQL statements from business logic

/// Conversation queries
pub mod conversations {
    pub const CREATE: &str = r#"
        INSERT INTO conversations (user_id, name, created_at)
        VALUES ($1, $2, $3)
        RETURNING id
    "#;
    
    pub const GET_WITH_COUNT: &str = r#"
        SELECT c.id, c.user_id, c.name, c.created_at, COUNT(m.id) as message_count
        FROM conversations c
        LEFT JOIN messages m ON c.id = m.conversation_id
        WHERE c.id = $1
        GROUP BY c.id, c.user_id, c.name, c.created_at
    "#;
    
    pub const LIST_BY_USER: &str = r#"
        SELECT c.id, c.user_id, c.name, c.created_at, COUNT(m.id) as message_count
        FROM conversations c
        LEFT JOIN messages m ON c.id = m.conversation_id
        WHERE c.user_id = $1
        GROUP BY c.id, c.user_id, c.name, c.created_at
        ORDER BY c.created_at DESC
    "#;
    
    pub const DELETE: &str = "DELETE FROM conversations WHERE id = $1";
    
    pub const UPDATE_TIMESTAMP: &str = r#"
        UPDATE conversations 
        SET updated_at = EXTRACT(EPOCH FROM NOW())::BIGINT
        WHERE id = $1
    "#;
}

/// Message queries
pub mod messages {
    pub const INSERT: &str = r#"
        INSERT INTO messages (conversation_id, role, created_at)
        VALUES ($1, $2, $3)
        RETURNING id
    "#;
    
    pub const LIST_BY_CONVERSATION: &str = r#"
        SELECT id, role 
        FROM messages
        WHERE conversation_id = $1
        ORDER BY created_at ASC
    "#;
    
    pub const DELETE_BY_CONVERSATION: &str = r#"
        DELETE FROM messages WHERE conversation_id = $1
    "#;
    
    pub const COUNT_BY_CONVERSATION: &str = r#"
        SELECT COUNT(*) FROM messages WHERE conversation_id = $1
    "#;
}

/// Message part queries
pub mod message_parts {
    pub const INSERT_TEXT: &str = r#"
        INSERT INTO message_parts (message_id, part_order, content_type, text_content)
        VALUES ($1, $2, 'text', $3)
    "#;
    
    pub const INSERT_IMAGE: &str = r#"
        INSERT INTO message_parts (message_id, part_order, content_type, media_data, mime_type)
        VALUES ($1, $2, 'image', $3, $4)
    "#;
    
    pub const INSERT_VIDEO: &str = r#"
        INSERT INTO message_parts (message_id, part_order, content_type, media_data, mime_type)
        VALUES ($1, $2, 'video', $3, $4)
    "#;
    
    pub const LIST_BY_MESSAGE: &str = r#"
        SELECT content_type, text_content, media_data, mime_type
        FROM message_parts
        WHERE message_id = $1
        ORDER BY part_order ASC
    "#;
    
    pub const DELETE_BY_MESSAGE: &str = r#"
        DELETE FROM message_parts WHERE message_id = $1
    "#;
}

/// User config queries
pub mod user_config {
    pub const UPSERT: &str = r#"
        INSERT INTO user_config (user_id, key, value)
        VALUES ($1, $2, $3)
        ON CONFLICT(user_id, key) DO UPDATE SET value = EXCLUDED.value
    "#;
    
    pub const GET: &str = r#"
        SELECT value FROM user_config
        WHERE user_id = $1 AND key = $2
    "#;
    
    pub const DELETE: &str = r#"
        DELETE FROM user_config 
        WHERE user_id = $1 AND key = $2
    "#;
    
    pub const LIST_BY_USER: &str = r#"
        SELECT key, value FROM user_config
        WHERE user_id = $1
        ORDER BY key
    "#;
}

/// Health check and monitoring queries
pub mod health {
    pub const VERSION: &str = r#"
        SELECT version(), current_database(), current_user
    "#;
    
    pub const LONG_QUERIES: &str = r#"
        SELECT COUNT(*) FROM pg_stat_activity 
        WHERE state = 'active' AND now() - query_start > interval '10 seconds'
    "#;
    
    pub const LOCKS: &str = r#"
        SELECT COUNT(*) FROM pg_locks 
        WHERE NOT granted
    "#;
    
    pub const CONNECTION_COUNT: &str = r#"
        SELECT COUNT(*) FROM pg_stat_activity 
        WHERE datname = current_database()
    "#;
    
    pub const TABLE_SIZES: &str = r#"
        SELECT 
            schemaname,
            tablename,
            pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename)) AS size
        FROM pg_tables
        WHERE schemaname = 'public'
        ORDER BY pg_total_relation_size(schemaname||'.'||tablename) DESC
    "#;
}

/// Transaction control queries
pub mod transaction {
    pub const SET_ISOLATION_READ_COMMITTED: &str = 
        "SET TRANSACTION ISOLATION LEVEL READ COMMITTED";
    
    pub const SET_ISOLATION_REPEATABLE_READ: &str = 
        "SET TRANSACTION ISOLATION LEVEL REPEATABLE READ";
    
    pub const SET_ISOLATION_SERIALIZABLE: &str = 
        "SET TRANSACTION ISOLATION LEVEL SERIALIZABLE";
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_queries_are_valid_sql() {
        // Basic syntax check - ensures queries have required keywords
        assert!(conversations::CREATE.contains("INSERT"));
        assert!(conversations::GET_WITH_COUNT.contains("SELECT"));
        assert!(messages::INSERT.contains("INSERT"));
        assert!(user_config::UPSERT.contains("ON CONFLICT"));
    }
    
    #[test]
    fn test_queries_use_parameters() {
        // Ensure queries use parameterized statements for safety
        assert!(conversations::CREATE.contains("$1"));
        assert!(messages::INSERT.contains("$1"));
        assert!(user_config::GET.contains("$1"));
    }
}
