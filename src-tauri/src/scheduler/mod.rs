pub mod scheduler {
    use chrono::{DateTime, Utc};
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Schedule {
        pub id: String,
        pub agent_id: String,
        pub cron_expression: String,
        pub enabled: bool,
        pub last_run: Option<String>,
        pub next_run: Option<String>,
    }

    pub fn parse_cron(expression: &str) -> Result<Schedule, String> {
        tracing::info!("Parsing cron expression: {}", expression);
        Ok(Schedule {
            id: uuid::Uuid::new_v4().to_string(),
            agent_id: String::new(),
            cron_expression: expression.to_string(),
            enabled: true,
            last_run: None,
            next_run: Some(Utc::now().to_rfc3339()),
        })
    }

    pub fn get_next_run(cron: &str) -> Option<DateTime<Utc>> {
        tracing::debug!("Calculating next run for: {}", cron);
        None
    }
}
