use crate::agent::providers::ChatMessage;
use crate::agent::runtime::{self, AgentResponse};
use crate::agent::tools::ToolCall;
use crate::budget::{limiter, tracker};
use crate::config::AppConfig;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{AppHandle, State};

pub struct AgentState {
    pub history: Mutex<Vec<ChatMessage>>,
    pub pending_action: Mutex<Option<ToolCall>>,
}

impl Default for AgentState {
    fn default() -> Self {
        Self {
            history: Mutex::new(Vec::new()),
            pending_action: Mutex::new(None),
        }
    }
}

/// Response sent to the frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum FrontendResponse {
    /// Normal text response
    Text { content: String },
    /// Tool executed, here's the result
    ToolResult { content: String, tool_name: String },
    /// Action needs user confirmation
    PendingAction {
        description: String,
        tool_name: String,
    },
}

#[tauri::command]
pub async fn send_message(
    app: AppHandle,
    message: String,
    state: State<'_, AgentState>,
) -> Result<FrontendResponse, String> {
    let config = AppConfig::load(&app).unwrap_or_default();

    // Budget check before LLM call
    let budget_status = limiter::check_budget(&app, config.budget_weekly_usd)?;
    let spent = tracker::get_weekly_spend(&app).unwrap_or(0.0);
    let limit = config.budget_weekly_usd as f64;

    if let limiter::BudgetStatus::Exceeded = budget_status {
        let msg = limiter::budget_warning_message(&budget_status, spent, limit)
            .unwrap_or_else(|| "Budget limit reached.".to_string());
        return Ok(FrontendResponse::Text { content: msg });
    }

    // Add user message to history
    let history_snapshot = {
        let mut history = state.history.lock().map_err(|e| e.to_string())?;
        history.push(ChatMessage {
            role: "user".to_string(),
            content: message.clone(),
        });
        history.clone()
    };

    let response = runtime::process_message(&app, &config, &history_snapshot).await?;

    // Estimate tokens and record budget usage
    let input_tokens: u64 = history_snapshot.iter().map(|m| tracker::estimate_tokens(&m.content)).sum();

    match response {
        AgentResponse::Text { content } => {
            let output_tokens = tracker::estimate_tokens(&content);
            let model = &config.model;
            let cost = tracker::calculate_cost(model, input_tokens, output_tokens);
            let _ = tracker::record_usage(&app, model, input_tokens, output_tokens, cost);

            // Append budget warning if needed
            let final_content = if let Some(warning) = limiter::budget_warning_message(&budget_status, spent + cost, limit) {
                format!("{content}\n\n{warning}")
            } else {
                content
            };

            let mut history = state.history.lock().map_err(|e| e.to_string())?;
            history.push(ChatMessage {
                role: "assistant".to_string(),
                content: final_content.clone(),
            });
            Ok(FrontendResponse::Text { content: final_content })
        }
        AgentResponse::ToolResult { content, tool_name } => {
            let output_tokens = tracker::estimate_tokens(&content);
            let cost = tracker::calculate_cost(&config.model, input_tokens, output_tokens);
            let _ = tracker::record_usage(&app, &config.model, input_tokens, output_tokens, cost);

            let mut history = state.history.lock().map_err(|e| e.to_string())?;
            history.push(ChatMessage {
                role: "assistant".to_string(),
                content: content.clone(),
            });
            Ok(FrontendResponse::ToolResult {
                content,
                tool_name,
            })
        }
        AgentResponse::PendingAction { tool_call } => {
            let description = tool_call.description.clone();
            let tool_name = tool_call.name.clone();

            let mut pending = state.pending_action.lock().map_err(|e| e.to_string())?;
            *pending = Some(tool_call);

            Ok(FrontendResponse::PendingAction {
                description,
                tool_name,
            })
        }
    }
}

#[tauri::command]
pub async fn approve_action(state: State<'_, AgentState>) -> Result<FrontendResponse, String> {
    let tool_call = {
        let mut pending = state.pending_action.lock().map_err(|e| e.to_string())?;
        pending.take().ok_or("No pending action to approve.")?
    };

    let result = runtime::execute_confirmed_tool(&tool_call).await?;

    let mut history = state.history.lock().map_err(|e| e.to_string())?;
    history.push(ChatMessage {
        role: "assistant".to_string(),
        content: result.clone(),
    });

    Ok(FrontendResponse::ToolResult {
        content: result,
        tool_name: tool_call.name,
    })
}

#[tauri::command]
pub async fn deny_action(state: State<'_, AgentState>) -> Result<String, String> {
    let mut pending = state.pending_action.lock().map_err(|e| e.to_string())?;
    if pending.is_some() {
        *pending = None;
        Ok("Action cancelled.".to_string())
    } else {
        Ok("No pending action.".to_string())
    }
}

#[tauri::command]
pub async fn clear_history(state: State<'_, AgentState>) -> Result<(), String> {
    let mut history = state.history.lock().map_err(|e| e.to_string())?;
    history.clear();
    Ok(())
}
