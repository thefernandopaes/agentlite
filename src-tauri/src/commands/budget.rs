use crate::budget::tracker;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetSummary {
    pub spent_usd: f64,
    pub limit_usd: f64,
    pub percentage: f64,
    pub recent_entries: Vec<tracker::BudgetEntry>,
}

#[tauri::command]
pub async fn get_budget_summary(app: AppHandle) -> Result<BudgetSummary, String> {
    let config = crate::config::AppConfig::load(&app).unwrap_or_default();
    let spent = tracker::get_weekly_spend(&app)?;
    let limit = config.budget_weekly_usd as f64;
    let percentage = if limit > 0.0 { spent / limit } else { 0.0 };
    let recent_entries = tracker::get_recent_entries(&app, 20)?;

    Ok(BudgetSummary {
        spent_usd: spent,
        limit_usd: limit,
        percentage,
        recent_entries,
    })
}
