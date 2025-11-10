use std::sync::Arc;
use teloxide::prelude::*;

use crate::bot::BotContext;
use crate::bot::services::{ResponseService, MediaService};
use crate::bot::ui::messages;
use crate::core::{ContentPart, UserId};

/// Handle text messages
pub async fn handle_text_message(
    bot: Bot,
    msg: Message,
    ctx: Arc<BotContext>,
) -> ResponseResult<()> {
    let user_id = UserId(msg.from.as_ref().map(|u| u.id.0 as i64).unwrap_or(0));
    
    let text = match msg.text() {
        Some(t) => t.to_string(),
        None => return Ok(()),
    };
    
    // Skip commands
    if text.starts_with('/') {
        return Ok(());
    }
    
    process_user_message(bot, msg, ctx, user_id, vec![ContentPart::Text { text }]).await
}

/// Handle photo messages
pub async fn handle_photo_message(
    bot: Bot,
    msg: Message,
    ctx: Arc<BotContext>,
) -> ResponseResult<()> {
    let user_id = UserId(msg.from.as_ref().map(|u| u.id.0 as i64).unwrap_or(0));
    
    let photo = match msg.photo() {
        Some(photos) => photos.last().unwrap().clone(),
        None => return Ok(()),
    };
    
    let caption = msg.caption().map(|s| s.to_string());
    
    // Download photo
    let file = bot.get_file(photo.file.id).await?;
    let file_data = match MediaService::download_file(&bot, &file.path).await {
        Ok(data) => data,
        Err(e) => {
            log::error!("Failed to download photo: {}", e);
            bot.send_message(msg.chat.id, messages::errors::DOWNLOAD_FAILED).await?;
            return Ok(());
        }
    };
    
    let mut parts = vec![ContentPart::Image {
        data: file_data,
        mime_type: MediaService::photo_mime_type().to_string(),
    }];
    
    if let Some(caption) = caption {
        parts.insert(0, ContentPart::Text { text: caption });
    }
    
    process_user_message(bot, msg, ctx, user_id, parts).await
}

/// Handle video messages
pub async fn handle_video_message(
    bot: Bot,
    msg: Message,
    ctx: Arc<BotContext>,
) -> ResponseResult<()> {
    let user_id = UserId(msg.from.as_ref().map(|u| u.id.0 as i64).unwrap_or(0));
    
    let video = match msg.video() {
        Some(v) => v.clone(),
        None => return Ok(()),
    };
    
    let caption = msg.caption().map(|s| s.to_string());
    
    // Download video
    let file = bot.get_file(video.file.id).await?;
    let file_data = match MediaService::download_file(&bot, &file.path).await {
        Ok(data) => data,
        Err(e) => {
            log::error!("Failed to download video: {}", e);
            bot.send_message(msg.chat.id, messages::errors::DOWNLOAD_FAILED).await?;
            return Ok(());
        }
    };
    
    let mime_type = MediaService::video_mime_type(video.mime_type.as_ref().map(|m| m.as_ref()));
    
    let mut parts = vec![ContentPart::Video {
        data: file_data,
        mime_type,
    }];
    
    if let Some(caption) = caption {
        parts.insert(0, ContentPart::Text { text: caption });
    }
    
    process_user_message(bot, msg, ctx, user_id, parts).await
}

/// Common message processing logic using ResponseService
async fn process_user_message(
    bot: Bot,
    msg: Message,
    ctx: Arc<BotContext>,
    user_id: UserId,
    parts: Vec<ContentPart>,
) -> ResponseResult<()> {
    let response_service = ResponseService::new(ctx);
    
    match response_service.generate_response(&bot, msg.chat.id, user_id, parts).await {
        Ok(_) => Ok(()),
        Err(e) => {
            log::error!("Failed to generate response: {}", e);
            bot.send_message(msg.chat.id, format!("❌ 生成响应失败：{}", e)).await?;
            Ok(())
        }
    }
}
