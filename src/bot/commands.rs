use std::sync::Arc;
use teloxide::prelude::*;

use crate::core::{ConfigStorage, ConversationStorage, UserId};
use crate::providers::ProviderRegistry;
use super::services::{ConversationService, ModelService};
use super::ui::{WELCOME_MESSAGE, messages, keyboards};

pub struct BotContext {
    pub storage: Arc<dyn ConversationStorage>,
    pub config: Arc<dyn ConfigStorage>,
    pub registry: Arc<ProviderRegistry>,
}

/// Handle /start command
pub async fn handle_start(bot: Bot, msg: Message) -> ResponseResult<()> {
    bot.send_message(msg.chat.id, WELCOME_MESSAGE).await?;
    Ok(())
}

/// Handle /chat command
pub async fn handle_chat(bot: Bot, msg: Message, ctx: Arc<BotContext>) -> ResponseResult<()> {
    let user_id = UserId(msg.from.as_ref().map(|u| u.id.0 as i64).unwrap_or(0));
    let model_service = ModelService::new(ctx);
    
    match model_service.get_current_model(user_id).await {
        Ok(Some(_)) => {
            bot.send_message(msg.chat.id, messages::success::CHAT_READY).await?;
        }
        Ok(None) => {
            bot.send_message(msg.chat.id, messages::errors::NO_MODEL_SELECTED).await?;
        }
        Err(e) => {
            bot.send_message(msg.chat.id, format!("❌ 错误：{}", e)).await?;
        }
    }
    
    Ok(())
}

/// Handle /switch_model command
pub async fn handle_switch_model(bot: Bot, msg: Message, ctx: Arc<BotContext>) -> ResponseResult<()> {
    let model_service = ModelService::new(ctx);
    
    // Get all available models
    match model_service.list_available_models().await {
        Ok(models) if !models.is_empty() => {
            let keyboard = keyboards::build_model_keyboard(models);
            bot.send_message(msg.chat.id, messages::prompts::SELECT_MODEL)
                .reply_markup(keyboard)
                .await?;
        }
        Ok(_) => {
            bot.send_message(msg.chat.id, messages::errors::NO_MODELS_AVAILABLE).await?;
        }
        Err(e) => {
            bot.send_message(msg.chat.id, format!("❌ 错误：{}", e)).await?;
        }
    }
    
    Ok(())
}

/// Handle /switch_context command
pub async fn handle_switch_context(bot: Bot, msg: Message, ctx: Arc<BotContext>) -> ResponseResult<()> {
    let user_id = UserId(msg.from.as_ref().map(|u| u.id.0 as i64).unwrap_or(0));
    let conversation_service = ConversationService::new(ctx);
    
    match conversation_service.list_conversations(user_id).await {
        Ok(conversations) if !conversations.is_empty() => {
            let keyboard = keyboards::build_conversation_keyboard(&conversations);
            bot.send_message(msg.chat.id, messages::prompts::SELECT_CONTEXT)
                .reply_markup(keyboard)
                .await?;
        }
        Ok(_) => {
            bot.send_message(msg.chat.id, messages::errors::NO_CONVERSATIONS).await?;
        }
        Err(e) => {
            bot.send_message(msg.chat.id, format!("❌ 获取对话列表失败：{}", e)).await?;
        }
    }
    
    Ok(())
}

/// Handle /list_contexts command
pub async fn handle_list_contexts(bot: Bot, msg: Message, ctx: Arc<BotContext>) -> ResponseResult<()> {
    let user_id = UserId(msg.from.as_ref().map(|u| u.id.0 as i64).unwrap_or(0));
    let conversation_service = ConversationService::new(ctx);
    
    match conversation_service.list_conversations(user_id).await {
        Ok(conversations) => {
            let text = messages::format_conversation_list(&conversations);
            bot.send_message(msg.chat.id, text).await?;
        }
        Err(e) => {
            bot.send_message(msg.chat.id, format!("❌ 获取对话列表失败：{}", e)).await?;
        }
    }
    
    Ok(())
}

/// Handle /new_context command
pub async fn handle_new_context(bot: Bot, msg: Message, ctx: Arc<BotContext>) -> ResponseResult<()> {
    let user_id = UserId(msg.from.as_ref().map(|u| u.id.0 as i64).unwrap_or(0));
    let conversation_service = ConversationService::new(ctx);
    
    let name = msg.text()
        .and_then(|text| text.split_whitespace().nth(1))
        .unwrap_or("未命名对话");
    
    match conversation_service.create_conversation(user_id, name.to_string()).await {
        Ok(conv_id) => {
            bot.send_message(msg.chat.id, messages::success::context_created(name, conv_id.0)).await?;
        }
        Err(e) => {
            bot.send_message(msg.chat.id, format!("❌ 创建对话失败：{}", e)).await?;
        }
    }
    
    Ok(())
}

/// Handle /providers command - show configured providers
pub async fn handle_providers(bot: Bot, msg: Message, ctx: Arc<BotContext>) -> ResponseResult<()> {
    let model_service = ModelService::new(ctx);
    let providers = model_service.list_providers();
    
    let text = messages::format_provider_list(
        providers,
        |name| model_service.has_provider_key(name)
    );
    
    bot.send_message(msg.chat.id, text).await?;
    Ok(())
}
