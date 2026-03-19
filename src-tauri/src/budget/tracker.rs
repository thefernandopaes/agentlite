use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// Cost per 1M tokens for common models (input/output)
fn cost_per_million(model: &str) -> (f64, f64) {
    match model {
        // Anthropic
        m if m.contains("opus") => (15.0, 75.0),
        m if m.contains("sonnet") => (3.0, 15.0),
        m if m.contains("haiku") => (0.25, 1.25),
        // OpenAI
        "gpt-4o" => (2.5, 10.0),
        "gpt-4o-mini" => (0.15, 0.6),
        m if m.starts_with("gpt-4") => (10.0, 30.0),
        m if m.starts_with("gpt-3.5") => (0.5, 1.5),
        // Ollama (local = free)
        _ if model.is_empty() => (3.0, 15.0), // default to sonnet pricing
        _ => (0.0, 0.0), // unknown/local models are free
    }
}

/// Estimate token count from text (rough: ~4 chars per token)
pub fn estimate_tokens(text: &str) -> u64 {
    (text.len() as u64 + 3) / 4
}

/// Calculate cost in USD for a given model and token counts
pub fn calculate_cost(model: &str, input_tokens: u64, output_tokens: u64) -> f64 {
    let (input_cost, output_cost) = cost_per_million(model);
    (input_tokens as f64 * input_cost / 1_000_000.0)
        + (output_tokens as f64 * output_cost / 1_000_000.0)
}

fn db_path(app: &AppHandle) -> PathBuf {
    let data_dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    data_dir.join("agentlite.db")
}

/// Record a budget entry in SQLite
pub fn record_usage(
    app: &AppHandle,
    model: &str,
    input_tokens: u64,
    output_tokens: u64,
    cost_usd: f64,
) -> Result<(), String> {
    let path = db_path(app);
    let conn = Connection::open(&path).map_err(|e| format!("DB error: {e}"))?;

    let id = uuid_v4();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    conn.execute(
        "INSERT INTO budget_entries (id, conversation_id, tokens_input, tokens_output, cost_usd, model, timestamp)
         VALUES (?1, NULL, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![id, input_tokens, output_tokens, cost_usd, model, timestamp],
    )
    .map_err(|e| format!("Failed to record budget entry: {e}"))?;

    Ok(())
}

/// Get total spend for the current week (since Monday 00:00 UTC)
pub fn get_weekly_spend(app: &AppHandle) -> Result<f64, String> {
    let path = db_path(app);
    let conn = Connection::open(&path).map_err(|e| format!("DB error: {e}"))?;

    let week_start = current_week_start_timestamp();

    let total: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(cost_usd), 0.0) FROM budget_entries WHERE timestamp >= ?1",
            rusqlite::params![week_start],
            |row| row.get(0),
        )
        .map_err(|e| format!("Failed to query budget: {e}"))?;

    Ok(total)
}

/// Get recent budget entries for the dashboard
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetEntry {
    pub id: String,
    pub tokens_input: u64,
    pub tokens_output: u64,
    pub cost_usd: f64,
    pub model: String,
    pub timestamp: i64,
}

pub fn get_recent_entries(app: &AppHandle, limit: u32) -> Result<Vec<BudgetEntry>, String> {
    let path = db_path(app);
    let conn = Connection::open(&path).map_err(|e| format!("DB error: {e}"))?;

    let mut stmt = conn
        .prepare(
            "SELECT id, tokens_input, tokens_output, cost_usd, model, timestamp
             FROM budget_entries ORDER BY timestamp DESC LIMIT ?1",
        )
        .map_err(|e| format!("Query error: {e}"))?;

    let entries = stmt
        .query_map(rusqlite::params![limit], |row| {
            Ok(BudgetEntry {
                id: row.get(0)?,
                tokens_input: row.get::<_, i64>(1)? as u64,
                tokens_output: row.get::<_, i64>(2)? as u64,
                cost_usd: row.get(3)?,
                model: row.get(4)?,
                timestamp: row.get(5)?,
            })
        })
        .map_err(|e| format!("Query error: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(entries)
}

/// Get the start of the current week (Monday 00:00 UTC) as unix timestamp
fn current_week_start_timestamp() -> i64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    // Calculate days since Monday (Monday = 0)
    let days_since_epoch = now / 86400;
    // Jan 1 1970 was a Thursday (day 3 in 0=Mon format)
    let day_of_week = (days_since_epoch + 3) % 7; // 0 = Monday
    let monday = now - (day_of_week * 86400) - (now % 86400);
    monday
}

fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{:032x}", t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estimate_tokens() {
        assert_eq!(estimate_tokens("hello"), 2); // 5 chars → (5+3)/4 = 2
        assert_eq!(estimate_tokens(""), 0); // (0+3)/4 = 0
        assert_eq!(estimate_tokens("hello world test"), 4); // 16 chars → (16+3)/4 = 4
    }

    #[test]
    fn test_calculate_cost() {
        // Sonnet: $3/M input, $15/M output
        let cost = calculate_cost("claude-sonnet-4-6", 1000, 500);
        assert!((cost - 0.0105).abs() < 0.0001); // 1000*3/1M + 500*15/1M = 0.003 + 0.0075
    }

    #[test]
    fn test_ollama_free() {
        let cost = calculate_cost("llama3.2", 10000, 5000);
        assert_eq!(cost, 0.0);
    }
}
