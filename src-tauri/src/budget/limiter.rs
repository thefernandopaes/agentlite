use crate::budget::tracker;
use tauri::AppHandle;

/// Budget check result
pub enum BudgetStatus {
    /// Under budget, proceed normally
    Ok,
    /// Over 50% — add a subtle mention
    Warning50,
    /// Over 75% — explicit warning
    Warning75,
    /// Over 90% — strong warning, suggest cheaper model
    Warning90,
    /// At or over 100% — refuse the request
    Exceeded,
}

/// Check budget status before making an LLM call
pub fn check_budget(app: &AppHandle, weekly_limit_usd: f32) -> Result<BudgetStatus, String> {
    if weekly_limit_usd <= 0.0 {
        return Ok(BudgetStatus::Ok); // No limit set
    }

    let spent = tracker::get_weekly_spend(app)?;
    let limit = weekly_limit_usd as f64;
    let pct = spent / limit;

    if pct >= 1.0 {
        Ok(BudgetStatus::Exceeded)
    } else if pct >= 0.9 {
        Ok(BudgetStatus::Warning90)
    } else if pct >= 0.75 {
        Ok(BudgetStatus::Warning75)
    } else if pct >= 0.5 {
        Ok(BudgetStatus::Warning50)
    } else {
        Ok(BudgetStatus::Ok)
    }
}

/// Get a voice-friendly warning message based on budget status
pub fn budget_warning_message(status: &BudgetStatus, spent: f64, limit: f64) -> Option<String> {
    match status {
        BudgetStatus::Ok => None,
        BudgetStatus::Warning50 => Some(format!(
            "By the way, you've used about half your weekly budget (${:.2} of ${:.2}).",
            spent, limit
        )),
        BudgetStatus::Warning75 => Some(format!(
            "Heads up — you've used about 75% of your weekly budget (${:.2} of ${:.2}). I'll keep being helpful, but let me know if you'd like shorter answers to save costs.",
            spent, limit
        )),
        BudgetStatus::Warning90 => Some(format!(
            "Important: you've used about 90% of your weekly budget (${:.2} of ${:.2}). You might want to switch to a cheaper model or shorter conversations.",
            spent, limit
        )),
        BudgetStatus::Exceeded => Some(format!(
            "I'm sorry, you've reached your weekly budget limit of ${:.2}. Your budget resets next Monday. You can increase your limit in Settings, or switch to a free local model like Ollama.",
            limit
        )),
    }
}
