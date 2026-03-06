use crate::agents::{Agent, AgentStatus};
use crate::llm::{LlmConfig, LlmProvider};
use crate::memory::MemoryEntry;
use crate::AppState;
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Deserialize)]
pub struct Activity {
    pub id: String,
    pub activity_type: String,
    pub message: String,
    pub timestamp: String,
    pub agent_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub llm_provider: String,
    pub llm_model: String,
    pub api_key: String,
    pub channels: Vec<String>,
    pub notifications_enabled: bool,
    pub start_minimized: bool,
    pub auto_start: bool,
    pub always_on_top: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            llm_provider: "openai".to_string(),
            llm_model: "gpt-4o".to_string(),
            api_key: String::new(),
            channels: vec![],
            notifications_enabled: true,
            start_minimized: false,
            auto_start: false,
            always_on_top: false,
        }
    }
}

#[tauri::command]
pub fn get_agents(state: State<AppState>) -> Vec<Agent> {
    let agents = state.agents.lock().unwrap();
    agents.get_all_agents()
}

#[tauri::command]
pub fn start_agent(agent_id: String, state: State<AppState>) -> Result<Agent, String> {
    let mut agents = state.agents.lock().unwrap();
    agents.start_agent(&agent_id)
}

#[tauri::command]
pub fn stop_agent(agent_id: String, state: State<AppState>) -> Result<Agent, String> {
    let mut agents = state.agents.lock().unwrap();
    agents.stop_agent(&agent_id)
}

#[tauri::command]
pub fn get_agent_status(agent_id: String, state: State<AppState>) -> Result<AgentStatus, String> {
    let agents = state.agents.lock().unwrap();
    agents.get_status(&agent_id)
}

#[tauri::command]
pub async fn send_message(
    agent_id: String,
    message: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let agents = state.agents.lock().unwrap();
    let agent = agents.get_agent(&agent_id).ok_or("Agent not found")?;

    let response = llm::call_llm(&message, agent, &LlmConfig::default()).await?;

    Ok(response)
}

#[tauri::command]
pub fn get_conversation_history(
    agent_id: String,
    state: State<AppState>,
) -> Vec<crate::memory::Message> {
    let memory = state.memory.lock().unwrap();
    memory.get_conversation(&agent_id)
}

#[tauri::command]
pub fn get_memory(state: State<AppState>) -> Vec<MemoryEntry> {
    let memory = state.memory.lock().unwrap();
    memory.get_all_entries()
}

#[tauri::command]
pub fn search_memory(query: String, state: State<AppState>) -> Vec<MemoryEntry> {
    let memory = state.memory.lock().unwrap();
    memory.search(&query)
}

#[tauri::command]
pub fn store_memory(
    agent_id: String,
    content: String,
    memory_type: String,
    state: State<AppState>,
) -> Result<MemoryEntry, String> {
    let mut memory = state.memory.lock().unwrap();
    memory.store(&agent_id, &content, &memory_type)
}

#[tauri::command]
pub fn get_llm_providers() -> Vec<LlmProvider> {
    llm::get_providers()
}

#[tauri::command]
pub fn configure_llm(provider: String, model: String, api_key: String) -> Result<(), String> {
    tracing::info!("Configuring LLM: {} / {} ", provider, model);
    Ok(())
}

#[tauri::command]
pub fn get_config() -> Config {
    Config::default()
}

#[tauri::command]
pub fn save_config(config: Config) -> Result<(), String> {
    tracing::info!("Saving config: {:?}", config);
    Ok(())
}

#[tauri::command]
pub fn get_activities() -> Vec<Activity> {
    vec![]
}

#[tauri::command]
pub fn add_activity(activity: Activity) -> Result<(), String> {
    tracing::info!("Activity: {:?}", activity);
    Ok(())
}
