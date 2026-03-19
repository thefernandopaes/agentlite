use crate::agent::memory::{self, MemoryFact};
use tauri::AppHandle;

#[tauri::command]
pub async fn get_memory_facts(app: AppHandle) -> Result<Vec<MemoryFact>, String> {
    memory::get_all_facts(&app)
}

#[tauri::command]
pub async fn add_memory_fact(app: AppHandle, fact: String) -> Result<MemoryFact, String> {
    memory::save_fact(&app, &fact, "manual")
}

#[tauri::command]
pub async fn delete_memory_fact(app: AppHandle, id: String) -> Result<(), String> {
    memory::delete_fact(&app, &id)
}

#[tauri::command]
pub async fn forget_everything(app: AppHandle) -> Result<(), String> {
    memory::delete_all_facts(&app)
}
