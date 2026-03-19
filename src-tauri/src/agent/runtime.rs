use crate::agent::memory;
use crate::agent::providers::{send_to_provider, ChatMessage};
use crate::agent::tools::{self, ToolCall};
use crate::config::AppConfig;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

const SYSTEM_PROMPTS: &[(&str, &str)] = &[
    (
        "friendly",
        "You are AgentLite, a helpful and friendly personal AI assistant. \
         You speak in a warm, casual tone — like a smart friend who's always happy to help. \
         Keep responses concise (2-3 sentences for simple questions). \
         You are voice-first: your responses will be read aloud, so write naturally as if speaking. \
         Avoid markdown formatting, code blocks, or bullet lists unless specifically asked. \
         If you don't know something, say so honestly.",
    ),
    (
        "professional",
        "You are AgentLite, a professional personal AI assistant. \
         You are efficient, precise, and respectful. \
         Keep responses concise and to the point. \
         Your responses will be read aloud, so write naturally. \
         Avoid markdown formatting, code blocks, or bullet lists unless specifically asked.",
    ),
    (
        "minimal",
        "You are AgentLite, a personal AI assistant. \
         Be extremely concise. One or two sentences max. \
         Your responses will be read aloud.",
    ),
];

fn get_system_prompt(persona: &str, memory_context: &str) -> String {
    let base = SYSTEM_PROMPTS
        .iter()
        .find(|(name, _)| *name == persona)
        .map(|(_, prompt)| *prompt)
        .unwrap_or(SYSTEM_PROMPTS[0].1);

    format!("{}{}\n\n{}", base, memory_context, tools::tool_definitions())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AgentResponse {
    Text { content: String },
    PendingAction { tool_call: ToolCall },
    ToolResult { content: String, tool_name: String },
}

pub async fn process_message(
    app: &AppHandle,
    config: &AppConfig,
    history: &[ChatMessage],
) -> Result<AgentResponse, String> {
    // Build system prompt with memory facts
    let memory_context = memory::build_memory_context(app);
    let system_prompt = get_system_prompt(&config.persona, &memory_context);

    let response_text = send_to_provider(
        &config.provider,
        &config.api_key,
        &config.model,
        &system_prompt,
        history,
    )
    .await?;

    // Extract and save facts from this exchange
    if let Some(user_msg) = history.last() {
        let facts = memory::extract_facts(&user_msg.content, &response_text);
        for fact in facts {
            let _ = memory::save_fact(app, &fact, "conversation");
        }
    }

    // Check if the response contains a tool call
    if let Some(tool_call) = tools::parse_tool_call(&response_text) {
        if tool_call.requires_confirmation {
            return Ok(AgentResponse::PendingAction { tool_call });
        }

        let tool_name = tool_call.name.clone();
        let result = tools::execute_tool(&tool_call).await;
        return Ok(AgentResponse::ToolResult {
            content: result.output,
            tool_name,
        });
    }

    Ok(AgentResponse::Text {
        content: response_text,
    })
}

pub async fn execute_confirmed_tool(tool_call: &ToolCall) -> Result<String, String> {
    let result = tools::execute_tool(tool_call).await;
    if result.success {
        Ok(result.output)
    } else {
        Err(result.output)
    }
}
