use serde::{Deserialize, Serialize};

/// Result of executing a tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub tool_name: String,
    pub success: bool,
    pub output: String,
}

/// A parsed tool call from the LLM response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub name: String,
    pub args: serde_json::Value,
    pub requires_confirmation: bool,
    pub description: String, // human-readable description for voice confirmation
}

/// Tool definitions for the system prompt
pub fn tool_definitions() -> &'static str {
    r#"You have access to the following tools. To use a tool, respond with a JSON block in this exact format:

```tool
{"name": "tool_name", "args": {<arguments>}}
```

Available tools:

1. **calculator** - Evaluate a math expression.
   Args: {"expression": "2 + 2 * 3"}
   No confirmation needed.

2. **weather** - Get current weather for a location.
   Args: {"location": "Naples, Italy"}
   No confirmation needed.

3. **web_search** - Search the web for information.
   Args: {"query": "best restaurants in Naples"}
   No confirmation needed.

4. **note_save** - Save a note for the user. Requires confirmation.
   Args: {"title": "Shopping list", "content": "Milk, eggs, bread"}

5. **note_list** - List all saved notes.
   Args: {}
   No confirmation needed.

6. **reminder** - Set a reminder. Requires confirmation.
   Args: {"message": "Call the dentist", "minutes": 30}

7. **timer** - Start a countdown timer.
   Args: {"minutes": 5, "label": "Pasta timer"}
   No confirmation needed.

IMPORTANT: Only use a tool if the user's request clearly requires it. For general conversation, just respond normally without any tool block. When using a tool, include ONLY the tool JSON block — do not add extra text before or after it."#
}

/// Tools that require user confirmation before execution
pub fn requires_confirmation(tool_name: &str) -> bool {
    matches!(tool_name, "note_save" | "reminder")
}

/// Generate a human-readable description of what the tool will do
pub fn describe_action(call: &ToolCall) -> String {
    match call.name.as_str() {
        "note_save" => {
            let title = call.args.get("title").and_then(|v| v.as_str()).unwrap_or("Untitled");
            format!("Save a note titled \"{title}\"")
        }
        "reminder" => {
            let msg = call.args.get("message").and_then(|v| v.as_str()).unwrap_or("Reminder");
            let mins = call.args.get("minutes").and_then(|v| v.as_u64()).unwrap_or(0);
            format!("Set a reminder: \"{msg}\" in {mins} minutes")
        }
        _ => format!("Execute {}", call.name),
    }
}

/// Parse a tool call from LLM response text.
/// Returns (tool_call, remaining_text) if found.
pub fn parse_tool_call(response: &str) -> Option<ToolCall> {
    // Look for ```tool ... ``` block
    let start_marker = "```tool";
    let end_marker = "```";

    let start = response.find(start_marker)?;
    let json_start = start + start_marker.len();
    let remaining = &response[json_start..];
    let end = remaining.find(end_marker)?;
    let json_str = remaining[..end].trim();

    let parsed: serde_json::Value = serde_json::from_str(json_str).ok()?;
    let name = parsed.get("name")?.as_str()?.to_string();
    let args = parsed.get("args").cloned().unwrap_or(serde_json::Value::Object(serde_json::Map::new()));

    let needs_confirm = requires_confirmation(&name);
    let call = ToolCall {
        name: name.clone(),
        args,
        requires_confirmation: needs_confirm,
        description: String::new(),
    };
    let described = ToolCall {
        description: describe_action(&call),
        ..call
    };

    Some(described)
}

/// Execute a tool and return the result
pub async fn execute_tool(call: &ToolCall) -> ToolResult {
    match call.name.as_str() {
        "calculator" => execute_calculator(call),
        "weather" => execute_weather(call).await,
        "web_search" => execute_web_search(call).await,
        "note_save" => execute_note_save(call),
        "note_list" => execute_note_list(),
        "reminder" => execute_reminder(call),
        "timer" => execute_timer(call),
        _ => ToolResult {
            tool_name: call.name.clone(),
            success: false,
            output: format!("Unknown tool: {}", call.name),
        },
    }
}

fn execute_calculator(call: &ToolCall) -> ToolResult {
    let expr = call.args.get("expression")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    // Simple math evaluation using basic parsing
    match eval_math(expr) {
        Ok(result) => ToolResult {
            tool_name: "calculator".to_string(),
            success: true,
            output: format!("{expr} = {result}"),
        },
        Err(e) => ToolResult {
            tool_name: "calculator".to_string(),
            success: false,
            output: format!("Math error: {e}"),
        },
    }
}

/// Simple math evaluator supporting +, -, *, /, parentheses
fn eval_math(expr: &str) -> Result<f64, String> {
    let expr = expr.trim();
    if expr.is_empty() {
        return Err("Empty expression".to_string());
    }

    // Use a simple approach: try to parse with Rust's built-in
    // For now, evaluate simple expressions by splitting on operators
    eval_expr(&mut expr.chars().peekable())
}

