use crate::core::ConversationInfo;

/// Welcome message for /start command
pub const WELCOME_MESSAGE: &str = r#"
👋 欢迎使用 KilluaBot！

🤖 支持的功能：
• 与 AI 模型对话（文字、图片、视频）
• 切换不同的模型
• 管理多个对话上下文
• 流式响应输出

📝 可用命令：
/start - 显示此帮助信息
/chat - 开始新的对话
/switch_model - 切换使用的模型
/switch_context - 切换对话上下文
/list_contexts - 列出所有对话上下文
/new_context <name> - 创建新的对话上下文
/providers - 查看已配置的提供商
"#;

/// Format conversation list for display
pub fn format_conversation_list(conversations: &[ConversationInfo]) -> String {
    if conversations.is_empty() {
        return "📝 您还没有任何对话上下文。".to_string();
    }
    
    let mut text = String::from("📚 您的对话上下文列表：\n\n");
    
    for conv in conversations {
        let created = chrono::DateTime::from_timestamp(conv.created_at, 0)
            .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "Unknown".to_string());
        
        text.push_str(&format!(
            "• {} (ID: {})\n  消息数：{} | 创建时间：{}\n\n",
            conv.name, conv.id.0, conv.message_count, created
        ));
    }
    
    text
}

/// Format provider list with status
pub fn format_provider_list(providers: Vec<(&str, &str)>, has_key: impl Fn(&str) -> bool) -> String {
    if providers.is_empty() {
        return "❌ 没有注册的模型提供商。".to_string();
    }
    
    let mut text = String::from("🤖 已注册的模型提供商：\n\n");
    
    for (provider_name, display_name) in providers {
        let env_key = format!("{}_API_KEY", provider_name.to_uppercase());
        let status = if has_key(provider_name) {
            "✅ 已配置"
        } else {
            "❌ 未配置"
        };
        
        text.push_str(&format!(
            "• {} ({})\n  环境变量：{}\n  状态：{}\n\n",
            display_name, provider_name, env_key, status
        ));
    }
    
    text.push_str("\n💡 提示：在 .env 文件或环境变量中设置 API Key");
    text
}

/// Error messages
pub mod errors {
    pub const NO_MODEL_SELECTED: &str = "⚠️ 请先使用 /switch_model 选择一个模型。";
    pub const NO_MODELS_AVAILABLE: &str = "⚠️ 没有可用的模型。请在环境变量中设置 API Key。\n\n例如：GEMINI_API_KEY=your_key";
    pub const NO_PROVIDERS: &str = "❌ 没有可用的模型提供商。";
    pub const NO_CONVERSATIONS: &str = "📝 您还没有任何对话上下文。使用 /new_context <名称> 创建一个新的上下文。";
    pub const DOWNLOAD_FAILED: &str = "❌ 下载文件失败";
    pub const EMPTY_RESPONSE: &str = "❌ 收到空响应。";
}

/// Success messages
pub mod success {
    pub const CHAT_READY: &str = "💬 对话已准备就绪！请直接发送消息开始交流。";
    pub const THINKING: &str = "💭 正在思考...";
    
    pub fn context_created(name: &str, id: i64) -> String {
        format!("✅ 已创建新的对话上下文：{} (ID: {})", name, id)
    }
    
    pub fn context_switched(name: &str) -> String {
        format!("✅ 已切换到对话：{}", name)
    }
    
    pub fn model_selected(model_name: &str) -> String {
        format!("✅ 已选择模型：{}", model_name)
    }
}

/// Prompt messages
pub mod prompts {
    pub const SELECT_MODEL: &str = "请选择要使用的模型：";
    pub const SELECT_CONTEXT: &str = "请选择要切换到的对话上下文：";
    
    pub fn api_key_required(env_key: &str) -> String {
        format!("⚠️ 请先在环境变量中设置 API Key：\n\n{}", env_key)
    }
}
