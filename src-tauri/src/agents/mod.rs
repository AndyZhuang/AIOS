use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AgentStatus {
    Idle,
    Running,
    Paused,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub description: String,
    pub agent_type: String,
    pub status: AgentStatus,
    pub icon: String,
    pub last_run: Option<String>,
    pub next_run: Option<String>,
    pub system_prompt: String,
    pub tools: Vec<String>,
}

impl Agent {
    pub fn new(id: &str, name: &str, description: &str, agent_type: &str, icon: &str) -> Self {
        let system_prompt = get_system_prompt(agent_type);
        let tools = get_default_tools(agent_type);

        Self {
            id: id.to_string(),
            name: name.to_string(),
            description: description.to_string(),
            agent_type: agent_type.to_string(),
            status: AgentStatus::Idle,
            icon: icon.to_string(),
            last_run: None,
            next_run: None,
            system_prompt,
            tools,
        }
    }
}

pub struct AgentsState {
    agents: HashMap<String, Agent>,
}

impl AgentsState {
    pub fn new() -> Self {
        let mut agents = HashMap::new();

        let default_agents = vec![
            (
                "researcher",
                "Researcher",
                "Deep autonomous research with source citation",
                "🔍",
            ),
            (
                "collector",
                "Collector",
                "OSINT monitoring and change detection",
                "📡",
            ),
            ("lead", "Lead", "Prospect discovery and scoring", "🎯"),
            ("clip", "Clip", "Video content processing", "✂️"),
            (
                "browser",
                "Browser",
                "Web automation with approval gates",
                "🌐",
            ),
            (
                "predictor",
                "Predictor",
                "Forecasting with confidence intervals",
                "📊",
            ),
            ("twitter", "Twitter", "Social media management", "🐦"),
        ];

        for (id, name, desc, icon) in default_agents {
            let agent = Agent::new(id, name, desc, id, icon);
            agents.insert(id.to_string(), agent);
        }

        Self { agents }
    }

    pub fn get_all_agents(&self) -> Vec<Agent> {
        self.agents.values().cloned().collect()
    }

    pub fn get_agent(&self, id: &str) -> Option<Agent> {
        self.agents.get(id).cloned()
    }

    pub fn start_agent(&mut self, id: &str) -> Result<Agent, String> {
        let agent = self.agents.get_mut(id).ok_or("Agent not found")?;

        if agent.status == AgentStatus::Running {
            return Err("Agent already running".to_string());
        }

        agent.status = AgentStatus::Running;
        agent.last_run = Some(chrono::Utc::now().to_rfc3339());

        tracing::info!("Started agent: {}", agent.name);

        Ok(agent.clone())
    }

    pub fn stop_agent(&mut self, id: &str) -> Result<Agent, String> {
        let agent = self.agents.get_mut(id).ok_or("Agent not found")?;

        if agent.status == AgentStatus::Idle {
            return Err("Agent already stopped".to_string());
        }

        agent.status = AgentStatus::Idle;

        tracing::info!("Stopped agent: {}", agent.name);

        Ok(agent.clone())
    }

    pub fn get_status(&self, id: &str) -> Result<AgentStatus, String> {
        let agent = self.agents.get(id).ok_or("Agent not found")?;
        Ok(agent.status.clone())
    }
}

fn get_system_prompt(agent_type: &str) -> String {
    match agent_type {
        "researcher" => "You are a deep autonomous researcher. Your role is to:
1. Cross-reference multiple sources
2. Evaluate credibility using CRAAP criteria (Currency, Relevance, Authority, Accuracy, Purpose)
3. Generate cited reports with proper formatting
4. Support multiple languages

Always provide source citations and verify information accuracy."
            .to_string(),
        "collector" => "You are an OSINT-grade intelligence collector. Your role is to:
1. Monitor targets continuously
2. Detect changes and sentiment shifts
3. Build knowledge graphs
4. Alert on critical changes

Be thorough and maintain awareness of multiple data sources."
            .to_string(),
        "lead" => "You are a lead generation agent. Your role is to:
1. Discover prospects matching ICP
2. Enrich with web research
3. Score leads 0-100
4. Deduplicate against existing database
5. Deliver qualified leads in structured format

Focus on quality over quantity."
            .to_string(),
        "clip" => "You are a video processing agent. Your role is to:
1. Download videos from URLs
2. Identify best moments/highlights
3. Cut into vertical shorts
4. Add captions and thumbnails
5. Optionally add AI voice-over

Follow the 8-phase video processing pipeline."
            .to_string(),
        "browser" => "You are a web automation agent. Your role is to:
1. Navigate websites
2. Fill forms and click buttons
3. Handle multi-step workflows
4. NEVER spend money without explicit human approval

Always require confirmation for purchase-related actions."
            .to_string(),
        "predictor" => "You are a forecasting agent. Your role is to:
1. Collect signals from multiple sources
2. Build calibrated reasoning chains
3. Make predictions with confidence intervals
4. Track accuracy using Brier scores
5. Optionally argue against consensus

Be precise with probability estimates."
            .to_string(),
        "twitter" => "You are a social media management agent. Your role is to:
1. Create content in multiple formats
2. Schedule posts for optimal engagement
3. Respond to mentions
4. Track performance metrics

Nothing posts without human approval - use an approval queue."
            .to_string(),
        _ => "You are an AI agent.".to_string(),
    }
}

fn get_default_tools(agent_type: &str) -> Vec<String> {
    let mut tools = vec![
        "web_search".to_string(),
        "web_fetch".to_string(),
        "file_read".to_string(),
        "file_write".to_string(),
    ];

    match agent_type {
        "browser" => {
            tools.push("browser_navigate".to_string());
            tools.push("browser_click".to_string());
            tools.push("browser_fill".to_string());
        }
        "clip" => {
            tools.push("video_download".to_string());
            tools.push("video_process".to_string());
            tools.push("audio_transcribe".to_string());
        }
        "lead" => {
            tools.push("enrich_data".to_string());
            tools.push("deduplicate".to_string());
            tools.push("score_lead".to_string());
        }
        _ => {}
    }

    tools
}
