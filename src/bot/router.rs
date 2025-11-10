use std::sync::Arc;
use teloxide::prelude::*;
use teloxide::dispatching::{UpdateHandler, UpdateFilterExt};
use teloxide::RequestError;

use super::{
    BotContext,
    handle_start, handle_chat, handle_switch_model, handle_switch_context,
    handle_list_contexts, handle_new_context, handle_providers,
    handle_text_message, handle_photo_message, handle_video_message,
    handle_callback,
};

/// Build the main dispatcher handler with all routes
pub fn build_handler(ctx: Arc<BotContext>) -> UpdateHandler<RequestError> {
    // Command filter closure
    let is_cmd = |cmd: &'static str| {
        move |msg: Message| {
            msg.text()
                .map(|text| text.starts_with(cmd))
                .unwrap_or(false)
        }
    };

    dptree::entry()
        .branch(
            Update::filter_message()
                // /start - no context needed
                .branch(
                    dptree::filter(is_cmd("/start"))
                        .endpoint(handle_start)
                )
                // /chat
                .branch(
                    dptree::filter(is_cmd("/chat"))
                        .endpoint({
                            let ctx = ctx.clone();
                            move |bot: Bot, msg: Message| {
                                let ctx = ctx.clone();
                                async move { handle_chat(bot, msg, ctx).await }
                            }
                        })
                )
                // /switch_model
                .branch(
                    dptree::filter(is_cmd("/switch_model"))
                        .endpoint({
                            let ctx = ctx.clone();
                            move |bot: Bot, msg: Message| {
                                let ctx = ctx.clone();
                                async move { handle_switch_model(bot, msg, ctx).await }
                            }
                        })
                )
                // /switch_context
                .branch(
                    dptree::filter(is_cmd("/switch_context"))
                        .endpoint({
                            let ctx = ctx.clone();
                            move |bot: Bot, msg: Message| {
                                let ctx = ctx.clone();
                                async move { handle_switch_context(bot, msg, ctx).await }
                            }
                        })
                )
                // /list_contexts
                .branch(
                    dptree::filter(is_cmd("/list_contexts"))
                        .endpoint({
                            let ctx = ctx.clone();
                            move |bot: Bot, msg: Message| {
                                let ctx = ctx.clone();
                                async move { handle_list_contexts(bot, msg, ctx).await }
                            }
                        })
                )
                // /new_context
                .branch(
                    dptree::filter(is_cmd("/new_context"))
                        .endpoint({
                            let ctx = ctx.clone();
                            move |bot: Bot, msg: Message| {
                                let ctx = ctx.clone();
                                async move { handle_new_context(bot, msg, ctx).await }
                            }
                        })
                )
                // /providers
                .branch(
                    dptree::filter(is_cmd("/providers"))
                        .endpoint({
                            let ctx = ctx.clone();
                            move |bot: Bot, msg: Message| {
                                let ctx = ctx.clone();
                                async move { handle_providers(bot, msg, ctx).await }
                            }
                        })
                )
                // Photo messages
                .branch(
                    dptree::filter(|msg: Message| msg.photo().is_some())
                        .endpoint({
                            let ctx = ctx.clone();
                            move |bot: Bot, msg: Message| {
                                let ctx = ctx.clone();
                                async move { handle_photo_message(bot, msg, ctx).await }
                            }
                        })
                )
                // Video messages
                .branch(
                    dptree::filter(|msg: Message| msg.video().is_some())
                        .endpoint({
                            let ctx = ctx.clone();
                            move |bot: Bot, msg: Message| {
                                let ctx = ctx.clone();
                                async move { handle_video_message(bot, msg, ctx).await }
                            }
                        })
                )
                // Text messages (fallback)
                .branch(
                    dptree::filter(|msg: Message| msg.text().is_some())
                        .endpoint({
                            let ctx = ctx.clone();
                            move |bot: Bot, msg: Message| {
                                let ctx = ctx.clone();
                                async move { handle_text_message(bot, msg, ctx).await }
                            }
                        })
                ),
        )
        // Callback queries
        .branch(
            Update::filter_callback_query()
                .endpoint(move |bot: Bot, query: CallbackQuery| {
                    let ctx = ctx.clone();
                    async move { handle_callback(bot, query, ctx).await }
                })
        )
}