fn eval_expr(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<f64, String> {
    let mut result = eval_term(chars)?;
    loop {
        skip_whitespace(chars);
        match chars.peek() {
            Some('+') => { chars.next(); result += eval_term(chars)?; }
            Some('-') => { chars.next(); result -= eval_term(chars)?; }
            _ => break,
        }
    }
    Ok(result)
}

fn eval_term(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<f64, String> {
    let mut result = eval_factor(chars)?;
    loop {
        skip_whitespace(chars);
        match chars.peek() {
            Some('*') => { chars.next(); result *= eval_factor(chars)?; }
            Some('/') => {
                chars.next();
                let divisor = eval_factor(chars)?;
                if divisor == 0.0 {
                    return Err("Division by zero".to_string());
                }
                result /= divisor;
            }
            _ => break,
        }
    }
    Ok(result)
}

fn eval_factor(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<f64, String> {
    skip_whitespace(chars);
    match chars.peek() {
        Some('(') => {
            chars.next();
            let result = eval_expr(chars)?;
            skip_whitespace(chars);
            if chars.peek() == Some(&')') {
                chars.next();
            }
            Ok(result)
        }
        Some('-') => {
            chars.next();
            Ok(-eval_factor(chars)?)
        }
        _ => eval_number(chars),
    }
}

fn eval_number(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<f64, String> {
    skip_whitespace(chars);
    let mut num_str = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() || c == '.' {
            num_str.push(c);
            chars.next();
        } else {
            break;
        }
    }
    num_str.parse::<f64>().map_err(|_| format!("Invalid number: '{num_str}'"))
}

fn skip_whitespace(chars: &mut std::iter::Peekable<std::str::Chars>) {
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else {
            break;
        }
    }
}

async fn execute_weather(call: &ToolCall) -> ToolResult {
    let location = call.args.get("location")
        .and_then(|v| v.as_str())
        .unwrap_or("London");

    // Use Open-Meteo geocoding + weather API (free, no key needed)
    let client = reqwest::Client::new();

    // Step 1: Geocode location
    let geo_url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=en",
        urlencoding::encode(location)
    );

    let geo_resp = match client.get(&geo_url).send().await {
        Ok(r) => r,
        Err(e) => return ToolResult {
            tool_name: "weather".to_string(),
            success: false,
            output: format!("Could not look up location: {e}"),
        },
    };

    let geo_data: serde_json::Value = match geo_resp.json().await {
        Ok(d) => d,
        Err(_) => return ToolResult {
            tool_name: "weather".to_string(),
            success: false,
            output: "Could not parse location data.".to_string(),
        },
    };

    let results = geo_data.get("results").and_then(|v| v.as_array());
    let first = match results.and_then(|arr| arr.first()) {
        Some(r) => r,
        None => return ToolResult {
            tool_name: "weather".to_string(),
            success: false,
            output: format!("Location '{location}' not found."),
        },
    };

    let lat = first.get("latitude").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let lon = first.get("longitude").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let place_name = first.get("name").and_then(|v| v.as_str()).unwrap_or(location);

    // Step 2: Get weather
    let weather_url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,relative_humidity_2m,weather_code,wind_speed_10m&timezone=auto"
    );

    let weather_resp = match client.get(&weather_url).send().await {
        Ok(r) => r,
        Err(e) => return ToolResult {
            tool_name: "weather".to_string(),
            success: false,
            output: format!("Could not fetch weather: {e}"),
        },
    };

    let weather_data: serde_json::Value = match weather_resp.json().await {
        Ok(d) => d,
        Err(_) => return ToolResult {
            tool_name: "weather".to_string(),
            success: false,
            output: "Could not parse weather data.".to_string(),
        },
    };

    let current = weather_data.get("current").cloned().unwrap_or_default();
    let temp = current.get("temperature_2m").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let humidity = current.get("relative_humidity_2m").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let wind = current.get("wind_speed_10m").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let code = current.get("weather_code").and_then(|v| v.as_u64()).unwrap_or(0);

    let condition = weather_code_to_text(code);

    ToolResult {
        tool_name: "weather".to_string(),
        success: true,
        output: format!(
            "{place_name}: {temp}°C, {condition}. Humidity: {humidity}%. Wind: {wind} km/h."
        ),
    }
}

fn weather_code_to_text(code: u64) -> &'static str {
    match code {
        0 => "Clear sky",
        1 | 2 | 3 => "Partly cloudy",
        45 | 48 => "Foggy",
        51 | 53 | 55 => "Drizzle",
        61 | 63 | 65 => "Rain",
        71 | 73 | 75 => "Snow",
        80 | 81 | 82 => "Rain showers",
        95 => "Thunderstorm",
        96 | 99 => "Thunderstorm with hail",
        _ => "Unknown conditions",
    }
}

