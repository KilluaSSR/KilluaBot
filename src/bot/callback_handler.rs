use std::sync::Arc;
use teloxide::prelude::*;
use teloxide::types::CallbackQuery;

use crate::bot::BotContext;
use crate::bot::services::{ModelService, ConversationService};
use crate::bot::ui::messages;
use crate::core::{ConversationId, UserId};

/// Handle callback queries from inline keyboards
pub async fn handle_callback(
    bot: Bot,
    query: CallbackQuery,
    ctx: Arc<BotContext>,
) -> ResponseResult<()> {
    let user_id = UserId(query.from.id.0 as i64);
    let query_id = query.id.clone();
    
    let data = match &query.data {
        Some(d) => d.clone(),
        None => {
            bot.answer_callback_query(query_id).await?;
            return Ok(());
        }
    };
    
    // Parse callback data
    let parts: Vec<&str> = data.splitn(2, ':').collect();
    if parts.len() != 2 {
        bot.answer_callback_query(query_id)
            .text("无效的回调数据")
            .await?;
        return Ok(());
    }
    
    let action = parts[0].to_string();
    let param = parts[1].to_string();
    
    match action.as_str() {
        "select_model" => handle_model_selection(bot, query, ctx, user_id, &param).await,
        "select_context" => handle_context_selection(bot, query, ctx, user_id, &param).await,
        "need_token" => handle_need_token(bot, query, ctx, &param).await,
        _ => {
            bot.answer_callback_query(query.id)
                .text("未知的操作")
                .await?;
            Ok(())
        }
    }
}

async fn handle_model_selection(
    bot: Bot,
    query: CallbackQuery,
    ctx: Arc<BotContext>,
    user_id: UserId,
    model_id: &str,
) -> ResponseResult<()> {
    let query_id = query.id.clone();
    let model_service = ModelService::new(ctx);
    
    match model_service.set_current_model(user_id, model_id.to_string()).await {
        Ok(_) => {
            // Update the message to show selection
            if let Some(msg) = query.message {
                if let Some(regular_msg) = msg.regular_message() {
                    bot.edit_message_text(
                        regular_msg.chat.id,
                        regular_msg.id,
                        messages::success::model_selected(model_id),
                    )
                    .await?;
                }
            }
            
            bot.answer_callback_query(query_id)
                .text(format!("已切换到模型：{}", model_id))
                .await?;
        }
        Err(e) => {
            bot.answer_callback_query(query_id)
                .text(format!("切换失败：{}", e))
                .show_alert(true)
                .await?;
        }
    }
    
    Ok(())
}

async fn handle_context_selection(
    bot: Bot,
    query: CallbackQuery,
    ctx: Arc<BotContext>,
    user_id: UserId,
    conv_id_str: &str,
) -> ResponseResult<()> {
    let query_id = query.id.clone();
    let conversation_service = ConversationService::new(ctx);
    
    let conv_id = match conv_id_str.parse::<i64>() {
        Ok(id) => ConversationId(id),
        Err(_) => {
            bot.answer_callback_query(query_id)
                .text("无效的对话 ID")
                .show_alert(true)
                .await?;
            return Ok(());
        }
    };
    
    // Get conversation name
    let conv_name = conversation_service.get_conversation(user_id, conv_id)
        .await
        .map(|opt| opt.map(|c| c.name).unwrap_or_else(|| format!("对话 {}", conv_id.0)))
        .unwrap_or_else(|_| format!("对话 {}", conv_id.0));
    
    match conversation_service.switch_conversation(user_id, conv_id).await {
        Ok(_) => {
            // Update the message
            if let Some(msg) = query.message {
                if let Some(regular_msg) = msg.regular_message() {
                    bot.edit_message_text(
                        regular_msg.chat.id,
                        regular_msg.id,
                        messages::success::context_switched(&conv_name),
                    )
                    .await?;
                }
            }
            
            bot.answer_callback_query(query_id)
                .text(format!("已切换到：{}", conv_name))
                .await?;
        }
        Err(e) => {
            bot.answer_callback_query(query_id)
                .text(format!("切换失败：{}", e))
                .show_alert(true)
                .await?;
        }
    }
    
    Ok(())
}

async fn handle_need_token(
    bot: Bot,
    query: CallbackQuery,
    ctx: Arc<BotContext>,
    provider_name: &str,
) -> ResponseResult<()> {
    let model_service = ModelService::new(ctx);
    let query_id = query.id;
    let env_key = model_service.get_provider_env_key(provider_name);
    
    bot.answer_callback_query(query_id)
        .text(messages::prompts::api_key_required(&env_key))
        .show_alert(true)
        .await?;
    
    Ok(())
}
