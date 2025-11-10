use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};
use crate::core::ModelInfo;
use crate::core::ConversationInfo;

/// Build model selection keyboard
pub fn build_model_keyboard(models: Vec<ModelInfo>) -> InlineKeyboardMarkup {
    let mut buttons = Vec::new();
    let mut row = Vec::new();
    
    for model in models {
        row.push(InlineKeyboardButton::callback(
            &model.name,
            format!("select_model:{}", model.id),
        ));
        
        if row.len() >= 2 {
            buttons.push(row);
            row = Vec::new();
        }
    }
    
    if !row.is_empty() {
        buttons.push(row);
    }
    
    InlineKeyboardMarkup::new(buttons)
}

/// Build provider keyboard with API key status
pub fn build_provider_keyboard(provider_name: &str, display_name: &str, has_key: bool) -> Vec<InlineKeyboardButton> {
    if has_key {
        vec![]
    } else {
        vec![InlineKeyboardButton::callback(
            format!("❌ {} (未配置 API Key)", display_name),
            format!("need_token:{}", provider_name),
        )]
    }
}

/// Build conversation selection keyboard
pub fn build_conversation_keyboard(conversations: &[ConversationInfo]) -> InlineKeyboardMarkup {
    let buttons: Vec<Vec<InlineKeyboardButton>> = conversations
        .iter()
        .map(|conv| {
            vec![InlineKeyboardButton::callback(
                format!("{} ({} 条消息)", conv.name, conv.message_count),
                format!("select_context:{}", conv.id.0),
            )]
        })
        .collect();
    
    InlineKeyboardMarkup::new(buttons)
}
