use crate::core::ModelInfo;

/// Get the full list of Gemini models
pub fn list_models() -> Vec<ModelInfo> {
    let mut models = Vec::new();
    models.extend(text_models());
    models.extend(image_models());
    models.extend(video_models());
    models
}

/// Text and multimodal understanding models
fn text_models() -> Vec<ModelInfo> {
    vec![
        create_model(
            "gemini-2.5-flash",
            "Gemini 2.5 Flash",
            "最均衡的模型，处理速度快，性能好",
            true,
            true,
            Some(1_000_000),
        ),
        create_model(
            "gemini-2.5-pro",
            "Gemini 2.5 Pro",
            "最强大的思考型模型，具备复杂推理能力",
            true,
            true,
            Some(2_000_000),
        ),
        create_model(
            "gemini-1.5-flash",
            "Gemini 1.5 Flash",
            "快速且高效的模型",
            true,
            true,
            Some(1_000_000),
        ),
        create_model(
            "gemini-1.5-pro",
            "Gemini 1.5 Pro",
            "强大的多模态模型",
            true,
            true,
            Some(2_000_000),
        ),
    ]
}

/// Image generation models
fn image_models() -> Vec<ModelInfo> {
    vec![create_model(
        "gemini-2.5-flash-image",
        "Gemini 2.5 Flash Image",
        "高效且精准的图片生成模型(Nano Banana)",
        false,
        false,
        None,
    )]
}

/// Video generation models
fn video_models() -> Vec<ModelInfo> {
    vec![
        create_model(
            "veo-3.1-generate-preview",
            "Veo 3.1 (Preview)",
            "最先进的视频生成模型，支持原生音频，8秒720p/1080p视频",
            false,
            false,
            None,
        ),
        create_model(
            "veo-3.1-fast-generate-preview",
            "Veo 3.1 Fast (Preview)",
            "快速视频生成模型，优化速度和业务用例",
            false,
            false,
            None,
        ),
        create_model(
            "veo-3.0-generate-001",
            "Veo 3",
            "视频生成模型，支持原生音频",
            false,
            false,
            None,
        ),
        create_model(
            "veo-3.0-fast-generate-001",
            "Veo 3 Fast",
            "快速视频生成，适合编程后端服务和快速内容制作",
            false,
            false,
            None,
        ),
    ]
}

/// Helper to create a ModelInfo
fn create_model(
    id: &str,
    name: &str,
    desc: &str,
    vision: bool,
    video: bool,
    context: Option<usize>,
) -> ModelInfo {
    ModelInfo {
        id: id.to_string(),
        name: name.to_string(),
        provider: "gemini".to_string(),
        description: Some(desc.to_string()),
        supports_vision: vision,
        supports_video: video,
        context_window: context,
    }
}

/// Check if a model ID is supported
pub fn supports_model(model_id: &str) -> bool {
    model_id.starts_with("gemini-") || model_id.starts_with("veo-")
}