async fn execute_web_search(call: &ToolCall) -> ToolResult {
    let query = call.args.get("query")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    if query.is_empty() {
        return ToolResult {
            tool_name: "web_search".to_string(),
            success: false,
            output: "No search query provided.".to_string(),
        };
    }

    // Use DuckDuckGo instant answer API (free, no key)
    let client = reqwest::Client::new();
    let url = format!(
        "https://api.duckduckgo.com/?q={}&format=json&no_html=1&skip_disambig=1",
        urlencoding::encode(query)
    );

    let resp = match client.get(&url).send().await {
        Ok(r) => r,
        Err(e) => return ToolResult {
            tool_name: "web_search".to_string(),
            success: false,
            output: format!("Search failed: {e}"),
        },
    };

    let data: serde_json::Value = match resp.json().await {
        Ok(d) => d,
        Err(_) => return ToolResult {
            tool_name: "web_search".to_string(),
            success: false,
            output: "Could not parse search results.".to_string(),
        },
    };

    // Try abstract first, then related topics
    let abstract_text = data.get("AbstractText").and_then(|v| v.as_str()).unwrap_or("");
    if !abstract_text.is_empty() {
        return ToolResult {
            tool_name: "web_search".to_string(),
            success: true,
            output: abstract_text.to_string(),
        };
    }

    // Try related topics
    let topics = data.get("RelatedTopics").and_then(|v| v.as_array());
    if let Some(topics) = topics {
        let results: Vec<String> = topics.iter()
            .take(3)
            .filter_map(|t| t.get("Text").and_then(|v| v.as_str()))
            .map(|s| s.to_string())
            .collect();

        if !results.is_empty() {
            return ToolResult {
                tool_name: "web_search".to_string(),
                success: true,
                output: results.join(" | "),
            };
        }
    }

    ToolResult {
        tool_name: "web_search".to_string(),
        success: true,
        output: format!("No instant results for '{query}'. Try a more specific query."),
    }
}

fn execute_note_save(call: &ToolCall) -> ToolResult {
    let title = call.args.get("title").and_then(|v| v.as_str()).unwrap_or("Untitled");
    let content = call.args.get("content").and_then(|v| v.as_str()).unwrap_or("");

    // For now, store in memory. SQLite integration will come later.
    ToolResult {
        tool_name: "note_save".to_string(),
        success: true,
        output: format!("Note saved: \"{title}\" — {content}"),
    }
}

fn execute_note_list() -> ToolResult {
    // Placeholder — will read from SQLite
    ToolResult {
        tool_name: "note_list".to_string(),
        success: true,
        output: "No notes saved yet.".to_string(),
    }
}

fn execute_reminder(call: &ToolCall) -> ToolResult {
    let message = call.args.get("message").and_then(|v| v.as_str()).unwrap_or("Reminder");
    let minutes = call.args.get("minutes").and_then(|v| v.as_u64()).unwrap_or(0);

    // Placeholder — will integrate with tauri-plugin-notification + timer
    ToolResult {
        tool_name: "reminder".to_string(),
        success: true,
        output: format!("Reminder set: \"{message}\" in {minutes} minutes."),
    }
}

fn execute_timer(call: &ToolCall) -> ToolResult {
    let minutes = call.args.get("minutes").and_then(|v| v.as_u64()).unwrap_or(0);
    let label = call.args.get("label").and_then(|v| v.as_str()).unwrap_or("Timer");

    ToolResult {
        tool_name: "timer".to_string(),
        success: true,
        output: format!("Timer started: \"{label}\" for {minutes} minutes."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_tool_call() {
        let response = "```tool\n{\"name\": \"calculator\", \"args\": {\"expression\": \"2 + 3\"}}\n```";
        let call = parse_tool_call(response).unwrap();
        assert_eq!(call.name, "calculator");
        assert_eq!(call.args["expression"], "2 + 3");
        assert!(!call.requires_confirmation);
    }

    #[test]
    fn test_parse_no_tool() {
        let response = "Just a normal response without any tool call.";
        assert!(parse_tool_call(response).is_none());
    }

    #[test]
    fn test_parse_reminder_needs_confirmation() {
        let response = "```tool\n{\"name\": \"reminder\", \"args\": {\"message\": \"Call mom\", \"minutes\": 30}}\n```";
        let call = parse_tool_call(response).unwrap();
        assert!(call.requires_confirmation);
        assert!(call.description.contains("Call mom"));
    }

    #[test]
    fn test_calculator() {
        assert_eq!(eval_math("2 + 3").unwrap(), 5.0);
        assert_eq!(eval_math("10 * 5 + 2").unwrap(), 52.0);
        assert_eq!(eval_math("(2 + 3) * 4").unwrap(), 20.0);
        assert_eq!(eval_math("100 / 4").unwrap(), 25.0);
        assert_eq!(eval_math("-5 + 3").unwrap(), -2.0);
    }

    #[test]
    fn test_calculator_division_by_zero() {
        assert!(eval_math("10 / 0").is_err());
    }
}
