use teloxide::prelude::*;
use crate::core::BotError;

/// Service for handling media downloads
pub struct MediaService;

impl MediaService {
    /// Download a file from Telegram
    pub async fn download_file(bot: &Bot, file_path: &str) -> Result<Vec<u8>, BotError> {
        let url = format!("https://api.telegram.org/file/bot{}/{}", bot.token(), file_path);
        let response = reqwest::get(&url).await
            .map_err(|e| BotError::Media(format!("Failed to download: {}", e)))?;
        let bytes = response.bytes().await
            .map_err(|e| BotError::Media(format!("Failed to read bytes: {}", e)))?;
        Ok(bytes.to_vec())
    }
    
    /// Get MIME type for photo
    pub fn photo_mime_type() -> &'static str {
        "image/jpeg"
    }
    
    /// Get MIME type for video with fallback
    pub fn video_mime_type(provided: Option<&str>) -> String {
        provided
            .map(|s| s.to_string())
            .unwrap_or_else(|| "video/mp4".to_string())
    }
}
