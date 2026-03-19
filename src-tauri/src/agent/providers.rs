use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AnthropicRequest {
    model: String,
    max_tokens: u32,
    system: String,
    messages: Vec<ChatMessage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AnthropicResponse {
    content: Vec<AnthropicContent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AnthropicContent {
    text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<ChatMessage>,
    max_tokens: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAIResponse {
    choices: Vec<OpenAIChoice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAIMessage {
    content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OllamaRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OllamaResponse {
    message: OllamaMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OllamaMessage {
    content: String,
}

/// Get the appropriate model for the provider, falling back to defaults
fn resolve_model(provider: &str, model: &str) -> String {
    // If model is empty or belongs to a different provider, use the default
    match provider {
        "anthropic" => {
            if model.is_empty() || model.starts_with("gpt") || model.starts_with("llama") {
                "claude-sonnet-4-6".to_string()
            } else {
                model.to_string()
            }
        }
        "openai" => {
            if model.is_empty() || model.contains("claude") || model.starts_with("llama") {
                "gpt-4o".to_string()
            } else {
                model.to_string()
            }
        }
        "ollama" => {
            if model.is_empty() || model.contains("claude") || model.starts_with("gpt") {
                "llama3.2".to_string()
            } else {
                model.to_string()
            }
        }
        _ => model.to_string(),
    }
}

pub async fn send_to_provider(
    provider: &str,
    api_key: &str,
    model: &str,
    system_prompt: &str,
    messages: &[ChatMessage],
) -> Result<String, String> {
    let resolved_model = resolve_model(provider, model);
    match provider {
        "anthropic" => send_anthropic(api_key, &resolved_model, system_prompt, messages).await,
        "openai" => send_openai(api_key, &resolved_model, system_prompt, messages).await,
        "ollama" => send_ollama(&resolved_model, system_prompt, messages).await,
        _ => Err(format!("Unknown provider: {provider}")),
    }
}

async fn send_anthropic(
    api_key: &str,
    model: &str,
    system_prompt: &str,
    messages: &[ChatMessage],
) -> Result<String, String> {
    if api_key.is_empty() {
        return Err("No API key set. Go to Settings to add your Anthropic API key.".to_string());
    }

    let request = AnthropicRequest {
        model: model.to_string(),
        max_tokens: 1024,
        system: system_prompt.to_string(),
        messages: messages.to_vec(),
    };

    let client = reqwest::Client::new();
    let response = client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("Failed to reach Anthropic: {e}"))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Anthropic API error ({status}): {body}"));
    }

    let result: AnthropicResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse Anthropic response: {e}"))?;

    result
        .content
        .first()
        .map(|c| c.text.clone())
        .ok_or_else(|| "Empty response from Anthropic".to_string())
}

async fn send_openai(
    api_key: &str,
    model: &str,
    system_prompt: &str,
    messages: &[ChatMessage],
) -> Result<String, String> {
    if api_key.is_empty() {
        return Err("No API key set. Go to Settings to add your OpenAI API key.".to_string());
    }

    // Prepend system message for OpenAI format
    let mut full_messages = vec![ChatMessage {
        role: "system".to_string(),
        content: system_prompt.to_string(),
    }];
    full_messages.extend_from_slice(messages);

    let request = OpenAIRequest {
        model: model.to_string(),
        messages: full_messages,
        max_tokens: 1024,
    };

    let client = reqwest::Client::new();
    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .header("Authorization", format!("Bearer {api_key}"))
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("Failed to reach OpenAI: {e}"))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("OpenAI API error ({status}): {body}"));
    }

    let result: OpenAIResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse OpenAI response: {e}"))?;

    result
        .choices
        .first()
        .map(|c| c.message.content.clone())
        .ok_or_else(|| "Empty response from OpenAI".to_string())
}

async fn send_ollama(
    model: &str,
    system_prompt: &str,
    messages: &[ChatMessage],
) -> Result<String, String> {
    let mut full_messages = vec![ChatMessage {
        role: "system".to_string(),
        content: system_prompt.to_string(),
    }];
    full_messages.extend_from_slice(messages);

    let request = OllamaRequest {
        model: model.to_string(),
        messages: full_messages,
        stream: false,
    };

    let client = reqwest::Client::new();
    let response = client
        .post("http://localhost:11434/api/chat")
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("Cannot connect to Ollama. Make sure Ollama is running. ({e})"))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Ollama error ({status}): {body}"));
    }

    let result: OllamaResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse Ollama response: {e}"))?;

    Ok(result.message.content)
}
