use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryFact {
    pub id: String,
    pub fact: String,
    pub source: String,
    pub created_at: i64,
}

fn db_path(app: &AppHandle) -> PathBuf {
    let data_dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    data_dir.join("agentlite.db")
}

/// Get all stored memory facts
pub fn get_all_facts(app: &AppHandle) -> Result<Vec<MemoryFact>, String> {
    let path = db_path(app);
    let conn = Connection::open(&path).map_err(|e| format!("DB error: {e}"))?;

    let mut stmt = conn
        .prepare("SELECT id, fact, source, created_at FROM memory_facts ORDER BY created_at DESC")
        .map_err(|e| format!("Query error: {e}"))?;

    let facts = stmt
        .query_map([], |row| {
            Ok(MemoryFact {
                id: row.get(0)?,
                fact: row.get(1)?,
                source: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                created_at: row.get(3)?,
            })
        })
        .map_err(|e| format!("Query error: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(facts)
}

/// Save a new fact
pub fn save_fact(app: &AppHandle, fact: &str, source: &str) -> Result<MemoryFact, String> {
    let path = db_path(app);
    let conn = Connection::open(&path).map_err(|e| format!("DB error: {e}"))?;

    let id = generate_id();
    let timestamp = now_timestamp();

    conn.execute(
        "INSERT INTO memory_facts (id, fact, source, created_at) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![id, fact, source, timestamp],
    )
    .map_err(|e| format!("Failed to save fact: {e}"))?;

    Ok(MemoryFact {
        id,
        fact: fact.to_string(),
        source: source.to_string(),
        created_at: timestamp,
    })
}

/// Delete a specific fact
pub fn delete_fact(app: &AppHandle, id: &str) -> Result<(), String> {
    let path = db_path(app);
    let conn = Connection::open(&path).map_err(|e| format!("DB error: {e}"))?;

    conn.execute("DELETE FROM memory_facts WHERE id = ?1", rusqlite::params![id])
        .map_err(|e| format!("Failed to delete fact: {e}"))?;

    Ok(())
}

/// Delete all facts
pub fn delete_all_facts(app: &AppHandle) -> Result<(), String> {
    let path = db_path(app);
    let conn = Connection::open(&path).map_err(|e| format!("DB error: {e}"))?;

    conn.execute("DELETE FROM memory_facts", [])
        .map_err(|e| format!("Failed to delete facts: {e}"))?;

    Ok(())
}

/// Build a memory context string to inject into the system prompt
pub fn build_memory_context(app: &AppHandle) -> String {
    let facts = get_all_facts(app).unwrap_or_default();

    if facts.is_empty() {
        return String::new();
    }

    let mut context = String::from(
        "\n\nYou remember the following facts about the user. Use them naturally in conversation, but don't repeat them unless relevant:\n",
    );

    for fact in &facts {
        context.push_str(&format!("- {}\n", fact.fact));
    }

    context
}

/// Extract facts from a conversation exchange.
/// Returns a list of facts that should be remembered.
/// This uses simple heuristic extraction (no LLM call needed).
pub fn extract_facts(user_message: &str, _assistant_response: &str) -> Vec<String> {
    let mut facts = Vec::new();
    let lower = user_message.to_lowercase();

    // Pattern: "my name is X" / "I'm X" / "call me X"
    if let Some(name) = extract_after_pattern(&lower, "my name is ") {
        facts.push(format!("User's name is {}", capitalize(&name)));
    } else if let Some(name) = extract_after_pattern(&lower, "call me ") {
        facts.push(format!("User prefers to be called {}", capitalize(&name)));
    }

    // Pattern: "I live in X" / "I'm from X"
    if let Some(location) = extract_after_pattern(&lower, "i live in ") {
        facts.push(format!("User lives in {}", capitalize(&location)));
    } else if let Some(location) = extract_after_pattern(&lower, "i'm from ") {
        facts.push(format!("User is from {}", capitalize(&location)));
    }

    // Pattern: "I work as X" / "I'm a X" (job)
    if let Some(job) = extract_after_pattern(&lower, "i work as ") {
        facts.push(format!("User works as {}", job));
    } else if let Some(job) = extract_after_pattern(&lower, "my job is ") {
        facts.push(format!("User's job is {}", job));
    }

    // Pattern: "I like X" / "I love X"
    if let Some(thing) = extract_after_pattern(&lower, "i love ") {
        facts.push(format!("User loves {}", thing));
    }

    // Pattern: "my birthday is X"
    if let Some(date) = extract_after_pattern(&lower, "my birthday is ") {
        facts.push(format!("User's birthday is {}", date));
    }

    // Pattern: "remember that X"
    if let Some(fact) = extract_after_pattern(&lower, "remember that ") {
        facts.push(capitalize(&fact));
    } else if let Some(fact) = extract_after_pattern(&lower, "remember ") {
        facts.push(capitalize(&fact));
    }

    facts
}

fn extract_after_pattern(text: &str, pattern: &str) -> Option<String> {
    let idx = text.find(pattern)?;
    let rest = &text[idx + pattern.len()..];
    // Take until period, comma, exclamation, or end
    let end = rest
        .find(|c: char| matches!(c, '.' | ',' | '!' | '?'))
        .unwrap_or(rest.len());
    let extracted = rest[..end].trim();
    if extracted.is_empty() {
        None
    } else {
        Some(extracted.to_string())
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(c) => c.to_uppercase().to_string() + chars.as_str(),
    }
}

fn generate_id() -> String {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("mem_{:032x}", t)
}

fn now_timestamp() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_name() {
        let facts = extract_facts("My name is Carlos", "Nice to meet you, Carlos!");
        assert_eq!(facts.len(), 1);
        assert!(facts[0].contains("Carlos"));
    }

    #[test]
    fn test_extract_location() {
        let facts = extract_facts("I live in Naples, Italy", "Naples is beautiful!");
        assert_eq!(facts.len(), 1);
        assert!(facts[0].contains("Naples"));
    }

    #[test]
    fn test_extract_remember() {
        let facts = extract_facts("Remember that I'm allergic to peanuts", "Got it!");
        assert_eq!(facts.len(), 1);
        assert!(facts[0].contains("allergic to peanuts"));
    }

    #[test]
    fn test_no_facts() {
        let facts = extract_facts("What's the weather?", "It's sunny.");
        assert!(facts.is_empty());
    }

    #[test]
    fn test_multiple_facts() {
        let facts = extract_facts("My name is Ana. I live in Lisbon", "Hello Ana!");
        assert_eq!(facts.len(), 2);
    }
}
